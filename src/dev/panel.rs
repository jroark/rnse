//! Emulation of the faceplate controller (on the 192 a Fujitsu
//! MB90561A microcontroller with its program in mask ROM).
//!
//! The keys, the two rotary encoders and the key illumination hang off a
//! small microcontroller in the faceplate.  It talks to the main
//! processor over serial channel 3 (`0x07a3_0000` on the 192, SCIF
//! `0xff92_6000` on the 193) at **9600 baud, 8E1**.  The protocol below
//! combines findings from the operating system's `FPDRV` task and
//! bench reverse-engineering of an `8P0 035 192 H` faceplate from the
//! [rns-e project](https://github.com/RedRoserade/rns-e) by André
//! Carvalho.
//!
//! # Frames
//!
//! ```text
//!   cmd  L  data[L-2]  sum
//! ```
//!
//! `L` is the index of the last byte (so a frame is `L + 1` bytes long,
//! `L >= 2`) and `sum` is the 8-bit additive sum of everything before
//! it.  Every valid frame is answered with a single `0x15` (accepted),
//! with `0x16` followed immediately by a frame of the other side's own
//! (accepted, and here is mine — valid once online), or with a `0x18`
//! NAK frame carrying a 1-byte flag (`0x01` checksum, `0x04` address,
//! `0x40` length, `0x80` state B / no handler).
//!
//! Faceplate to unit:
//!
//! | cmd  | L | data                                                     |
//! |------|---|----------------------------------------------------------|
//! | 0x0F | 2 | none: the controller has (re)started                     |
//! | 0x0C | 8 | six bytes: the state of every key, one bit each          |
//! | 0x0D | 6 | four bytes: detents turned; byte 0 = volume knob, byte 2 |
//! |      |   | = select knob, bits 6..0 = count, bit 7 = 0 for CW and   |
//! |      |   | 1 for CCW on both knobs                                  |
//! | 0x10 | 3 | one byte: controller software version                    |
//! | 0x18 | 3 | one byte: NAK flags (`0x01`, `0x04`, `0x40`, `0x80`)     |
//! | 0x04, 0x08, 0x0B, 0x11, 0x12 | | accepted by the unit, no action       |
//!
//! Unit to faceplate:
//!
//! | cmd  | L  | data                                                    |
//! |------|----|---------------------------------------------------------|
//! | 0x00 | 3  | `0x2e` — resync after 3 timeouts                        |
//! | 0x01 | 6  | 4 bytes — config frame (builder in OS, unused)          |
//! | 0x02 | 12 | 10 bytes — init step 0                                  |
//! | 0x03 | 15 | 13 bytes — init step 1                                  |
//! | 0x06 | 14 | 12 bytes — dimmer: `A, B', C, A', B, C'` (u16 BE)      |
//! | 0x07 | 6  | 4 bytes — lamps: `FLASH, ON` masks (u16 BE)             |
//! | 0x09 | 6  | 4 bytes — init step 3                                   |
//! | 0x0A | 7  | 5 bytes — init step 2                                   |
//! | 0x0E | ?  | reserved command address                                |
//!
//! # Boot, Reset and States
//!
//! The unit holds the controller's reset line (connector pin 6): bit 0
//! of the latch at `0x1600_0004` on the 192, bit 1 of the port at
//! `0xff90_9004` on the 193, low = reset.  After reset is released, the
//! real 192 panel takes ~40 ms (emulated here as [`START_MS`] for SDK
//! timing parity) and then broadcasts `0F 02 11` every ~52.6 ms while
//! ignoring keys, knobs and bytes `0x00..=0x14`.
//!
//! Sending `0x15` stops the broadcast and puts the panel into normal
//! edge-driven operation.  Sending `0x16` during the announce phase
//! stops `0x0F` and moves the panel after ~258 ms into "state B", where
//! it broadcasts `18 03 80 9B` every ~53.6 ms and ignores input until
//! reset.
//!
//! Once online, the panel is edge-driven and silent until state changes.
//! Every `0x0C` key change is sent up to 4 times at ~58.8 ms (59 ms)
//! and every `0x0D` rotary delta up to 4 times at ~56.7 ms (57 ms),
//! stopping as soon as the unit ACKs with `0x15` or `0x16`.  When the
//! controller leaves a command unanswered for a second the unit pulses
//! reset low ("fpdrv hard reset") and expects the start-up again.
//!
//! # Lighting
//!
//! Frame `0x07` sets the whole lamp state (`FLASH` and `ON` u16 BE
//! masks): `0x0001` SD/eject daughter board, `0x0002` eject button,
//! `0x0004`/`0x0008`/`0x0010`/`0x0020` NE/NW/SE/SW softkey indicators
//! (dimmer channel B), `0x0040` main button backlight, `0x0080` scroll
//! dial, `0x0100` volume dial (dimmer channel C).
//!
//! Frame `0x06` sets three PWM dimmer channels, each sent as an
//! off-time / on-time pair against its period (`A`: `0x158E`, `B`:
//! `0x09B0`, `C`: `0x3070`).  The init dimmer frame (`06 0E 00 00 00 00
//! 30 70 ...`) leaves all on-times (`A'`, `B'`, `C'`) at zero (dark).
//!
//! # Keys
//!
//! Key state bits, numbered from bit 0 of the first byte (the firmware's
//! table at `0x8006b934` in the 0815 OS turns them into its event codes):
//!
//! | bit | key            | bit | key                                  |
//! |-----|----------------|-----|--------------------------------------|
//! | 7   | RADIO          | 15  | CAR                                  |
//! | 6   | MEDIA (CD/TV)  | 14  | SETUP                                |
//! | 5   | NAME           | 13  | open/close the display               |
//! | 3   | TEL            | 11  | RETURN                               |
//! | 2   | NAV            | 10  | soft key, top right                  |
//! | 1   | INFO           | 9   | soft key, top left                   |
//! | 23  | soft key, bottom left  | 21 | previous                      |
//! | 22  | soft key, bottom right | 19 | next                          |
//! | 31  | CD eject (behind the display) | 44 | select knob pressed    |
//!
//! The power/mute button (volume knob push) is not connected to the
//! panel microcontroller; it shunts connector pin 7 directly to ground.

use std::collections::VecDeque;

pub const ACK: u8 = 0x15;
pub const ACK_WITH_FRAME: u8 = 0x16;
pub const ERROR: u8 = 0x18;

pub const CMD_RESYNC: u8 = 0x00;
pub const CMD_DIMMER: u8 = 0x06;
pub const CMD_LAMPS: u8 = 0x07;
pub const CMD_KEYS: u8 = 0x0c;
pub const CMD_ROTARY: u8 = 0x0d;
pub const CMD_STARTED: u8 = 0x0f;
pub const CMD_VERSION: u8 = 0x10;

pub const NAK_CHECKSUM: u8 = 0x01;
pub const NAK_ADDRESS: u8 = 0x04;
pub const NAK_LENGTH: u8 = 0x40;
pub const NAK_STATE_B: u8 = 0x80;

pub const LAMP_SD_BOARD: u16 = 0x0001;
pub const LAMP_EJECT: u16 = 0x0002;
pub const LAMP_NE: u16 = 0x0004;
pub const LAMP_NW: u16 = 0x0008;
pub const LAMP_SE: u16 = 0x0010;
pub const LAMP_SW: u16 = 0x0020;
pub const LAMP_BACKLIGHT: u16 = 0x0040;
pub const LAMP_SCROLL_DIAL: u16 = 0x0080;
pub const LAMP_VOLUME_DIAL: u16 = 0x0100;

pub const DIMMER_PERIOD_A: u16 = 0x158e;
pub const DIMMER_PERIOD_B: u16 = 0x09b0;
pub const DIMMER_PERIOD_C: u16 = 0x3070;

/// Key names used by the front ends, with their key state bit.
pub const KEYS: [(&str, usize); 18] = [
    ("RADIO", 7),
    ("MEDIA", 6),
    ("NAME", 5),
    ("TEL", 3),
    ("NAV", 2),
    ("INFO", 1),
    ("CAR", 15),
    ("SETUP", 14),
    ("EJECT", 13),
    ("RETURN", 11),
    ("SOFT_TR", 10),
    ("SOFT_TL", 9),
    ("SOFT_BL", 23),
    ("SOFT_BR", 22),
    ("PREV", 21),
    ("NEXT", 19),
    ("CD_EJECT", 31),
    ("SELECT", 44),
];

/// Knob numbers for [`Panel::knob`].
pub const KNOB_VOLUME: usize = 0;
pub const KNOB_SELECT: usize = 1;

pub fn key_bit(name: &str) -> Option<usize> {
    KEYS.iter().find(|(n, _)| *n == name).map(|(_, b)| *b)
}

/// Build a frame around `data`.
pub fn frame(cmd: u8, data: &[u8]) -> Vec<u8> {
    let mut f = Vec::with_capacity(data.len() + 3);
    f.push(cmd);
    f.push(data.len() as u8 + 2);
    f.extend_from_slice(data);
    let sum = f.iter().fold(0u8, |a, b| a.wrapping_add(*b));
    f.push(sum);
    f
}

/// Something the unit said.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FromUnit {
    Ack,
    /// A frame, without its length byte and checksum.
    Frame { cmd: u8, data: Vec<u8> },
    /// A frame whose checksum or framing length was wrong.
    Bad(Vec<u8>),
}

/// Splits the unit's byte stream into acknowledgements and frames.
#[derive(Default)]
pub struct Parser {
    buf: Vec<u8>,
}

impl Parser {
    pub fn push(&mut self, byte: u8) -> Option<FromUnit> {
        if self.buf.is_empty() && (byte == ACK || byte == ACK_WITH_FRAME) {
            // After 0x16 a frame follows; the acknowledgement itself is
            // complete either way.
            return Some(FromUnit::Ack);
        }
        self.buf.push(byte);
        if self.buf.len() < 2 {
            return None;
        }
        let last = (self.buf[1] as usize).max(2);
        if self.buf.len() <= last {
            return None;
        }
        let f = std::mem::take(&mut self.buf);
        let sum = f[..last].iter().fold(0u8, |a, b| a.wrapping_add(*b));
        Some(if f[1] >= 2 && sum == f[last] {
            FromUnit::Frame { cmd: f[0], data: f[2..last].to_vec() }
        } else {
            FromUnit::Bad(f)
        })
    }

    /// Drop a partly received frame (the line went quiet).
    pub fn reset(&mut self) {
        self.buf.clear();
    }
}

/// PWM dimmer values from command `0x06` (`06 0E A B' C A' B C' CK`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Dimmer {
    pub a_off: u16,
    pub a_on: u16,
    pub b_off: u16,
    pub b_on: u16,
    pub c_off: u16,
    pub c_on: u16,
}

impl Dimmer {
    /// Decode the 12-byte payload of command `0x06`.
    pub fn from_payload(data: &[u8]) -> Option<Self> {
        if data.len() != 12 {
            return None;
        }
        let u = |i: usize| u16::from_be_bytes([data[i], data[i + 1]]);
        Some(Dimmer {
            a_off: u(0),
            b_on: u(2),
            c_off: u(4),
            a_on: u(6),
            b_off: u(8),
            c_on: u(10),
        })
    }

    /// Whether the display brightness channels (`A'`, `B'`, driven by
    /// CAN `0x635` byte 0) have a non-zero on-time.
    pub fn display_lit(&self) -> bool {
        self.a_on > 0 || self.b_on > 0
    }
}

/// How long to wait before retrying an unacknowledged frame.
const KEYS_RETRY_MS: u64 = 59;
const ROTARY_RETRY_MS: u64 = 57;
const DEFAULT_RETRY_MS: u64 = 54;
const ANNOUNCE_INTERVAL_MS: u64 = 53;
const STATE_B_DELAY_MS: u64 = 258;
const STATE_B_INTERVAL_MS: u64 = 54;
const MAX_RETRIES: u32 = 4;

/// From the release of the reset line to the start-up frame.  On an
/// `8P0 035 192 H` panel the first `0x0F` arrives ~40 ms after reset
/// goes high; 70 ms keeps the SDK's total start time at 350 ms (340 and
/// 360 ms on a unit).
pub const START_MS: u64 = 70;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum State {
    Reset,
    Announcing { next_at: u64 },
    StateB { next_at: u64 },
    Online,
}

fn expected_unit_len(cmd: u8) -> Option<Option<usize>> {
    match cmd {
        0x00 => Some(Some(3)),  // resync: 00 03 2E 31
        0x01 => Some(Some(6)),  // config (builder in OS)
        0x02 => Some(Some(12)), // init step 0
        0x03 => Some(Some(15)), // init step 1
        0x06 => Some(Some(14)), // dimmer
        0x07 => Some(Some(6)),  // lamps
        0x09 => Some(Some(6)),  // init step 3
        0x0a => Some(Some(7)),  // init step 2
        0x0e => Some(None),     // reserved command address
        _ => None,
    }
}

fn retry_interval_ms(cmd: u8) -> u64 {
    match cmd {
        CMD_KEYS => KEYS_RETRY_MS,
        CMD_ROTARY => ROTARY_RETRY_MS,
        _ => DEFAULT_RETRY_MS,
    }
}

pub struct Panel {
    state: State,
    parser: Parser,
    /// Frames waiting to go out, oldest first.
    queue: VecDeque<Vec<u8>>,
    /// Frame sent and not yet acknowledged: (frame, time sent, attempts).
    pending: Option<(Vec<u8>, u64, u32)>,
    /// Current key state as reported in a key frame.
    pub keys: [u8; 6],
    /// Time of the last byte from the unit, to drop stale partial frames.
    last_rx_ms: u64,
    /// The unit has acknowledged the start-up frame (`0x15`).
    pub online: bool,
    /// The unit sent `0x16` during the announce phase, putting the panel
    /// into state B (`18 03 80 9B`).
    pub state_b: bool,
    /// The reset line is low: the controller does nothing.
    pub in_reset: bool,
    /// The screen's lighting is on (see `Dimmer::display_lit`).  On a
    /// unit the screen stayed dark while the controller was held in
    /// reset and lit again once `0x06` set non-zero brightness.
    pub lit: bool,
    /// Most recent `0x06` dimmer state.
    pub dimmer: Dimmer,
    /// Most recent `0x07` lamp ON and FLASH masks.
    pub lamps_on: u16,
    pub lamps_flash: u16,
    /// Times the unit has reset the controller after its first start.
    pub resets: u32,
    /// Last data of each command the unit has sent.
    pub from_unit: [Option<Vec<u8>>; 32],
    pub trace: bool,
}

impl Default for Panel {
    fn default() -> Self {
        Self::new()
    }
}

impl Panel {
    pub fn new() -> Panel {
        Panel {
            state: State::Announcing { next_at: 0 },
            parser: Parser::default(),
            queue: VecDeque::new(),
            pending: None,
            keys: [0; 6],
            last_rx_ms: 0,
            online: false,
            state_b: false,
            in_reset: false,
            lit: false,
            dimmer: Dimmer::default(),
            lamps_on: 0,
            lamps_flash: 0,
            resets: 0,
            from_unit: Default::default(),
            trace: false,
        }
    }

    /// Lamps from `0x07` that are currently lit (on or flashing) and
    /// whose dimmer channel in `0x06` has a non-zero on-time.
    pub fn active_lamps(&self) -> u16 {
        let requested = self.lamps_on | self.lamps_flash;
        let mut active = requested & (LAMP_SD_BOARD | LAMP_EJECT);
        if self.dimmer.b_on > 0 {
            active |= requested & (LAMP_NE | LAMP_NW | LAMP_SE | LAMP_SW);
        }
        if self.dimmer.c_on > 0 {
            active |= requested & (LAMP_BACKLIGHT | LAMP_SCROLL_DIAL | LAMP_VOLUME_DIAL);
        }
        active
    }

    /// The state of the reset line, `low` = held in reset.  The
    /// controller forgets everything while it is low and starts afresh,
    /// with its start-up frame, when it rises.
    pub fn set_reset(&mut self, low: bool, now_ms: u64) {
        if low == self.in_reset {
            return;
        }
        self.in_reset = low;
        self.parser.reset();
        self.queue.clear();
        self.pending = None;
        self.state_b = false;
        if low {
            if self.online {
                self.resets += 1;
            }
            self.state = State::Reset;
            self.online = false;
            self.lit = false;
            self.dimmer = Dimmer::default();
            self.lamps_on = 0;
            self.lamps_flash = 0;
        } else {
            self.online = false;
            self.state = State::Announcing { next_at: now_ms + START_MS };
        }
    }

    /// A key went down or up.  `bit` counts from bit 0 of byte 0.
    pub fn key(&mut self, bit: usize, down: bool) {
        if bit >= 48 {
            return;
        }
        let (byte, mask) = (bit / 8, 1u8 << (bit % 8));
        let old = self.keys[byte];
        if down {
            self.keys[byte] |= mask;
        } else {
            self.keys[byte] &= !mask;
        }
        if self.keys[byte] != old && self.state == State::Online {
            self.queue.push_back(frame(CMD_KEYS, &self.keys));
        }
    }

    /// A knob was turned: `knob` is [`KNOB_VOLUME`] or [`KNOB_SELECT`],
    /// `delta` in detents, positive = clockwise, negative =
    /// counter-clockwise.  On both encoders bit 7 is 0 for clockwise and
    /// 1 for counter-clockwise; consecutive turns queued before
    /// transmission coalesce on the same channel and direction.
    pub fn knob(&mut self, knob: usize, delta: i32) {
        if delta == 0 || self.state != State::Online {
            return;
        }
        let flagged = delta < 0;
        let idx = if knob == 0 { 0 } else { 2 };
        let count = delta.unsigned_abs();
        if let Some(last) = self.queue.back_mut() {
            if last.len() == 7 && last[0] == CMD_ROTARY {
                let cur = last[2 + idx];
                if cur == 0 || ((cur & 0x80 != 0) == flagged) {
                    let total = ((cur & 0x7f) as u32 + count).min(0x7f) as u8;
                    last[2 + idx] = total | if flagged { 0x80 } else { 0 };
                    last[6] = last[..6].iter().fold(0u8, |a, b| a.wrapping_add(*b));
                    return;
                }
            }
        }
        let v = (count.min(0x7f) as u8) | if flagged { 0x80 } else { 0 };
        let mut d = [0u8; 4];
        d[idx] = v;
        self.queue.push_back(frame(CMD_ROTARY, &d));
    }

    /// Bytes arrived from the unit.  Returns what to send back at once.
    pub fn receive(&mut self, bytes: &[u8], now_ms: u64) -> Vec<u8> {
        let mut out = Vec::new();
        if self.state == State::Reset {
            return out;
        }
        if now_ms.saturating_sub(self.last_rx_ms) > 100 {
            self.parser.reset();
        }
        self.last_rx_ms = now_ms;
        for &b in bytes {
            match self.state {
                State::Reset | State::StateB { .. } => return out,
                State::Announcing { .. } => {
                    if b == ACK {
                        self.state = State::Online;
                        self.online = true;
                        self.parser.reset();
                        // Keys held down across start-up are reported once online.
                        if self.keys != [0; 6] {
                            self.queue.push_back(frame(CMD_KEYS, &self.keys));
                        }
                    } else if b == ACK_WITH_FRAME {
                        self.state = State::StateB { next_at: now_ms + STATE_B_DELAY_MS };
                        self.state_b = true;
                        self.parser.reset();
                    }
                    // Bytes 0x00..=0x14 (etc.) are silently ignored during announce.
                }
                State::Online => match self.parser.push(b) {
                    None => {}
                    Some(FromUnit::Ack) => {
                        self.pending = None;
                    }
                    Some(FromUnit::Frame { cmd: ERROR, data }) => {
                        if self.trace {
                            eprintln!("[panel] the unit rejected a frame, code {:02x?}", data);
                        }
                        if data == [NAK_CHECKSUM] {
                            if let Some((f, sent, tries)) = &mut self.pending {
                                if *tries < MAX_RETRIES {
                                    // Trigger immediate retransmit on next poll.
                                    *sent = now_ms.saturating_sub(retry_interval_ms(f[0]));
                                } else {
                                    self.pending = None;
                                }
                            }
                        } else {
                            self.pending = None;
                        }
                    }
                    Some(FromUnit::Frame { cmd, data }) => {
                        match expected_unit_len(cmd) {
                            None => {
                                if self.trace {
                                    eprintln!("[panel] {:>7} ms  unknown unit command {:02x}: {}", now_ms, cmd, hex(&data));
                                }
                                out.extend(frame(ERROR, &[NAK_ADDRESS]));
                            }
                            Some(Some(exp)) if data.len() + 2 != exp => {
                                if self.trace {
                                    eprintln!("[panel] {:>7} ms  wrong length {} for unit command {:02x} (expected {})", now_ms, data.len() + 2, cmd, exp);
                                }
                                out.extend(frame(ERROR, &[NAK_LENGTH]));
                            }
                            Some(_) => {
                                if self.trace {
                                    eprintln!("[panel] {:>7} ms  unit command {:02x}: {}", now_ms, cmd, hex(&data));
                                }
                                match cmd {
                                    CMD_RESYNC => {
                                        self.pending = None;
                                    }
                                    CMD_DIMMER => {
                                        if let Some(dim) = Dimmer::from_payload(&data) {
                                            self.dimmer = dim;
                                            self.lit = dim.display_lit();
                                        }
                                    }
                                    CMD_LAMPS => {
                                        self.lamps_flash = u16::from_be_bytes([data[0], data[1]]);
                                        self.lamps_on = u16::from_be_bytes([data[2], data[3]]);
                                    }
                                    _ => {}
                                }
                                if let Some(slot) = self.from_unit.get_mut(cmd as usize) {
                                    *slot = Some(data);
                                }
                                out.push(ACK);
                            }
                        }
                    }
                    Some(FromUnit::Bad(f)) => {
                        if self.trace {
                            eprintln!("[panel] {:>7} ms  bad frame from the unit: {}", now_ms, hex(&f));
                        }
                        let flag = if f.get(1).is_some_and(|&len| len < 2) { NAK_LENGTH } else { NAK_CHECKSUM };
                        out.extend(frame(ERROR, &[flag]));
                    }
                },
            }
        }
        out
    }

    /// Called regularly: returns the next frame to transmit, if it is
    /// time for one.
    pub fn poll(&mut self, now_ms: u64) -> Option<Vec<u8>> {
        match self.state {
            State::Reset => None,
            State::Announcing { ref mut next_at } => {
                if now_ms < *next_at {
                    return None;
                }
                *next_at = now_ms + ANNOUNCE_INTERVAL_MS;
                Some(frame(CMD_STARTED, &[]))
            }
            State::StateB { ref mut next_at } => {
                if now_ms < *next_at {
                    return None;
                }
                *next_at = now_ms + STATE_B_INTERVAL_MS;
                Some(frame(ERROR, &[NAK_STATE_B]))
            }
            State::Online => {
                if let Some((f, sent, tries)) = &mut self.pending {
                    if now_ms.saturating_sub(*sent) < retry_interval_ms(f[0]) {
                        return None;
                    }
                    if *tries < MAX_RETRIES {
                        *sent = now_ms;
                        *tries += 1;
                        return Some(f.clone());
                    }
                    self.pending = None;
                }
                let f = self.queue.pop_front()?;
                self.pending = Some((f.clone(), now_ms, 1));
                Some(f)
            }
        }
    }
}

fn hex(b: &[u8]) -> String {
    b.iter().map(|b| format!("{:02x}", b)).collect::<Vec<_>>().join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    // ── helpers ──────────────────────────────────────────────────────────

    /// Bring a fresh Panel online instantly.
    fn online() -> Panel {
        let mut p = Panel::new();
        p.receive(&[ACK], 0);
        p
    }

    #[test]
    fn frames() {
        assert_eq!(frame(CMD_STARTED, &[]), [0x0f, 0x02, 0x11]);
        // The unit's own "error" frame as built by its driver.
        assert_eq!(frame(ERROR, &[0x80]), [0x18, 0x03, 0x80, 0x9b]);
        assert_eq!(frame(CMD_KEYS, &[1, 0, 0, 0, 0, 0]).len(), 9);
    }

    #[test]
    fn parser_splits_acks_and_frames() {
        let mut p = Parser::default();
        let mut got = Vec::new();
        for b in [0x15, 0x16, 0x00, 0x03, 0x2e, 0x31, 0x07, 0x03, 0x01, 0xff] {
            got.extend(p.push(b));
        }
        assert_eq!(got, [FromUnit::Ack, FromUnit::Ack, FromUnit::Frame { cmd: 0, data: vec![0x2e] }, FromUnit::Bad(vec![7, 3, 1, 0xff])]);
    }

    #[test]
    fn reset_line() {
        let mut p = Panel::new();
        p.set_reset(true, 0);
        assert_eq!(p.poll(100), None, "silent while held in reset");
        p.key(9, true);
        assert!(p.receive(&frame(0x07, &[0, 0, 0, 3]), 110).is_empty());
        p.set_reset(false, 200);
        assert_eq!(p.poll(200 + START_MS - 1), None, "still starting");
        assert_eq!(p.poll(200 + START_MS), Some(vec![0x0f, 0x02, 0x11]));
        // Bytes other than 0x15/0x16 are ignored during announce.
        assert!(p.receive(&frame(0x07, &[0, 0, 0, 3]), 271).is_empty());
        assert!(!p.online);
        // Announce repeats every 53 ms.
        assert_eq!(p.poll(200 + START_MS + ANNOUNCE_INTERVAL_MS - 1), None);
        assert_eq!(p.poll(200 + START_MS + ANNOUNCE_INTERVAL_MS), Some(vec![0x0f, 0x02, 0x11]));
        assert!(p.receive(&[ACK], 325).is_empty());
        assert!(p.online);
        assert_eq!(p.resets, 0);
        // The key held since before the start is reported.
        assert_eq!(p.poll(330).unwrap(), frame(CMD_KEYS, &[0, 2, 0, 0, 0, 0]));
        p.receive(&[ACK], 335);
        // A pulse on the line starts it all over.
        p.set_reset(true, 340);
        p.set_reset(false, 342);
        assert!(!p.online);
        assert_eq!(p.resets, 1);
        assert_eq!(p.poll(342 + START_MS), Some(vec![0x0f, 0x02, 0x11]));
    }

    #[test]
    fn start_up_then_keys_and_retries() {
        let mut p = Panel::new();
        assert_eq!(p.poll(0), Some(vec![0x0f, 0x02, 0x11]));
        assert_eq!(p.poll(52), None, "waiting before 53 ms announce repeat");
        assert_eq!(p.poll(53), Some(vec![0x0f, 0x02, 0x11]), "repeated at 53 ms");
        assert!(p.receive(&[ACK], 60).is_empty());
        assert!(p.online);
        p.key(9, true);
        p.key(9, true);
        let f = p.poll(70).unwrap();
        assert_eq!(f, frame(CMD_KEYS, &[0, 2, 0, 0, 0, 0]));
        assert_eq!(p.poll(128), None);
        // 4 total attempts at 59 ms intervals when unacknowledged.
        assert_eq!(p.poll(129), Some(f.clone()), "attempt 2");
        assert_eq!(p.poll(188), Some(f.clone()), "attempt 3");
        assert_eq!(p.poll(247), Some(f.clone()), "attempt 4");
        assert_eq!(p.poll(306), None, "gives up after 4 attempts");
        // The unit acknowledges and sends a frame of its own in one go.
        p.key(9, false);
        assert_eq!(p.poll(310).unwrap(), frame(CMD_KEYS, &[0; 6]));
        let mut reply = vec![ACK_WITH_FRAME];
        reply.extend(frame(CMD_LAMPS, &[0, 0, 0, 0x44]));
        assert_eq!(p.receive(&reply, 320), [ACK]);
        assert_eq!(p.from_unit[7].as_deref(), Some(&[0u8, 0, 0, 0x44][..]));
        assert_eq!(p.poll(400), None, "ACK_WITH_FRAME cleared pending");
        assert_eq!(key_bit("NAV"), Some(2));
        assert_eq!(key_bit("POWER"), None);
    }

    #[test]
    fn rotary_direction_and_coalescing() {
        let mut p = Panel::new();
        p.receive(&[ACK], 0);
        // Both knobs: bit 7 = 0 for CW (positive), bit 7 = 1 for CCW (negative).
        p.knob(KNOB_SELECT, 1);
        p.knob(KNOB_SELECT, 2);
        p.knob(KNOB_VOLUME, -3);
        // Same-direction select turns coalesced, and volume shares the empty channel.
        assert_eq!(p.poll(10).unwrap(), frame(CMD_ROTARY, &[0x83, 0, 0x03, 0]));
        p.receive(&[ACK], 15);
        p.knob(KNOB_SELECT, -2);
        assert_eq!(p.poll(20).unwrap(), frame(CMD_ROTARY, &[0, 0, 0x82, 0]));
        assert_eq!(p.poll(20 + ROTARY_RETRY_MS), Some(frame(CMD_ROTARY, &[0, 0, 0x82, 0])));
    }

    #[test]
    fn state_b_on_0x16_at_boot() {
        let mut p = Panel::new();
        assert_eq!(p.poll(0), Some(vec![0x0f, 0x02, 0x11]));
        // 0x16 during announce moves into state B after 258 ms.
        let mut seq = vec![ACK_WITH_FRAME];
        seq.extend(frame(0x02, &[0x40, 0x1d, 0x4b, 0x42, 0x40, 0x00, 0x40, 0x01, 0xff, 0x05]));
        assert!(p.receive(&seq, 10).is_empty());
        assert!(!p.online);
        assert!(p.state_b);
        p.key(2, true);
        assert_eq!(p.poll(267), None);
        assert_eq!(p.poll(268), Some(vec![0x18, 0x03, 0x80, 0x9b]));
        assert_eq!(p.poll(268 + STATE_B_INTERVAL_MS), Some(vec![0x18, 0x03, 0x80, 0x9b]));
    }

    #[test]
    fn dimmer_and_lamps() {
        let mut p = Panel::new();
        p.receive(&[ACK], 0);
        // Init dimmer frame: C = 0x3070 (full off-time), all on-times = 0 -> dark.
        assert_eq!(p.receive(&frame(CMD_DIMMER, &[0, 0, 0, 0, 0x30, 0x70, 0, 0, 0, 0, 0, 0]), 10), [ACK]);
        assert!(!p.lit);
        assert_eq!(p.active_lamps(), 0);
        // Lamps: backlight + NE softkey. Still dark until dimmer on-times > 0.
        assert_eq!(p.receive(&frame(CMD_LAMPS, &[0, 0, 0, 0x44]), 20), [ACK]);
        assert_eq!(p.active_lamps(), 0);
        // Full brightness dimmer: A=B=C=0, B'=0x09B0, A'=0x158E, C'=0x3070.
        assert_eq!(p.receive(&frame(CMD_DIMMER, &[0, 0, 0x09, 0xb0, 0, 0, 0x15, 0x8e, 0, 0, 0x30, 0x70]), 30), [ACK]);
        assert!(p.lit);
        assert_eq!(p.active_lamps(), LAMP_BACKLIGHT | LAMP_NE);
        // Reset turns lighting off.
        p.set_reset(true, 40);
        assert!(!p.lit);
        assert_eq!(p.active_lamps(), 0);
    }

    #[test]
    fn validation_naks() {
        let mut p = Panel::new();
        p.receive(&[ACK], 0);
        assert_eq!(p.receive(&frame(0x04, &[1, 2]), 10), frame(ERROR, &[NAK_ADDRESS]));
        assert_eq!(p.receive(&frame(CMD_LAMPS, &[1, 2, 3, 4, 5, 6]), 20), frame(ERROR, &[NAK_LENGTH]));
        assert_eq!(p.receive(&[0x07, 0x06, 0, 0, 0, 0, 0xff], 30), frame(ERROR, &[NAK_CHECKSUM]));
    }

    // ── Dimmer::from_payload ──────────────────────────────────────────────

    #[test]
    fn dimmer_payload_channel_layout() {
        // Payload order: A_off, B'_on, C_off, A'_on, B_off, C'_on (u16 BE each).
        // Channels A' (a_on) and B' (b_on) drive display brightness.
        let payload: &[u8] = &[
            0x00, 0x01, // A_off
            0x09, 0xb0, // B_on  (b_on = 0x09B0)
            0x30, 0x70, // C_off
            0x15, 0x8e, // A_on  (a_on = 0x158E)
            0x00, 0x02, // B_off
            0x30, 0x70, // C_on  (c_on = 0x3070)
        ];
        let d = Dimmer::from_payload(payload).expect("valid payload");
        assert_eq!(d.a_off, 0x0001);
        assert_eq!(d.b_on,  0x09b0);
        assert_eq!(d.c_off, 0x3070);
        assert_eq!(d.a_on,  0x158e);
        assert_eq!(d.b_off, 0x0002);
        assert_eq!(d.c_on,  0x3070);
        assert!(d.display_lit(), "a_on > 0 → display lit");
    }

    #[test]
    fn dimmer_from_payload_rejects_wrong_length() {
        assert!(Dimmer::from_payload(&[0u8; 11]).is_none(), "too short");
        assert!(Dimmer::from_payload(&[0u8; 13]).is_none(), "too long");
        assert!(Dimmer::from_payload(&[]).is_none());
    }

    #[test]
    fn dimmer_display_lit_uses_a_on_and_b_on() {
        let dark = Dimmer { a_on: 0, b_on: 0, ..Dimmer::default() };
        assert!(!dark.display_lit());
        assert!(Dimmer { a_on: 1, b_on: 0, ..dark }.display_lit(), "a_on alone");
        assert!(Dimmer { a_on: 0, b_on: 1, ..dark }.display_lit(), "b_on alone");
    }

    // ── active_lamps channel gating ───────────────────────────────────────

    #[test]
    fn active_lamps_requires_matching_dimmer_channel() {
        let mut p = online();
        // Turn on every lamp including flash.
        p.receive(&frame(CMD_LAMPS, &[0xff, 0xff, 0xff, 0xff]), 10);
        // With all dimmer on-times at zero only the SD/eject lamps (no dimmer)
        // should be active.
        assert_eq!(p.active_lamps() & (LAMP_NE | LAMP_NW | LAMP_SE | LAMP_SW), 0,
            "softkeys need dimmer B non-zero");
        assert_eq!(p.active_lamps() & (LAMP_BACKLIGHT | LAMP_SCROLL_DIAL | LAMP_VOLUME_DIAL), 0,
            "backlight / dials need dimmer C non-zero");
        // Now set b_on (channel B, softkeys).
        p.dimmer.b_on = 1;
        assert_ne!(p.active_lamps() & (LAMP_NE | LAMP_NW | LAMP_SE | LAMP_SW), 0,
            "softkeys lit once B non-zero");
        // And c_on (channel C, backlight/dials).
        p.dimmer.c_on = 1;
        assert_ne!(p.active_lamps() & LAMP_BACKLIGHT, 0, "backlight lit once C non-zero");
    }

    #[test]
    fn active_lamps_includes_flashing_lamps() {
        let mut p = online();
        // FLASH mask in bytes [0,1], ON mask in bytes [2,3].
        p.receive(&frame(CMD_LAMPS, &[0x00, LAMP_NE as u8, 0x00, 0x00]), 10);
        p.dimmer.b_on = 0x09b0; // channel B active
        // LAMP_NE is flashing, not in ON mask → still counted by active_lamps.
        assert_ne!(p.active_lamps() & LAMP_NE, 0, "flashing lamp counts as active");
    }

    // ── resync command ────────────────────────────────────────────────────

    #[test]
    fn resync_clears_pending() {
        let mut p = online();
        p.key(14, true);
        let f = p.poll(10).unwrap(); // SETUP key frame is now pending
        assert!(p.pending.is_some());
        // Unit sends 0x00 (resync): `00 03 2E 31`
        let resync = frame(CMD_RESYNC, &[0x2e]);
        assert_eq!(p.receive(&resync, 20), [ACK]);
        assert!(p.pending.is_none(), "resync must clear pending");
        // from_unit slot 0 is updated.
        assert_eq!(p.from_unit[0].as_deref(), Some(&[0x2eu8][..]));
        drop(f);
    }

    // ── NAK_CHECKSUM retry ────────────────────────────────────────────────

    #[test]
    fn checksum_nak_retries_immediately_other_naks_give_up() {
        let mut p = online();
        p.key(14, true);
        let f = p.poll(10).unwrap(); // attempt 1 at t=10, KEYS retry interval = 59 ms

        // NAK_CHECKSUM: sets sent = now_ms.saturating_sub(retry_ms).
        // At t=20: sent = max(0, 20-59) = 0.  poll is ready once now_ms >= 0+59 = 59.
        p.receive(&frame(ERROR, &[NAK_CHECKSUM]), 20);
        assert!(p.pending.is_some(), "still pending after checksum NAK");
        assert_eq!(p.poll(58), None, "not yet at t=58");
        let retry = p.poll(59);
        assert_eq!(retry, Some(f.clone()), "frame retransmitted at t=59 after checksum NAK");

        // A NAK_ADDRESS clears pending immediately regardless of timing.
        p.receive(&frame(ERROR, &[NAK_ADDRESS]), 70);
        assert!(p.pending.is_none(), "address NAK clears pending");
        drop(f);
    }

    // ── resets counter ────────────────────────────────────────────────────

    #[test]
    fn reset_counter_only_increments_when_online() {
        // Reset before ever coming online: resets stays 0.
        let mut p = Panel::new();
        p.set_reset(true, 10);
        p.set_reset(false, 20);
        assert_eq!(p.resets, 0, "pre-online reset does not increment counter");

        // Come online, then reset: counter becomes 1.
        p.receive(&[ACK], 70 + START_MS);
        p.set_reset(true, 200);
        assert_eq!(p.resets, 1);
        p.set_reset(false, 210);
        // A second post-online reset: counter becomes 2.
        p.receive(&[ACK], 210 + START_MS);
        p.set_reset(true, 400);
        assert_eq!(p.resets, 2);
    }

    // ── in-reset silence ──────────────────────────────────────────────────

    #[test]
    fn in_reset_poll_and_receive_are_silent() {
        let mut p = Panel::new();
        p.set_reset(true, 0);
        // poll must return None regardless of time.
        assert_eq!(p.poll(1_000_000), None);
        // receive must return nothing and not change state.
        let r = p.receive(&[ACK], 1_000_000);
        assert!(r.is_empty());
        assert!(!p.online);
    }

    // ── knob ignored when not online ──────────────────────────────────────

    #[test]
    fn knob_during_announce_is_dropped() {
        // Panel starts in Announcing state; knob calls must be dropped.
        let mut p = Panel::new();
        p.knob(KNOB_VOLUME, 5);
        p.knob(KNOB_SELECT, -3);
        // Bring online; no rotary frame should be queued.
        p.receive(&[ACK], START_MS);
        assert_eq!(p.poll(START_MS + 1), None, "no queued rotary after online");
    }

    // ── knob coalescing saturation ────────────────────────────────────────

    #[test]
    fn knob_coalescing_clamps_at_0x7f() {
        let mut p = online();
        // 200 CW detents on the select knob: should clamp count to 0x7f.
        p.knob(KNOB_SELECT, 200);
        let f = p.poll(10).unwrap();
        // Frame: CMD_ROTARY d[0]=0 d[1]=0 d[2]=count d[3]=0
        assert_eq!(f[4], 0x7f, "count clamped at 0x7f");
        assert_eq!(f[4] & 0x80, 0, "CW: bit 7 clear");
    }

    // ── bad frame length byte < 2 ─────────────────────────────────────────

    #[test]
    fn bad_frame_length_below_2_sends_length_nak() {
        let mut p = online();
        // A raw byte stream where L=1 (< 2 minimum).
        let bad = vec![CMD_LAMPS, 0x01, CMD_LAMPS.wrapping_add(0x01)];
        let resp = p.receive(&bad, 10);
        assert_eq!(resp, frame(ERROR, &[NAK_LENGTH]),
            "frame with L < 2 must NAK with NAK_LENGTH");
    }

    // ── key_bit lookup ────────────────────────────────────────────────────

    #[test]
    fn key_bit_returns_correct_bits_for_all_named_keys() {
        // Spot-check a selection covering each key byte.
        assert_eq!(key_bit("INFO"),     Some(1));
        assert_eq!(key_bit("NAV"),      Some(2));
        assert_eq!(key_bit("TEL"),      Some(3));
        assert_eq!(key_bit("NAME"),     Some(5));
        assert_eq!(key_bit("MEDIA"),    Some(6));
        assert_eq!(key_bit("RADIO"),    Some(7));
        assert_eq!(key_bit("SOFT_TR"),  Some(10));
        assert_eq!(key_bit("SOFT_TL"), Some(9));
        assert_eq!(key_bit("RETURN"),   Some(11));
        assert_eq!(key_bit("SETUP"),    Some(14));
        assert_eq!(key_bit("CAR"),      Some(15));
        assert_eq!(key_bit("NEXT"),     Some(19));
        assert_eq!(key_bit("PREV"),     Some(21));
        assert_eq!(key_bit("SOFT_BR"),  Some(22));
        assert_eq!(key_bit("SOFT_BL"),  Some(23));
        assert_eq!(key_bit("CD_EJECT"), Some(31));
        assert_eq!(key_bit("SELECT"),   Some(44));
        // Unknown key → None.
        assert_eq!(key_bit("POWER"),    None);
        assert_eq!(key_bit(""),         None);
    }

    // ── Parser::reset ─────────────────────────────────────────────────────

    #[test]
    fn parser_reset_drops_partial_frame() {
        let mut p = Parser::default();
        // Push first two bytes of a 4-byte frame (not yet complete).
        assert_eq!(p.push(CMD_LAMPS), None);
        assert_eq!(p.push(0x06), None); // L=6 → 6 bytes total
        // Reset the parser (line went quiet).
        p.reset();
        // The old partial bytes are gone; a fresh ACK is now parsed cleanly.
        let r = p.push(ACK);
        assert_eq!(r, Some(FromUnit::Ack));
    }

    // ── 100 ms inter-byte gap resets the parser ───────────────────────────

    #[test]
    fn stale_partial_frame_is_dropped_after_gap() {
        let mut p = online();
        // Push half a valid frame; hold off for 101 ms.
        // Simulate a stale partial frame by injecting bytes manually.
        // We exercise this via Panel::receive gap detection.
        p.last_rx_ms = 0;
        // First chunk at t=0 (incomplete: CMD_LAMPS + length only).
        // Provide two of the six bytes needed; the gap test fires at the next call.
        p.receive(&[CMD_LAMPS, 0x06], 0);
        // 101 ms later: parser should have been reset; feeding a valid frame now
        // should succeed.
        let resp = p.receive(&frame(CMD_LAMPS, &[0, 0, 0, 0x04]), 101);
        assert_eq!(resp, [ACK], "parser reset after 100 ms gap; full frame accepted");
        assert_eq!(p.lamps_on, 0x0004);
    }
}
