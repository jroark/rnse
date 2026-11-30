use rnse::fw;
use rnse::machine::Machine;
use rnse::sh4::cpu::Stop;

fn usage() -> ! {
    eprintln!(
        "usage:\n  rnse info <disc.iso | LOADING.KWI>\n  rnse extract <disc.iso | LOADING.KWI> <out-dir>\n  rnse repack <disc.iso | LOADING.KWI> <dir> <out>   a copy of the disc with the\n                                       modules in <dir> (as extract writes\n                                       them) put in, checksums put right\n  rnse custom <disc.iso> <variant> <program.bin> <out.iso> [--index NNNN]\n                                       a copy of the disc with a program of\n                                       your own as that variant's loader,\n                                       and optionally another software index\n                                       (see rnse-sdk's docs/custom-firmware.md)\n  rnse reindex <disc.iso> <variant> <NNNN> <out.iso>
                                       a copy of the disc with another
                                       software index for that variant: a
                                       unit takes a disc for an update when
                                       its index is higher than the installed
                                       one's in the second and third digit
  rnse staged <disc.iso> <variant> <program.bin> <out.iso> [--index NNNN]
                                       a copy of a 193's disc with a program
                                       behind the module APFM, called at the
                                       stages of the stock software's start
                                       (the first two on a unit: docs/firmware-format.md, \"A
                                       program behind a module\")
  rnse firmware <disc.iso> <variant> <program.bin> <out.iso> [--index NNNN]\n               [--swap <swap.bin>] [--kernel <VMLINUX.BIN>]\n                                       a copy of the disc with a program of\n                                       the SDK in the operating system's\n                                       place: installed by the disc's own\n                                       loader, started by the boot ROM at\n                                       every start (192; see \"A program in\n                                       flash\" in rnse-sdk's docs/custom-firmware.md).\n                                       --swap: what a unit without software\n                                       runs from this disc in place of the\n                                       installation (rnse-sdk's examples/swap)\n                                       --kernel: a Linux kernel in the\n                                       application's place, for\n                                       rnse-linux's linuxboot as the program\n                                       (rnse-linux's docs/linux.md; needs --swap)\n  rnse report <can-log> [--rom <out.bin>]
                                       what rnse-sdk's examples/report sent from a
                                       unit: its registers, and its boot ROM
                                       into a file (candump logs and others)
  rnse card <out.img> <folder> [--disc <disc.iso>]
                                       an SD card image for --sd-card: the
                                       folder's files on a FAT16 partition,
                                       and a disc's volume, if given, in a
                                       second partition of type 0x96
  rnse loader <disc.iso> [options]     run the update loader (LDM)\n  rnse boot <disc.iso> [options]       install the firmware and start it\n  rnse ui <disc.iso> [ui options]      run it with the faceplate in a browser\n\nui options:\n  --port N           port to serve on (default 8080)\n  --bind ADDR        address to listen on (default 127.0.0.1)\n  --loader           run the update loader instead of the installed firmware\n  --no-ignition      start with the ignition off\n  --no-disc          start with an empty CD drive\n  --variant NAME     hardware variant (default V220, or the disc's first)\n  --nav-disc FILE    put a navigation disc in the drive (see below)\n  --gps LAT,LON      a GPS fix at that place (see below).  Without it the\n                     193 is in San Francisco; --no-gps for no fix at all\n  --sd-card FILE     an SD card image, read-only, in a slot: of the 193 the\n                     one its software calls SD2 (physical slot 2), of the\n                     192 the first; a second --sd-card fills the other\n                     slot (in `boot`), and FILE \"none\" leaves one empty.\n                     See `rnse card`\n  --serial AUZ...    the unit's serial number (see below)\n  --installed-index NNNN  the installed software says it has this index, so\n                     that a disc with a higher one is taken for an update\n                     and its loader started (as for `boot`)\n  --pin NNNN         set the unit's four-digit anti-theft PIN in flash\n  --pin-lock         lock the unit so it demands its anti-theft PIN (193;\n                     default PIN 1234 unless --pin is given)\n  --pin-lock         show the anti-theft PIN entry screen (193, V575 10AA)\n\noptions:\n  --variant NAME     hardware variant (default V220)\n  --cycles N         stop after N CPU cycles (default 200000000)\n  --io-log [N]       log device accesses (first N per address, default 4)\n  --onchip-log       include SH-4 on-chip registers in the log\n  --log-after N      start the device log only after N cycles\n  --gpio PORT=HEX    level on input port 2, 3 or 4 (experimental)\n  --screenshot FILE  write the display contents as a PNG when stopping\n  --save-flash FILE  write the flash contents to FILE when stopping\n  --trace-exc        log every exception and interrupt\n  --ignition         send the ignition lock status frame (271: key in, ignition on)\n  --pin NNNN         set the unit's four-digit anti-theft PIN in flash\n                     (0000-9999): plaintext at 0x00ffe031 on the 192,\n                     AES-128 encrypted at 0x03ff403a on the 193\n  --pin-lock         seed the 193's SRAM anti-theft block so the unit\n                     demands its PIN on boot (default PIN 1234 unless\n                     --pin is given)\n  --pin-lock         make the unit demand its anti-theft PIN: it shows the\n                     PIN entry screen, as after a loss of power (193, V575\n                     software 10AA; the right PIN is not modelled)\n  --can ID:HEX[@MS]  send a CAN frame every MS milliseconds (default 100),\n                     e.g. --can 635:6400@200\n  --trace-can        log CAN frames in both directions\n  --trace-serial     log the serial links (radio processor, faceplate)
  --trace-ge         log what the 193's graphics engine draws\n  --no-radio         leave the radio processor's link unanswered\n  --no-panel         leave the faceplate controller's link unanswered\n  --key KEY@MS[+HOLD]  press a faceplate key at MS milliseconds for HOLD ms\n                     (default 200).  KEY is RADIO, MEDIA, NAME, TEL, NAV,\n                     INFO, CAR, SETUP, RETURN, PREV, NEXT, SELECT, EJECT,\n                     SOFT_TL, SOFT_TR, SOFT_BL, SOFT_BR, CD_EJECT, or a\n                     key state bit number (0-47)\n  --knob K:N@MS      turn knob K (0 volume, 1 select) by N detents at MS\n                     milliseconds, positive = clockwise\n  --shot MS:FILE     also write a screenshot at MS milliseconds\n  --peek ADDR[,LEN]  hex dump of LEN bytes of memory (default 16) at the end\n  --trace-calls A:B  list the subroutines called between A and B ms\n  --radio-keepalive S  the radio processor restarts the unit after S\n                     seconds without its keep-alive: 81 [06] on the 192\n                     (default 420), 8a on the 193 (default 815), each\n                     about what a unit took; 0: never\n  --profile FILE     sample where the CPU is every 20,000 cycles and write\n                     the counts by address to FILE (tools/profile.py adds\n                     them up by function of an ELF file)\n  --trace-coral      dump the display lists sent to the graphics chip\n  --only-layer N     screenshot shows display layer N (0-5) alone\n  --surface A,S,W,H,FILE  save a 16 bpp off-screen surface at video memory\n                     address A (hex), S pixels per line, as a PNG\n  --trace-atapi      log CD drive commands\n  --trace-flash      log every write to the flash memory: the commands\n                     and the words programmed\n  --trace-sd         log SD card commands, and on the 192 what the slots'\n                     signal processors do with their peripheral registers\n  --trace-dsp        log the words on the host ports of the 192's two signal\n                     processors (their program's download included)\n  --dsp-tp ADDR[+N]  print a signal processor's registers each time it\n                     reaches ADDR (hex) of its program, and list the N\n                     instructions it executes from there\n  --watch-nvram A[-B]  print the 192's writes to its battery-backed memory\n                     at offsets A to B (hex)\n  --dsp-watch A[-B]  print a signal processor's stores to data memory at\n                     addresses A to B (hex)\n  --watch-store A[-B]  note the CPU's stores to memory at A to B (hex; any\n                     of an address's aliases) and list the last 32, with the\n                     PC of each, at the end: what wrote over something\n  --trace-sound      log the 193's sound output: the blocks its software\n                     queues for the serial sound interface\n  --trace-bios       log boot ROM service calls (boot only)\n  --flash FILE       boot from a flash image saved by `loader --save-flash`\n  --no-disc          start with an empty CD drive\n  --disc-in MS       start with an empty drive and put the disc in at MS\n                     milliseconds, as someone would while the unit runs\n  --disc-back MS     push the disc that the unit has ejected back in at MS\n                     milliseconds (may be given more than once)\n  --spin-up MS       how long the drive takes over a disc that goes in\n                     before it can be read (default 2700 on the 192, as\n                     measured, and 6000 on the 193)\n  --settle MS        a 192's drive does not turn a disc it has loaded\n                     until it is told to start, and says 2/04/04 until\n                     then; MS is how long it takes to be ready after\n                     that (default 5650, as measured).  On the 193: the\n                     drive is not ready for MS milliseconds by itself\n                     (default 0)\n  --eject-time MS    an eject takes MS milliseconds of \"not ready\", then\n                     the medium may have changed, then three seconds of\n                     \"no medium, tray closed\" (default on the 192: 3600,\n                     as measured; 0, at once, on the 193)\n  --attention-first  the drive says that the medium may have changed as\n                     soon as a disc goes in, before it is ready, instead\n                     of when it is\n  --attention-both   it says so then and again when the disc is ready\n  --loading-sense K/CC/QQ  what the drive answers while it loads a disc:\n                     sense key, code and qualifier in hex.  The default is\n                     2/04/00 (not ready), which is what the stock software\n                     works with; 2/04/01 is the usual becoming-ready\n  --drive-times      the drive takes time to seek and to read (120 ms and\n                     5.5 ms a sector on the 192, as measured, 1.5 ms on\n                     the 193) instead of answering at once;\n                     --strict has this as well\n  --nav-disc FILE    start with a navigation disc in the drive: an ISO image,\n                     or the image of an SD card that has the disc's volume\n                     in a partition of type 0x96\n  --sd-card FILE     an SD card image, read-only, in a slot: of the 193 the\n                     one its software calls SD2 (physical slot 2), of the\n                     192 the first; a second --sd-card fills the other\n                     slot (in `boot`), and FILE \"none\" leaves one empty.\n                     See `rnse card`\n  --sd-undetected    the 193's first card (SD2) answers but its slot's
                     card-detect switch is open: a device wired to the
                     back of the slot with no card in it.  The stock
                     software then leaves the slot alone
  --sd-old           the cards are of version 1 of the SD specification, as\n                     small old ones are: no answer to CMD8, and busy for\n                     a few rounds before they are ready (192)\n  --sd-mmc           the cards are MultiMediaCards: no application\n                     commands, CMD1, an address the host gives (192)\n  --sd-deaf N        the cards answer nothing after their first N starts\n                     (CMD0), as one that is not awake yet (192)\n  --sd-in MS         the cards go in at MS milliseconds instead of being\n                     there from the start\n  --sd-out MS        the cards are taken out at MS milliseconds\n  --gps LAT,LON[,COURSE]  a GPS fix at that place, in degrees (193, V575\n                     software 0320 only), e.g. --gps 41.8781,-87.6298,90\n  --drive KMH[,TURN][@MS]  the car moves (193): speed pulses, the gyroscope\n                     (TURN in degrees per second to the right) and the\n                     GPS fix along its course, from MS milliseconds on\n  --car-type N       code the unit for car type N, 1-7 (193).  Only type 5\n                     counts speed pulses; --drive codes it so unless told\n  --serial AUZ...    the unit's serial number (14 characters).  On the 193 a\n                     navigation disc can be tied to one unit's number\n  --audio-cd NxS     start with an audio CD of N tracks of S seconds each,\n                     every track a tone of its own pitch; or\n  --audio-cd A.wav,B.wav  with an audio CD of these recordings (16-bit,\n                     44.1 kHz, stereo), one track each\n  --wav FILE         write what the unit plays during the run to FILE (44.1\n                     kHz stereo): the drive's audio output through the\n                     amplifier, that is, silent unless the unit has the CD\n                     as its source, and at the volume it has set\n  --unmodelled       at the end list the hardware the software used that\n                     the emulator has no model of, as --strict does,\n                     without the rest of --strict (for stock software)\n  --strict           start with arbitrary data in RAM instead of zeroes, let\n                     the watchdog bite from the start, model the CPU's\n                     instruction and data caches, start a loader with the\n                     timers running and their interrupts open, and at the\n                     end list the hardware the software used that the\n                     emulator has no model of\n  --cpu-ratio N      CPU clock as a multiple of the peripheral clock (192: 4,\n                     that is 235 MHz; 193: 8, 400 MHz).  An instruction\n                     counts as a cycle, so this is how fast the CPU is\n                     taken to be against the timers; it is an estimate\n  --boot-rom FILE    start from reset with FILE, the boot ROM read from a\n                     unit (`rnse report --rom`), in the stand-in's place:\n                     nothing is started for it and no service is answered\n                     by the emulator (192, boot only)\n  --nvram FILE       start with FILE in the battery-backed memory: what a\n                     unit has saved there over the years, as\n                     rnse-sdk's `examples/suite` sends it out (boot only)\n  --installed-index IDX  the installed software reports software index IDX\n                     (four digits) instead of the disc's, so that the disc\n                     in the drive counts as an update (boot only)\n  --can-peers        agree to the transport channels the unit asks the\n                     instrument cluster (6c0/6c1) and the telephone module\n                     (6c4/6c5) for, acknowledge what it sends on them and\n                     print it; nothing is answered beyond the transport\n  --tel-say TEXT@MS  with --can-peers: the telephone module says the line\n                     TEXT on its channel at MS milliseconds (for finding out\n                     what the unit answers)\n  --can-alone        no other node on the CAN bus, as on a bench: nothing\n                     arrives and nothing sent is acknowledged\n  --gdb PORT         wait for GDB on 127.0.0.1:PORT (`target remote :PORT`)\n                     and run under its control until its `kill`; --cycles\n                     does not apply\n  --break ADDR       stop when PC reaches ADDR (hex)\n  --printf ADDR      address of the OS's printf; its messages are printed as\n                     \"[fw] ...\".  Known for V220 software 0815 and then on\n                     by default; --no-printf turns it off\n  --tp ADDR          print registers each time PC reaches ADDR, and continue\n  --args A,B,C       r4,r5,r6 passed to the loader (default 0,0,0)"
    );
    std::process::exit(2);
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.is_empty() {
        usage();
    }
    let res = match args[0].as_str() {
        "info" if args.len() == 2 => info(&args[1]),
        "extract" if args.len() == 3 => extract(&args[1], &args[2]),
        "repack" if args.len() == 4 => repack(&args[1], &args[2], &args[3]),
        "custom" if args.len() == 5 => custom(&args[1], &args[2], &args[3], &args[4], None),
        "custom" if args.len() == 7 && args[5] == "--index" => custom(&args[1], &args[2], &args[3], &args[4], Some(&args[6])),
        "reindex" if args.len() == 5 => reindex(&args[1], &args[2], &args[3], &args[4]),
        "staged" if args.len() == 5 => staged(&args[1], &args[2], &args[3], &args[4], None),
        "staged" if args.len() == 7 && args[5] == "--index" => staged(&args[1], &args[2], &args[3], &args[4], Some(&args[6])),
        "firmware" if args.len() >= 5 => firmware(&args[1], &args[2], &args[3], &args[4], &args[5..]),
        "report" if args.len() == 2 => report(&args[1], None),
        "report" if args.len() == 4 && args[2] == "--rom" => report(&args[1], Some(&args[3])),
        "card" if args.len() == 3 => card(&args[1], &args[2], None),
        "card" if args.len() == 5 && args[3] == "--disc" => card(&args[1], &args[2], Some(&args[4])),
        "loader" if args.len() >= 2 => run(&args[1], &args[2..], true),
        "boot" if args.len() >= 2 => run(&args[1], &args[2..], false),
        "ui" if args.len() >= 2 => ui(&args[1], &args[2..]),
        _ => usage(),
    };
    if let Err(e) = res {
        eprintln!("rnse: {}", e);
        std::process::exit(1);
    }
}

fn info(path: &str) -> Result<(), Box<dyn std::error::Error>> {
    let image = std::fs::read(path)?;
    if let Ok(iso) = fw::Iso::new(&image) {
        println!("ISO 9660 volume \"{}\", {} files", iso.volume_label(), iso.walk().len());
    }
    for v in fw::load_variants(&image)? {
        match fw::IndexInfo::from_disc(&image, &v.name) {
            // The index is what the installed software compares with
            // its own to decide whether the disc is an update.
            Some(index) if !index.sofidx.is_empty() => println!("\nvariant {}  software {}  index {}", v.name, v.version, index.sofidx),
            _ => println!("\nvariant {}  software {}", v.name, v.version),
        }
        println!("  {:<5} {:<4} {:<9} {:<12} {:<9} {:>10} {:>9}  {:<8} entry points", "name", "kind", "version", "built", "", "load", "size", "checksum");
        for m in &v.modules {
            println!(
                "  {:<5} {:<4} {:<9} {:<12} {:<9} {:>#10x} {:>#9x}  {:<8} {:08x} {:08x} {:08x}",
                m.name,
                m.kind,
                m.version,
                m.build_date,
                m.build_time,
                m.load_addr,
                m.size,
                if m.checksum_ok() { "ok" } else { "BAD" },
                m.entries[0],
                m.entries[1],
                m.entries[2]
            );
        }
    }
    Ok(())
}

fn extract(path: &str, out: &str) -> Result<(), Box<dyn std::error::Error>> {
    let image = std::fs::read(path)?;
    for v in fw::load_variants(&image)? {
        let dir = std::path::Path::new(out).join(&v.name);
        std::fs::create_dir_all(&dir)?;
        for m in &v.modules {
            let p = dir.join(format!("{}.BIN", m.name));
            std::fs::write(&p, &m.data)?;
            println!("{}", p.display());
        }
    }
    Ok(())
}

/// Write a copy of an update disc with the modules found in `dir` (laid
/// out as `extract` writes them) in place of the disc's.
/// Put a program of the user's own in a variant's loader slot.
/// What `rnse-sdk's examples/report` sent from a unit, out of a log of the
/// CAN frames, and the boot ROM into a file.
fn report(log: &str, rom: Option<&String>) -> Result<(), Box<dyn std::error::Error>> {
    let text = String::from_utf8_lossy(&std::fs::read(log)?).into_owned();
    let frames = rnse::report::frames(&text);
    let r = rnse::report::Report::from_frames(&frames);
    if r.frames == 0 {
        return Err(format!("no frames of the report (identifiers 7F0-7F4) among the {} frames in {}", frames.len(), log).into());
    }
    print!("{}", r.describe());
    if let Some(path) = rom {
        match r.rom_bytes() {
            Ok(bytes) if r.crc == Some(rnse::report::crc32(&bytes)) => {
                std::fs::write(path, &bytes)?;
                println!("{}: written", path);
            }
            Ok(_) => return Err("the ROM is all there but does not have the unit's check sum: not written".into()),
            Err(_) => return Err("the ROM is not all there: not written (log a few more rounds)".into()),
        }
    }
    Ok(())
}

/// An SD card image with what a folder holds on its FAT partition
/// and, if given, a disc's volume in a second partition of type 0x96.
fn card(out: &str, dir: &str, disc: Option<&String>) -> Result<(), Box<dyn std::error::Error>> {
    let entries = rnse::fat::Entry::dir(std::path::Path::new(dir))?;
    let volume = match disc {
        Some(path) => Some(std::fs::read(path)?),
        None => None,
    };
    let image = rnse::fat::card("RNSE", &entries, volume.as_deref().map(|v| (0x96, v)))?;
    std::fs::write(out, &image)?;
    println!("{}: {} MiB, {} entries at the top{}", out, image.len() >> 20, entries.len(),
        if disc.is_some() { ", the disc in a second partition" } else { "" });
    Ok(())
}

fn firmware(path: &str, variant: &str, program: &str, out: &str, rest: &[String]) -> Result<(), Box<dyn std::error::Error>> {
    let (mut index, mut swap, mut kernel) = (None, None, None);
    let mut i = 0;
    while i + 1 < rest.len() {
        match rest[i].as_str() {
            "--index" => index = Some(rest[i + 1].clone()),
            "--swap" => swap = Some(std::fs::read(&rest[i + 1])?),
            "--kernel" => kernel = Some(std::fs::read(&rest[i + 1])?),
            other => return Err(format!("firmware: unknown option {}", other).into()),
        }
        i += 2;
    }
    if i != rest.len() {
        return Err("firmware: an option without its value".into());
    }
    let image = std::fs::read(path)?;
    let payload = std::fs::read(program)?;
    if kernel.is_some() && swap.is_none() {
        // A unit whose Linux has been taken out must not install it again
        // from this disc: the guard is the only way out of it.
        return Err("firmware: --kernel wants --swap too (rnse-linux's docs/linux.md, \"Linux in flash\")".into());
    }
    let mut new = fw::firmware_disc_with_kernel(&image, &variant.to_uppercase(), &payload, swap.as_deref(), kernel.as_deref())?;
    if let Some(index) = &index {
        let old = fw::set_disc_index(&mut new, &variant.to_uppercase(), index)?;
        println!("software index of the disc: {} instead of {}", index, old);
    }
    std::fs::write(out, new)?;
    println!("wrote {}: an update disc whose operating system is the program.", out);
    if let Some(k) = &kernel {
        println!("The application's place holds a Linux kernel of {} bytes for the program to start (rnse-linux's docs/linux.md).", k.len());
    }
    println!("The disc's loader installs it; the boot ROM then starts the program at every start, and the stock");
    if kernel.is_some() {
        println!("software is gone until the guard takes Linux out: switch the unit off and on four times before");
        println!("the GUI has been up for ten seconds, with the stock disc in the drive.  Read \"Linux in flash\" in");
        println!("rnse-linux's docs/linux.md first.");
    } else {
        println!("software is gone until an update disc puts it back (the program's firmware_remove, then a restart");
        println!("with the stock disc in the drive).  Read \"A program in flash\" in rnse-sdk's docs/custom-firmware.md first.");
    }
    match swap {
        Some(_) => println!("A unit without software that finds this disc runs the --swap program, not the installation."),
        None => println!("warning: without --swap a unit whose program was taken out installs it again from this disc for as long as it is in the drive."),
    }
    Ok(())
}

fn custom(path: &str, variant: &str, program: &str, out: &str, index: Option<&String>) -> Result<(), Box<dyn std::error::Error>> {
    let image = std::fs::read(path)?;
    let payload = std::fs::read(program)?;
    let (mut new, places) = fw::custom_loader(&image, &variant.to_uppercase(), &payload)?;
    if let Some(index) = index {
        let old = fw::set_disc_index(&mut new, &variant.to_uppercase(), index)?;
        println!("software index of the disc: {} instead of {}", index, old);
    }
    for place in &places {
        println!("replaced the loader in {}", place);
    }
    if payload.len() >= 0x14 && &payload[0x10..0x14] == fw::SDK_MARK {
        println!("the stock loader is packed into the image: the program can end by starting it (stock_update)");
    }
    if places.len() < 2 {
        println!("warning: the loader's own file was not found on the disc; the boot ROM would still load the old one");
    }
    std::fs::write(out, new)?;
    println!("wrote {}; try it with: rnse loader {} --variant {}", out, out, variant.to_uppercase());
    if index.is_none() {
        println!("a unit starts it only if its installed software index is lower than the disc's (--index NNNN sets the disc's)");
    }
    Ok(())
}

/// `rnse reindex`: a copy of a disc with another software index for one
/// variant, and nothing else changed.
fn reindex(path: &str, variant: &str, index: &str, out: &str) -> Result<(), Box<dyn std::error::Error>> {
    let mut image = std::fs::read(path)?;
    let old = fw::set_disc_index(&mut image, &variant.to_uppercase(), index)?;
    std::fs::write(out, image)?;
    println!("wrote {}: software index {} instead of {} for {}", out, index, old, variant.to_uppercase());
    Ok(())
}

/// `rnse staged`: a program behind the module APFM of a 193's software.
fn staged(path: &str, variant: &str, program: &str, out: &str, index: Option<&String>) -> Result<(), Box<dyn std::error::Error>> {
    let image = std::fs::read(path)?;
    let program = std::fs::read(program)?;
    let variant = variant.to_uppercase();
    let mut new = fw::staged_disc(&image, &variant, &program)?;
    if let Some(index) = index {
        let old = fw::set_disc_index(&mut new, &variant, index)?;
        println!("software index of the disc: {} instead of {}", index, old);
    }
    let module = fw::load_variants(&new)?.into_iter().find(|v| v.name == variant).and_then(|v| v.module("APFM").cloned()).ok_or("the new disc has no APFM")?;
    println!("APFM of {}: {:#x} bytes at {:08x}, the program in it at {:08x}", variant, module.size, module.load_addr, u32::from_be_bytes([program[4], program[5], program[6], program[7]]));
    std::fs::write(out, new)?;
    println!("wrote {}; install it in the emulator with: rnse loader {} --variant {} --cycles 60000000000 --save-flash flash.img", out, out, variant);
    Ok(())
}

/// An audio CD from `--audio-cd`: `NxS` for N tracks of S seconds, each
/// a tone of its own pitch, or WAV files (16-bit, 44.1 kHz, stereo)
/// separated by commas, one per track.
fn audio_disc(spec: &str) -> Result<rnse::dev::atapi::AudioDisc, Box<dyn std::error::Error>> {
    use rnse::dev::atapi::AudioDisc;
    if let Some((tracks, seconds)) = spec.split_once('x') {
        if let (Ok(tracks), Ok(seconds)) = (tracks.parse(), seconds.parse()) {
            return Ok(AudioDisc::uniform(tracks, seconds));
        }
    }
    let mut recordings = Vec::new();
    for path in spec.split(',') {
        let file = std::fs::read(path).map_err(|e| format!("{}: {} (--audio-cd wants TRACKSxSECONDS, e.g. 12x200, or WAV files)", path, e))?;
        recordings.push(rnse::wav::decode_cd(&file).map_err(|e| format!("{}: {}", path, e))?);
    }
    Ok(AudioDisc::from_tracks(&recordings))
}

fn repack(path: &str, dir: &str, out: &str) -> Result<(), Box<dyn std::error::Error>> {
    let image = std::fs::read(path)?;
    let dir = std::path::Path::new(dir);
    let (new, changed) = fw::repack(&image, &|variant, name| std::fs::read(dir.join(variant).join(format!("{}.BIN", name))).ok())?;
    for (variant, name, old, sum) in &changed {
        println!("{} {}: replaced, checksum {:08x} -> {:08x}", variant, name, old, sum);
    }
    if changed.is_empty() {
        println!("no module differs from the disc's: the copy is identical");
    }
    std::fs::write(out, new)?;
    Ok(())
}

struct Opts {
    variant: String,
    cycles: u64,
    io_log: Option<u32>,
    onchip_log: bool,
    trace_exc: bool,
    breaks: Vec<u32>,
    args: [u32; 3],
    screenshot: Option<String>,
    trace_atapi: bool,
    trace_sd: bool,
    trace_flash: bool,
    trace_dsp: bool,
    dsp_tracepoints: Vec<(u16, u32)>,
    dsp_watch: Option<(u16, u16)>,
    nvram_watch: Option<(u32, u32)>,
    disc_in: Option<u64>,
    spin_up: Option<u64>,
    settle: Option<u64>,
    eject_time: Option<u64>,
    drive_times: bool,
    attention_first: bool,
    attention_again: bool,
    loading_sense: Option<(u8, u8, u8)>,
    cpu_ratio: Option<u64>,
    trace_sound: bool,
    no_disc: bool,
    strict: bool,
    unmodelled: bool,
    gdb: Option<u16>,
    can_alone: bool,
    can_peers: bool,
    tel_says: Vec<(u64, String)>,
    installed_index: Option<String>,
    boot_rom: Option<String>,
    nvram: Option<String>,
    audio_cd: Option<String>,
    wav: Option<String>,
    nav_disc: Option<String>,
    gps: Option<rnse::dev::gps::Gps>,
    drive: Option<rnse::machine::Drive>,
    car_type: Option<u8>,
    sd_card: Vec<String>,
    sd_old: bool,
    sd_undetected: bool,
    sd_deaf: u32,
    sd_mmc: bool,
    sd_in: Option<u64>,
    disc_back: Vec<u64>,
    sd_out: Option<u64>,
    serial: Option<String>,
    tracepoints: Vec<u32>,
    save_flash: Option<String>,
    flash: Option<String>,
    trace_bios: bool,
    log_after: u64,
    gpio: Vec<(usize, u8)>,
    printf_hook: Option<u32>,
    no_printf: bool,
    can: Vec<(rnse::dev::hcan::Frame, u64)>,
    trace_can: bool,
    trace_coral: bool,
    surfaces: Vec<(u32, usize, usize, usize, String)>,
    ignition: bool,
    pin: Option<u16>,
    pin_lock: bool,
    trace_serial: bool,
    trace_ge: bool,
    no_radio: bool,
    no_panel: bool,
    panel_script: Vec<(u64, rnse::machine::PanelAction)>,
    shots: Vec<(u64, String)>,
    call_windows: Vec<(u64, u64)>,
    profile: Option<String>,
    radio_keepalive: Option<u64>,
    peeks: Vec<(u32, u32)>,
    watch_store: Option<(u32, u32)>,
    only_layer: Option<usize>,
}

fn parse_pin(s: &str) -> Result<u16, Box<dyn std::error::Error>> {
    if s.len() != 4 || !s.bytes().all(|b| b.is_ascii_digit()) {
        return Err("--pin wants four decimal digits (0000-9999)".into());
    }
    Ok(s.parse()?)
}

fn parse_opts(args: &[String]) -> Result<Opts, Box<dyn std::error::Error>> {
    let mut o = Opts { variant: "V220".into(), cycles: 200_000_000, io_log: None, onchip_log: false, trace_exc: false, breaks: vec![], args: [0; 3], screenshot: None, trace_atapi: false, trace_sd: false, trace_flash: false, trace_dsp: false, dsp_tracepoints: vec![], dsp_watch: None, nvram_watch: None, disc_in: None, spin_up: None, settle: None, eject_time: None, drive_times: false, attention_first: false, attention_again: false, loading_sense: None, cpu_ratio: None, trace_sound: false, no_disc: false, strict: false, unmodelled: false, gdb: None, can_alone: false, can_peers: false, tel_says: vec![], installed_index: None, boot_rom: None, nvram: None, audio_cd: None, wav: None, nav_disc: None, gps: None, drive: None, car_type: None, sd_card: vec![], sd_old: false, sd_undetected: false, sd_deaf: 0, sd_mmc: false, sd_in: None, disc_back: vec![], sd_out: None, serial: None, tracepoints: vec![], save_flash: None, flash: None, trace_bios: false, log_after: 0, gpio: vec![], printf_hook: None, no_printf: false, can: vec![], trace_can: false, trace_coral: false, surfaces: vec![], ignition: false, pin: None, pin_lock: false, trace_serial: false, trace_ge: false, no_radio: false, only_layer: None, no_panel: false, panel_script: vec![], shots: vec![], call_windows: vec![], profile: None, radio_keepalive: None, peeks: vec![], watch_store: None };
    let mut i = 0;
    while i < args.len() {
        let next = |i: &mut usize| -> Result<&String, Box<dyn std::error::Error>> {
            *i += 1;
            args.get(*i).ok_or_else(|| format!("{} needs a value", args[*i - 1]).into())
        };
        match args[i].as_str() {
            "--variant" => o.variant = next(&mut i)?.to_uppercase(),
            "--cycles" => o.cycles = next(&mut i)?.replace('_', "").parse()?,
            "--io-log" => {
                o.io_log = Some(4);
                if let Some(n) = args.get(i + 1).and_then(|s| s.parse().ok()) {
                    o.io_log = Some(n);
                    i += 1;
                }
            }
            "--onchip-log" => o.onchip_log = true,
            "--gpio" => {
                let v = next(&mut i)?;
                let (p, val) = v.split_once('=').ok_or("--gpio wants PORT=HEX")?;
                o.gpio.push((p.parse()?, u8::from_str_radix(val, 16)?));
            }
            "--log-after" => o.log_after = next(&mut i)?.replace('_', "").parse()?,
            "--trace-atapi" => o.trace_atapi = true,
            "--trace-sd" => o.trace_sd = true,
            "--trace-flash" => o.trace_flash = true,
            "--trace-dsp" => o.trace_dsp = true,
            "--watch-nvram" => {
                let a = next(&mut i)?;
                let (from, to) = a.split_once('-').unwrap_or((a, a));
                o.nvram_watch = Some((u32::from_str_radix(from, 16)?, u32::from_str_radix(to, 16)?));
            }
            "--watch-store" => {
                let a = next(&mut i)?;
                let (from, to) = a.split_once('-').unwrap_or((a, a));
                let from = u32::from_str_radix(from.trim_start_matches("0x"), 16)? & 0x1fff_ffff;
                let to = u32::from_str_radix(to.trim_start_matches("0x"), 16)? & 0x1fff_ffff;
                o.watch_store = Some((from, to.max(from) + 1));
            }
            "--dsp-watch" => {
                let a = next(&mut i)?;
                let (from, to) = a.split_once('-').unwrap_or((a, a));
                o.dsp_watch = Some((u16::from_str_radix(from, 16)?, u16::from_str_radix(to, 16)?));
            }
            "--dsp-tp" => {
                let a = next(&mut i)?;
                let (addr, n) = a.split_once('+').unwrap_or((a, "0"));
                o.dsp_tracepoints.push((u16::from_str_radix(addr.trim_start_matches("0x"), 16)?, n.parse()?));
            }
            "--disc-in" => o.disc_in = Some(next(&mut i)?.parse()?),
            "--spin-up" => o.spin_up = Some(next(&mut i)?.parse()?),
            "--settle" => o.settle = Some(next(&mut i)?.parse()?),
            "--eject-time" => o.eject_time = Some(next(&mut i)?.parse()?),
            "--drive-times" => o.drive_times = true,
            "--attention-first" => o.attention_first = true,
            "--attention-both" => { o.attention_first = true; o.attention_again = true; }
            "--loading-sense" => {
                let a = next(&mut i)?;
                let n: Vec<u8> = a.split('/').map(|t| u8::from_str_radix(t, 16)).collect::<Result<_, _>>()?;
                if n.len() != 3 {
                    return Err("--loading-sense wants KEY/CODE/QUALIFIER in hex, e.g. 2/04/00".into());
                }
                o.loading_sense = Some((n[0], n[1], n[2]));
            }
            "--cpu-ratio" => o.cpu_ratio = Some(next(&mut i)?.parse()?),
            "--trace-sound" => o.trace_sound = true,
            "--no-disc" => o.no_disc = true,
            "--strict" => o.strict = true,
            "--unmodelled" => o.unmodelled = true,
            "--can-alone" => o.can_alone = true,
            "--can-peers" => o.can_peers = true,
            "--tel-say" => {
                // TEXT@MS: a line from the telephone module.
                let v = next(&mut i)?;
                let (text, at) = v.rsplit_once('@').ok_or("--tel-say wants TEXT@MS")?;
                o.tel_says.push((at.parse()?, text.to_string()));
                o.can_peers = true;
            }
            "--installed-index" => o.installed_index = Some(next(&mut i)?.to_string()),
            "--boot-rom" => o.boot_rom = Some(next(&mut i)?.clone()),
            "--nvram" => o.nvram = Some(next(&mut i)?.clone()),
            "--gdb" => o.gdb = Some(next(&mut i)?.parse()?),
            "--nav-disc" => o.nav_disc = Some(next(&mut i)?.clone()),
            "--gps" => o.gps = Some(rnse::dev::gps::Gps::parse(next(&mut i)?)?),
            "--drive" => o.drive = Some(rnse::machine::Drive::parse(next(&mut i)?)?),
            "--car-type" => o.car_type = Some(next(&mut i)?.parse()?),
            "--sd-card" => o.sd_card.push(next(&mut i)?.clone()),
            "--sd-old" => o.sd_old = true,
            "--sd-undetected" => o.sd_undetected = true,
            "--sd-mmc" => o.sd_mmc = true,
            "--sd-deaf" => o.sd_deaf = next(&mut i)?.parse().map_err(|_| "--sd-deaf: a number")?,
            "--sd-in" => o.sd_in = Some(next(&mut i)?.parse()?),
            "--disc-back" => o.disc_back.push(next(&mut i)?.parse()?),
            "--sd-out" => o.sd_out = Some(next(&mut i)?.parse()?),
            "--serial" => o.serial = Some(next(&mut i)?.to_uppercase()),
            "--audio-cd" => o.audio_cd = Some(next(&mut i)?.to_string()),
            "--wav" => o.wav = Some(next(&mut i)?.to_string()),
            "--screenshot" => o.screenshot = Some(next(&mut i)?.clone()),
            "--flash" => o.flash = Some(next(&mut i)?.clone()),
            "--trace-bios" => o.trace_bios = true,
            "--save-flash" => o.save_flash = Some(next(&mut i)?.clone()),
            "--trace-exc" => o.trace_exc = true,
            "--printf" => o.printf_hook = Some(u32::from_str_radix(next(&mut i)?.trim_start_matches("0x"), 16)?),
            "--no-printf" => o.no_printf = true,
            "--trace-can" => o.trace_can = true,
            "--trace-coral" => o.trace_coral = true,
            "--trace-serial" => o.trace_serial = true,
            "--trace-ge" => o.trace_ge = true,
            "--only-layer" => o.only_layer = Some(next(&mut i)?.parse()?),
            "--no-radio" => o.no_radio = true,
            "--no-panel" => o.no_panel = true,
            "--key" => {
                // KEY@MS[+HOLD_MS]: key name or raw state bit, pressed at MS.
                let v = next(&mut i)?;
                let (bit, when) = v.split_once('@').ok_or("--key wants BIT@MS[+HOLD_MS]")?;
                let (at, hold) = match when.split_once('+') {
                    Some((a, h)) => (a.parse()?, h.parse()?),
                    None => (when.parse::<u64>()?, 200u64),
                };
                let bit: usize = match rnse::dev::panel::key_bit(bit) {
                    Some(b) => b,
                    None => bit.parse().map_err(|_| format!("--key: {} is neither a key name nor a bit number", bit))?,
                };
                o.panel_script.push((at, rnse::machine::PanelAction::Key(bit, true)));
                o.panel_script.push((at + hold, rnse::machine::PanelAction::Key(bit, false)));
            }
            "--knob" => {
                // KNOB:DELTA@MS, knob 0 or 1.
                let v = next(&mut i)?;
                let (what, at) = v.split_once('@').ok_or("--knob wants KNOB:DELTA@MS")?;
                let (knob, delta) = what.split_once(':').ok_or("--knob wants KNOB:DELTA@MS")?;
                o.panel_script.push((at.parse()?, rnse::machine::PanelAction::Knob(knob.parse()?, delta.parse()?)));
            }
            "--peek" => {
                // ADDR[,LEN]: hex dump of memory when stopping.
                let v = next(&mut i)?;
                let (a, n) = v.split_once(',').unwrap_or((v.as_str(), "16"));
                o.peeks.push((u32::from_str_radix(a.trim_start_matches("0x"), 16)?, n.parse()?));
            }
            "--trace-calls" => {
                // FROM:TO in ms: list the subroutines called in that window.
                let v = next(&mut i)?;
                let (a, b) = v.split_once(':').ok_or("--trace-calls wants FROM_MS:TO_MS")?;
                o.call_windows.push((a.parse()?, b.parse()?));
            }
            "--profile" => o.profile = Some(next(&mut i)?.clone()),
            "--radio-keepalive" => o.radio_keepalive = Some(next(&mut i)?.parse()?),
            "--shot" => {
                // MS:FILE, a screenshot on the way.
                let v = next(&mut i)?;
                let (at, file) = v.split_once(':').ok_or("--shot wants MS:FILE")?;
                o.shots.push((at.parse()?, file.to_string()));
            }
            "--surface" => {
                // ADDR,STRIDE,W,H,FILE
                let v: Vec<&str> = next(&mut i)?.split(',').collect();
                if v.len() != 5 {
                    return Err("--surface wants ADDR,STRIDE,W,H,FILE".into());
                }
                o.surfaces.push((u32::from_str_radix(v[0].trim_start_matches("0x"), 16)?, v[1].parse()?, v[2].parse()?, v[3].parse()?, v[4].to_string()));
            }
            "--ignition" => o.ignition = true,
            "--pin" => o.pin = Some(parse_pin(next(&mut i)?)?),
            "--pin-lock" => o.pin_lock = true,
            "--can" => {
                // ID:HEXBYTES[@PERIOD_MS]
                let v = next(&mut i)?;
                let (spec, period) = match v.split_once('@') {
                    Some((a, b)) => (a, b.parse()?),
                    None => (v.as_str(), 100),
                };
                let (id, hex) = spec.split_once(':').ok_or("--can wants ID:HEXBYTES[@MS]")?;
                let bytes: Vec<u8> = (0..hex.len() / 2).map(|k| u8::from_str_radix(&hex[k * 2..k * 2 + 2], 16)).collect::<Result<_, _>>()?;
                o.can.push((rnse::dev::hcan::Frame::new(u16::from_str_radix(id, 16)?, &bytes), period));
            }
            "--tp" => o.tracepoints.push(u32::from_str_radix(next(&mut i)?.trim_start_matches("0x"), 16)?),
            "--break" => o.breaks.push(u32::from_str_radix(next(&mut i)?.trim_start_matches("0x"), 16)?),
            "--args" => {
                let v: Vec<u32> = next(&mut i)?.split(',').map(|s| u32::from_str_radix(s.trim_start_matches("0x"), 16)).collect::<Result<_, _>>()?;
                for (k, x) in v.iter().take(3).enumerate() {
                    o.args[k] = *x;
                }
            }
            other => return Err(format!("unknown option {}", other).into()),
        }
        i += 1;
    }
    Ok(o)
}

fn run(path: &str, rest: &[String], loader: bool) -> Result<(), Box<dyn std::error::Error>> {
    let o = parse_opts(rest)?;
    let image = std::fs::read(path)?;
    let variants = fw::load_variants(&image)?;
    let v = variants.iter().find(|v| v.name == o.variant).ok_or_else(|| format!("no variant {} on this disc", o.variant))?;
    let ldm = v.module("LDM").ok_or("variant has no LDM module")?;
    let model = rnse::board::Model::for_variant(&v.name).ok_or_else(|| format!("variant {} is for hardware this emulator does not know", v.name))?;
    if let Some(bad) = v.modules.iter().find(|m| !model.can_load(m.phys_addr(), m.size as usize)) {
        return Err(format!("module {} of variant {} loads at {:#x}, outside the {:?} memory map", bad.name, v.name, bad.load_addr, model).into());
    }
    let mut m = Machine::for_model(model);
    m.can().alone = o.can_alone;
    if o.can_peers {
        for (from, to) in [(0x6c0, 0x6c1), (0x6c4, 0x6c5)] {
            let mut peer = rnse::dev::tp20::Peer::new(from, to);
            peer.trace = true;
            m.can_peers.push(peer);
        }
        for (at, text) in &o.tel_says {
            // Lines end as a modem ends them.
            m.can_says.push((*at, 1, format!("\r\n{}\r\n", text).into_bytes()));
        }
    }
    if o.wav.is_some() {
        m.speaker = Some(Vec::new());
    }
    if o.strict {
        m.scramble_ram();
        m.cache_model();
        m.watchdog_always = true;
    }
    let enable_logs = |m: &mut Machine| {
        if let Some(n) = o.io_log {
            m.board.log = rnse::iolog::IoLog::new(true, n);
            m.board.coral.log = rnse::iolog::IoLog::new(true, n);
            m.atapi().log = rnse::iolog::IoLog::new(true, n);
            m.can().log = rnse::iolog::IoLog::new(true, n);
            if o.onchip_log {
                m.cpu.io.log = rnse::iolog::IoLog::new(true, n);
            }
            if let Some(navi) = m.cpu.io.navi.as_mut() {
                // On the 193 nearly all hardware is on-chip.
                navi.log = rnse::iolog::IoLog::new(true, n);
            }
        }
    };
    if o.log_after == 0 {
        enable_logs(&mut m);
    }
    for (p, v) in &o.gpio {
        m.board.gpio_in[p & 7] = *v;
    }
    m.cpu.trace_exceptions = o.trace_exc;
    m.cpu.store_watch = o.watch_store;
    m.cpu.breakpoints = o.breaks.clone();
    m.cpu.breakpoints.extend(o.tracepoints.iter().copied());
    if !o.no_printf {
        m.hook_debug_output(v, loader);
    }
    if let Some(a) = o.printf_hook {
        m.hook_printf(a);
    }
    if let Some(ratio) = o.cpu_ratio {
        m.set_cpu_ratio(ratio);
    }
    m.atapi().trace = o.trace_atapi;
    if let Some(ms) = o.settle {
        m.atapi().settle_micros = ms * 1000;
    }
    if let Some(ms) = o.eject_time {
        m.atapi().eject_micros = ms * 1000;
    }
    if let Some(ms) = o.spin_up {
        m.atapi().spin_up_micros = ms * 1000;
    }
    m.atapi().times = o.drive_times || o.strict;
    m.atapi().attention_first = o.attention_first;
    m.atapi().attention_again = o.attention_again;
    if let Some(sense) = o.loading_sense {
        m.atapi().loading_sense = sense;
    }
    m.board.flash_ctl.trace = o.trace_flash;
    if let Some(navi) = m.cpu.io.navi.as_mut() {
        navi.sdhi.trace = o.trace_sd;
        navi.audio.trace = o.trace_sound;
    }
    for dsp in m.board.media.dsps.iter_mut() {
        dsp.trace_io = o.trace_sd;
    }
    m.board.media.trace = o.trace_dsp;
    m.board.nvram_watch = o.nvram_watch;
    for dsp in m.board.media.dsps.iter_mut() {
        dsp.tracepoints = o.dsp_tracepoints.clone();
        dsp.watch = o.dsp_watch;
    }
    m.can().trace = o.trace_can;
    m.board.coral.trace = o.trace_coral;
    m.board.coral.only_layer = o.only_layer;
    m.trace_serial = o.trace_serial;
    if o.profile.is_some() {
        m.profile = Some(std::collections::HashMap::new());
    }
    if let Some(s) = o.radio_keepalive {
        m.radio_keepalive_limit_ms = s * 1000;
    }
    if let Some(navi) = m.cpu.io.navi.as_mut() {
        navi.ge.trace = o.trace_ge;
    }
    m.radio.trace = o.trace_serial;
    m.radio_present = !o.no_radio;
    m.board.media.old_cards = o.sd_old;
    if o.sd_undetected {
        if let Some(navi) = m.cpu.io.navi.as_mut() {
            navi.sdhi.undetected[0] = true;
        }
    }
    m.board.media.deaf_cards = o.sd_deaf;
    m.board.media.mmc_cards = o.sd_mmc;
    if o.sd_card.len() > 2 {
        return Err("too many --sd-card options".into());
    }
    if o.sd_in.is_none() {
        for (slot, path) in o.sd_card.iter().enumerate() {
            // "none" leaves a slot empty, to put a card in the second only.
            if path != "none" {
                m.insert_card(slot, rnse::dev::sdhi::Card::open(path)?);
            }
        }
    }
    m.panel.trace = o.trace_serial;
    m.panel_present = !o.no_panel;
    m.panel_script = o.panel_script.clone();
    if o.disc_in.is_some() {
        // The drive starts empty; the disc goes in later (below).
    } else if let Some(spec) = &o.audio_cd {
        m.atapi().insert_audio(audio_disc(spec)?, false);
    } else if let Some(path) = &o.nav_disc {
        m.atapi().load_disc(rnse::dev::atapi::Disc::open(path)?);
    } else if !o.no_disc {
        m.atapi().load(image.clone());
    }
    m.install_boot_stub(&v.name);
    m.trace_bios = o.trace_bios;
    if loader {
        if o.pin.is_some() || o.pin_lock {
            return Err("--pin and --pin-lock apply to the installed OS, not the update loader".into());
        }
        m.start_loader(ldm, o.args);
        if o.strict {
            // Only here: the 193's OS takes a timer interrupt it has no
            // handler for when started this way, so whatever the boot
            // ROM leaves when it starts the OS, it is not this.
            m.busy_start();
        }
    } else {
        if let Some(path) = &o.flash {
            let img = std::fs::read(path)?;
            let n = img.len().min(m.board.flash.len());
            m.board.flash[..n].copy_from_slice(&img[..n]);
            m.install_boot_stub(&v.name);
        } else {
            let mut index = fw::IndexInfo::from_disc(&image, &v.name).unwrap_or_default();
            if let Some(idx) = &o.installed_index {
                // The unit has the disc's software, but says it is this one.
                index.sofidx = idx.clone();
            }
            m.install(v, &index);
        }
        if let Some(serial) = &o.serial {
            m.set_serial(serial)?;
        }
        if let Some(fix) = &o.gps {
            let (getter, context) = v.module("OSM").and_then(Machine::find_gps_getter).ok_or("--gps: where this software takes its GPS fix from is not known")?;
            m.set_gps(fix.clone(), getter, context);
        }
        m.drive = o.drive.clone();
        if let Some(t) = o.car_type.or(o.drive.as_ref().map(|_| 5)) {
            m.set_car_type(t)?;
        }
        if let Some(path) = &o.nvram {
            // After everything that sets up the battery-backed memory
            // for an empty unit, and before the software looks at it.
            let image = std::fs::read(path)?;
            let n = image.len().min(m.board.nvram.len());
            m.board.nvram[..n].copy_from_slice(&image[..n]);
        }
        if let Some(pin) = o.pin {
            m.set_pin(pin)?;
        }
        if o.pin_lock {
            if !v.module("OSM").is_some_and(|m| Machine::pin_lock_verified(&m.version)) {
                eprintln!("--pin-lock: anti-theft flash layout is unverified for this OS build");
            }
            if o.pin.is_none() && !m.has_pin() {
                m.set_pin(1234)?;
            }
            m.lock_pin()?;
        }
        if let Some(path) = &o.boot_rom {
            let rom = std::fs::read(path)?;
            m.start_from_reset(&rom)?;
        } else {
            m.start_os(v)?;
        }
    }
    if o.ignition {
        m.set_ignition(true);
    }
    for (frame, period) in &o.can {
        m.can_send_cyclic(frame.clone(), *period);
    }
    let mut end = m.cpu.cycles + o.cycles;
    if let Some(port) = o.gdb {
        let listener = std::net::TcpListener::bind(("127.0.0.1", port))?;
        eprintln!("waiting for GDB: target remote :{}", listener.local_addr()?.port());
        // A detached or lost GDB may come back; `kill` ends the run.
        loop {
            let how = rnse::gdb::serve(&mut m, &listener)?;
            eprintln!("--- GDB session over ({:?}) at {} ms", how, m.cpu.cycles / m.cycles_per_ms());
            if how == rnse::gdb::End::Killed {
                break;
            }
            eprintln!("waiting for GDB again (its `kill` ends the run)");
        }
        // What follows is the usual end of a run: screenshot, summary.
        end = m.cpu.cycles;
    }
    let mut stop;
    if o.log_after > 0 {
        let stop = m.run(o.log_after.min(o.cycles));
        if stop == Stop::Budget {
            eprintln!("--- device log starts at cycle {}", m.cpu.cycles);
            enable_logs(&mut m);
        }
    }
    let mut shots = o.shots.clone();
    shots.sort();
    let per_ms = m.cycles_per_ms();
    let mut disc_in = o.disc_in;
    let (mut sd_in, mut sd_out) = (o.sd_in, o.sd_out);
    let mut disc_back = o.disc_back.clone();
    disc_back.sort();
    // Times at which a call-trace window opens (true) or closes.
    let mut windows: Vec<(u64, bool)> = o.call_windows.iter().flat_map(|&(a, b)| [(a, true), (b, false)]).collect();
    windows.sort();
    loop {
        let mut target = shots.first().map_or(end, |(ms, _)| (ms * per_ms).min(end));
        for ms in [disc_in, sd_in, sd_out, disc_back.first().copied()].into_iter().flatten() {
            target = target.min(ms * per_ms);
        }
        if let Some((ms, _)) = windows.first() {
            target = target.min(ms * per_ms);
        }
        stop = m.run(target.saturating_sub(m.cpu.cycles).max(1));
        while windows.first().is_some_and(|(ms, _)| ms * per_ms <= m.cpu.cycles) {
            let (ms, open) = windows.remove(0);
            if open {
                m.cpu.calls = Some(Default::default());
            } else if let Some(calls) = m.cpu.calls.take() {
                let mut list: Vec<_> = calls.into_iter().collect();
                list.sort_by_key(|(_, (_, first, _))| *first);
                eprintln!("--- calls up to {} ms: {} subroutines", ms, list.len());
                for (target, (n, first, caller)) in list {
                    eprintln!("[call] {:08x} x{:<6} first at {} ms from {:08x}", target, n, first / per_ms, caller);
                }
            }
        }
        if sd_in.is_some_and(|ms| ms * per_ms <= m.cpu.cycles) {
            eprintln!("card in at {} ms", sd_in.take().unwrap());
            for (slot, path) in o.sd_card.iter().enumerate() {
                if path != "none" {
                    m.insert_card(slot, rnse::dev::sdhi::Card::open(path)?);
                }
            }
        }
        if disc_back.first().is_some_and(|ms| ms * per_ms <= m.cpu.cycles) {
            let ms = disc_back.remove(0);
            eprintln!("{}", if m.atapi().reinsert() { format!("disc pushed back in at {} ms", ms) } else { format!("no ejected disc to push back in at {} ms", ms) });
        }
        if sd_out.is_some_and(|ms| ms * per_ms <= m.cpu.cycles) {
            eprintln!("card out at {} ms", sd_out.take().unwrap());
            for slot in 0..o.sd_card.len() {
                m.eject_card(slot);
            }
        }
        if disc_in.is_some_and(|ms| ms * per_ms <= m.cpu.cycles) {
            eprintln!("disc in at {} ms", disc_in.take().unwrap());
            if let Some(spec) = &o.audio_cd {
                m.atapi().insert_audio(audio_disc(spec)?, true);
            } else if let Some(path) = &o.nav_disc {
                m.atapi().insert_disc(Some(rnse::dev::atapi::Disc::open(path)?));
            } else {
                m.atapi().insert(Some(image.clone()));
            }
        }
        while shots.first().is_some_and(|(ms, _)| ms * per_ms <= m.cpu.cycles) {
            let (ms, path) = shots.remove(0);
            let (w, h, rgb) = m.render();
            std::fs::write(&path, rnse::png::encode_rgb(w, h, &rgb))?;
            eprintln!("screenshot at {} ms: {}", ms, path);
        }
        if stop == Stop::Budget && m.cpu.cycles < end {
            continue;
        }
        if stop == Stop::Breakpoint && o.tracepoints.contains(&m.cpu.pc) {
            let c = &m.cpu;
            let mut line = format!("[tp] {:08x} at {:.2} ms pr={:08x}", c.pc, c.cycles as f64 / m.cycles_per_ms() as f64, c.pr);
            for i in 0..16 {
                line += &format!(" r{}={:08x}", i, c.r[i]);
            }
            eprintln!("{}", line);
            for i in [4usize, 5, 6] {
                if let Some(t) = m.peek_str(c.r[i], 48) {
                    eprintln!("[tp]    r{} -> {:?}", i, t);
                }
            }
            // First stack argument (the firmware's printf takes its
            // format string there).
            if let Some(t) = m.peek32(c.r[15]).and_then(|p| m.peek_str(p, 96)) {
                eprintln!("[tp]    [sp] -> {:?}", t);
            }
            // Step off the tracepoint and carry on.
            let saved = std::mem::take(&mut m.cpu.breakpoints);
            m.run(1);
            m.cpu.breakpoints = saved;
            if m.cpu.cycles < end {
                continue;
            }
        }
        break;
    }
    eprintln!("\n--- stopped: {:?} after {} cycles", stop, m.cpu.cycles);
    if let Some(f) = &m.cpu.fault {
        eprintln!("fault: {}", f);
    }
    eprint!("{}", m.cpu.dump());
    eprint!("{}", m.describe_display());
    {
        let io = &m.cpu.io;
        eprintln!(
            "intc: ICR={:04x} IPRA={:04x} IPRB={:04x} IPRC={:04x} IPRD={:04x} pending={:08x} irl={} level={}",
            io.intc.icr, io.intc.ipra, io.intc.iprb, io.intc.iprc, io.intc.iprd, io.intc.pending, io.intc.irl, io.intc.level
        );
        for (i, t) in io.tmu.iter().enumerate() {
            eprintln!("tmu{}: running={} TCOR={:08x} TCNT={:08x} TCR={:04x}", i, t.running, t.tcor, t.tcnt, t.tcr);
        }
    }
    let irqs: Vec<String> = m.cpu.irq_counts.iter().enumerate().filter(|(_, &n)| n > 0).map(|(i, n)| format!("{:03x}:{}", i * 0x20, n)).collect();
    eprintln!("interrupts taken (INTEVT:count): {}", irqs.join(" "));
    {
        let (w, ms) = (m.watchdog, m.cycles_per_ms());
        if w.edges == 0 {
            eprintln!("watchdog: never strobed");
        } else {
            eprintln!("watchdog: {} edges on the strobe, longest pause {} ms (ended at {} ms, PC {:08x}), last edge {} ms before the end", w.edges, w.longest / ms, w.longest_end / ms, w.longest_pc, (m.cpu.cycles - w.last) / ms);
        }
    }
    if m.board.nvram_top != 0 {
        eprintln!("battery-backed memory: used up to offset {:#x}", m.board.nvram_top);
    }
    if o.strict {
        // The longest the stock software of either unit leaves the
        // strobe alone is some 220 ms (the 192's OS while it starts).
        let pause = m.watchdog.longest.max(m.cpu.cycles - m.watchdog.last) / m.cycles_per_ms();
        if pause > 250 {
            eprintln!("strict: the watchdog strobe was left alone for {} ms.  The stock software never pauses for more than", pause);
            eprintln!("        about 220 ms; the real watchdog's limit is not known (the emulator assumes 1.5 s).");
        }
        let cache = m.cpu.cache.trouble.clone();
        if cache.stale_fetches != 0 {
            eprintln!("strict: {} instructions were executed from instruction cache lines that no longer matched memory,", cache.stale_fetches);
            eprintln!("        the first at {:08x}: code was written there and the instruction cache not invalidated.", cache.first_stale_pc);
        }
        if cache.dirty_discarded != 0 {
            eprintln!("strict: {} data cache lines were invalidated while they held data not yet written to memory,", cache.dirty_discarded);
            eprintln!("        the first at physical address {:08x}: that data is lost.", cache.first_discarded);
        }
        let (timing, stock) = (m.can().tx_timing, m.can().stock_timing());
        if let Some(t) = timing.filter(|t| *t != stock) {
            eprintln!("strict: CAN frames were sent with the bit timing registers at {:04x}/{:04x}; the stock software", t.0, t.1);
            eprintln!("        has {:04x}/{:04x} (100 kbit/s).  The emulated bus does not care; a real one does.", stock.0, stock.1);
        }
    }
    if o.strict || o.unmodelled {
        let unmodelled = m.unmodelled();
        if unmodelled.is_empty() {
            eprintln!("strict: every device register the software used has a model");
        } else {
            eprintln!("strict: the software used hardware the emulator has no model of ({} addresses).", unmodelled.len());
            eprintln!("        What is written there is stored and read back; real hardware may differ.");
            for (addr, reads, writes, pc) in &unmodelled {
                eprintln!("        {:08x}: {} reads, {} writes, first at pc {:08x}", addr, reads, writes, pc);
            }
        }
    }
    {
        let can = &*m.can();
        let boxes: Vec<String> = can.mailboxes().iter().filter(|(_, id, _)| *id != 0).map(|(n, id, mode)| format!("{}:{:03x}{}", n, id, match mode { 0 => "t", 2 | 3 => "r", 7 => "-", _ => "?" })).collect();
        eprintln!("can: {} frames sent by the unit, {} delivered to it ({} matched no mailbox); mailboxes {}", can.tx_count, can.rx_count, can.rx_dropped, boxes.join(" "));
        if o.trace_can {
            eprint!("{}", can.describe());
        }
        let mut seen = std::collections::BTreeMap::new();
        for f in &can.tx {
            *seen.entry(f.id).or_insert((0u32, f.clone())) = (seen.get(&f.id).map(|x: &(u32, rnse::dev::hcan::Frame)| x.0).unwrap_or(0) + 1, f.clone());
        }
        for (_, (n, f)) in seen {
            eprintln!("  tx x{:<5} last {}", n, f);
        }
    }
    for (i, u) in m.board.uart.iter().enumerate() {
        if u.tx_total > 0 || u.rx_total > 0 {
            let shown: Vec<String> = u.tx.iter().take(48).map(|b| format!("{:02x}", b)).collect();
            eprintln!("serial channel {}: {} bytes sent, {} received; first unsent-to-host bytes: {}{}", i, u.tx_total, u.rx_total, shown.join(" "), if u.tx.len() > 48 { " ..." } else { "" });
        }
    }
    if !m.cpu.io.sci_tx.is_empty() {
        eprintln!("SCI: {} bytes sent", m.cpu.io.sci_tx.len());
    }
    if !m.bios_calls.is_empty() {
        eprintln!("boot ROM services called:");
        for ((n, code), count) in &m.bios_calls {
            eprintln!("  trap {:02x} fn {:04x}: {} calls", n, code, count);
        }
    }
    if o.trace_sd || o.trace_dsp {
        for dsp in m.board.media.dsps.iter().filter(|d| d.cycles != 0) {
            eprintln!("{}: {}{}{}pending {:03x}, {} cycles; {}", dsp.name,
                if dsp.halted { "halted, " } else { "" }, if dsp.waiting { "waiting for the host, " } else { "" },
                if dsp.stopped { "stopped, " } else { "" }, dsp.pending, dsp.cycles, dsp.dump());
            eprintln!("{}: {}", dsp.name, dsp.dump_io());
            if let Some(f) = &dsp.fault {
                eprintln!("{}: {}", dsp.name, f);
            }
        }
    }
    if let (Some(path), Some(sound)) = (&o.wav, m.speaker.take()) {
        std::fs::write(path, rnse::wav::encode(44_100, 2, &sound))?;
        let loud = sound.iter().filter(|s| **s != 0).count();
        eprintln!("sound: {} ({:.1} s, {:.1} s of it not silence)", path, sound.len() as f64 / 88_200.0, loud as f64 / 88_200.0);
        for dsp in m.board.media.dsps.iter().filter(|d| d.frames != 0) {
            eprintln!("  {}: {:.1} s sent to its converter, {:.1} s of it not silence; the amplifier has source {} at volume {}",
                dsp.name, dsp.frames as f64 / dsp.sample_rate() as f64, dsp.loud_frames as f64 / dsp.sample_rate() as f64, m.radio.source, m.radio.volume);
        }
    }
    if let Some(path) = &o.save_flash {
        std::fs::write(path, &m.board.flash)?;
        eprintln!("flash image: {} ({} sectors erased, {} words programmed)", path, m.board.flash_ctl.erased_sectors, m.board.flash_ctl.programmed_words);
    }
    for (addr, stride, w, h, path) in &o.surfaces {
        let rgb = m.board.coral.render_surface(*addr, *stride, *w, *h);
        std::fs::write(path, rnse::png::encode_rgb(*w, *h, &rgb))?;
        eprintln!("surface {:x}: {}", addr, path);
    }
    if let (Some(path), Some(profile)) = (&o.profile, &m.profile) {
        // Address and count, the most frequent first (tools/profile.py
        // adds them up by function).
        let mut v: Vec<(&u32, &u64)> = profile.iter().collect();
        v.sort_by(|a, b| b.1.cmp(a.1).then(a.0.cmp(b.0)));
        let text: String = v.iter().map(|(pc, n)| format!("{:08x} {}\n", pc, n)).collect();
        std::fs::write(path, text)?;
        eprintln!("profile: {} ({} samples)", path, profile.values().sum::<u64>());
    }
    if o.watch_store.is_some() {
        let log = &m.cpu.store_log;
        for (pc, addr, v, n) in &log[log.len().saturating_sub(32)..] {
            eprintln!("store at pc {:08x}: [{:08x}] = {:0w$x}", pc, addr, v, w = 2 * *n as usize);
        }
    }
    for (addr, len) in &o.peeks {
        let bytes: Vec<String> = (0..*len).map(|k| m.peek8(addr + k).map_or("??".into(), |b| format!("{:02x}", b))).collect();
        eprintln!("peek {:08x}: {}", addr, bytes.join(" "));
    }
    if let Some(path) = &o.screenshot {
        let (w, h, rgb) = m.render();
        std::fs::write(path, rnse::png::encode_rgb(w, h, &rgb))?;
        eprintln!("screenshot: {} ({}x{})", path, w, h);
    }
    let h = m.cpu.history();
    eprintln!("last PCs: {}", h[h.len() - 24..].iter().map(|p| format!("{:08x}", p)).collect::<Vec<_>>().join(" "));
    Ok(())
}

fn json_str(s: &str) -> String {
    let mut out = String::from("\"");
    for c in s.chars() {
        match c {
            '"' => out += "\\\"",
            '\\' => out += "\\\\",
            '\n' => out += "\\n",
            c if (c as u32) < 0x20 => out += " ",
            c => out.push(c),
        }
    }
    out + "\""
}

/// Run the machine behind the browser front end.
fn ui(path: &str, rest: &[String]) -> Result<(), Box<dyn std::error::Error>> {
    use rnse::ui::{encode_frame, serve, Shared, UiEvent};
    use std::sync::{Arc, Mutex};
    use std::time::{Duration, Instant};

    let (mut port, mut bind, mut loader, mut ignition, mut disc, mut variant) = (8080u16, "127.0.0.1".to_string(), false, true, true, None::<String>);
    let (mut nav_disc, mut serial) = (None::<String>, None::<String>);
    let mut gps = None::<rnse::dev::gps::Gps>;
    let mut no_gps = false;
    let mut drive = None::<rnse::machine::Drive>;
    let mut car_type = None::<u8>;
    let mut sd_card = None::<String>;
    let mut installed_index = None::<String>;
    let mut pin = None::<u16>;
    let mut pin_lock = false;
    let mut i = 0;
    while i < rest.len() {
        let opt = rest[i].as_str();
        let mut value = || -> Result<String, Box<dyn std::error::Error>> {
            i += 1;
            rest.get(i).cloned().ok_or_else(|| format!("{} needs a value", opt).into())
        };
        match opt {
            "--port" => port = value()?.parse()?,
            "--bind" => bind = value()?,
            "--variant" => variant = Some(value()?.to_uppercase()),
            "--loader" => loader = true,
            "--no-ignition" => ignition = false,
            "--pin" => pin = Some(parse_pin(&value()?)?),
            "--pin-lock" => pin_lock = true,
            "--no-disc" => disc = false,
            "--nav-disc" => nav_disc = Some(value()?),
            "--gps" => gps = Some(rnse::dev::gps::Gps::parse(&value()?)?),
            "--no-gps" => no_gps = true,
            "--drive" => drive = Some(rnse::machine::Drive::parse(&value()?)?),
            "--car-type" => car_type = Some(value()?.parse()?),
            "--sd-card" => sd_card = Some(value()?),
            "--installed-index" => installed_index = Some(value()?),
            "--serial" => serial = Some(value()?.to_uppercase()),
            other => return Err(format!("unknown option {}", other).into()),
        }
        i += 1;
    }
    if loader && (pin.is_some() || pin_lock) {
        return Err("--pin and --pin-lock apply to the installed OS, not --loader".into());
    }

    let image = std::fs::read(path)?;
    let variants = fw::load_variants(&image)?;
    // Without --variant: V220 if the disc has it, else its first one.
    let v = match &variant {
        Some(name) => variants.iter().find(|v| &v.name == name).ok_or_else(|| format!("no variant {} on this disc (it has {})", name, variants.iter().map(|v| v.name.as_str()).collect::<Vec<_>>().join(", ")))?,
        None => variants.iter().find(|v| v.name == "V220").or(variants.first()).ok_or("no firmware on this disc")?,
    };
    let model = rnse::board::Model::for_variant(&v.name).ok_or_else(|| format!("variant {} is for hardware this emulator does not know", v.name))?;
    let what = if loader { format!("{} update loader", v.name) } else { format!("{} software {}", v.name, v.version) };

    // The disc in the drive: the navigation disc if one was given, else
    // the firmware disc itself.
    let drive_disc: rnse::dev::atapi::Disc = match &nav_disc {
        Some(path) => rnse::dev::atapi::Disc::open(path)?,
        None => image.clone().into(),
    };
    let mut provisioned_pin = None::<u16>;
    let build = |ignition: bool, disc: bool, provisioned: &mut Option<u16>| -> Result<Machine, Box<dyn std::error::Error>> {
        let mut m = Machine::for_model(model);
        if let Some(path) = &sd_card {
            m.insert_card(0, rnse::dev::sdhi::Card::open(path)?);
        }
        m.echo_console = false;
        m.install_boot_stub(&v.name);
        if disc {
            m.atapi().load_disc(drive_disc.clone());
        }
        if loader {
            let ldm = v.module("LDM").ok_or("variant has no LDM module")?;
            m.start_loader(ldm, [0; 3]);
            // The 193's loaders log through a printf that discards.
            if model == rnse::board::Model::Rnse193 {
                m.hook_debug_output(v, true);
            }
        } else {
            let mut index = fw::IndexInfo::from_disc(&image, &v.name).unwrap_or_default();
            if let Some(idx) = &installed_index {
                // The unit has the disc's software, but says it is this one.
                index.sofidx = idx.clone();
            }
            m.install(v, &index);
            m.hook_debug_output(v, false);
            if let Some(serial) = &serial {
                m.set_serial(serial)?;
            }
            // Without --gps the unit is in San Francisco, where the
            // software can be given a fix at all (the 193's).
            let found = v.module("OSM").and_then(Machine::find_gps_getter);
            match (&gps, found) {
                (Some(fix), Some((getter, context))) => m.set_gps(fix.clone(), getter, context),
                (Some(_), None) => return Err("--gps: where this software takes its GPS fix from is not known".into()),
                (None, Some((getter, context))) if !no_gps => m.set_gps(rnse::dev::gps::Gps::at(37.7749, -122.4194), getter, context),
                _ => {}
            }
            m.drive = drive.clone();
            if let Some(t) = car_type.or(drive.as_ref().map(|_| 5)) {
                m.set_car_type(t)?;
            }
            *provisioned = None;
            if let Some(code) = pin {
                m.set_pin(code)?;
                *provisioned = Some(code);
            }
            if pin_lock {
                if !v.module("OSM").is_some_and(|m| Machine::pin_lock_verified(&m.version)) {
                    eprintln!("--pin-lock: anti-theft flash layout is unverified for this OS build");
                }
                if pin.is_none() && !m.has_pin() {
                    m.set_pin(1234)?;
                    *provisioned = Some(1234);
                }
                m.lock_pin()?;
            }
            m.start_os(v)?;
            m.set_ignition(ignition);
        }
        Ok(m)
    };

    let mut m = build(ignition, disc, &mut provisioned_pin)?;
    let shared = Arc::new(Mutex::new(Shared::default()));
    let addr = serve(&format!("{}:{}", bind, port), shared.clone())?;
    if pin_lock {
        match provisioned_pin {
            Some(code) => println!("rnse: anti-theft PIN lock active (PIN {:04})", code),
            None => println!("rnse: anti-theft PIN lock active (PIN from flash image)"),
        }
    }
    println!("rnse: {} running; open http://{}/ in a browser (Ctrl-C to quit)", what, addr);
    let mut stopped: Option<String> = None;
    let mut last_rgb: Vec<u8> = Vec::new();
    let mut seq = 0u32;
    let mut log_sent = 0usize;
    let mut note = String::new();
    let mut disc_in = disc;
    let (mut wall, mut cycles_mark, mut speed) = (Instant::now(), 0u64, 0.0f64);
    let start = Instant::now();
    // Emulated time is `emu_base_ms` (machines before the last restart)
    // plus the current machine's clock.  It is held to wall-clock time
    // minus `paused_ms`, the time spent stopped or given up as lag.
    let (mut emu_base_ms, mut paused_ms) = (0u64, 0u64);
    loop {
        // Input from the page.
        let events: Vec<UiEvent> = shared.lock().unwrap().events.drain(..).collect();
        for ev in events {
            match ev {
                UiEvent::Key { name, down } => {
                    let delivered = m.panel_key(&name, down);
                    if down {
                        note = format!("{} pressed{}", name, if delivered { "" } else { " (this button is not wired to the main processor; nothing to emulate yet)" });
                    }
                }
                UiEvent::Knob { name, delta } => {
                    let delivered = m.panel_knob(&name, delta);
                    note = format!("{} knob turned {}{}", name, if delta > 0 { "right" } else { "left" }, if delivered { "" } else { " (unknown knob)" });
                }
                UiEvent::Ignition(on) => {
                    ignition = on;
                    if !loader {
                        m.set_ignition(on);
                    }
                    note = format!("ignition {}", if on { "on" } else { "off" });
                }
                UiEvent::Disc(present) => {
                    disc_in = present;
                    m.atapi().insert_disc(present.then(|| drive_disc.clone()));
                    note = if present { "disc inserted".into() } else { "disc removed".into() };
                }
                UiEvent::Reset => {
                    emu_base_ms += m.cpu.cycles / m.cycles_per_ms();
                    m = build(ignition, disc_in, &mut provisioned_pin)?;
                    stopped = None;
                    log_sent = 0;
                    note = "restarted".into();
                    shared.lock().unwrap().push_log(b"\n--- restart ---\n");
                }
            }
        }

        // One display frame of emulated time.
        let frame_cycles = m.frame_cycles;
        if stopped.is_none() {
            let stop = m.run(frame_cycles);
            if stop != Stop::Budget {
                stopped = Some(match &m.cpu.fault {
                    Some(f) if m.reset_requested => format!("the firmware asked for a restart ({})", f),
                    Some(f) => f.clone(),
                    None => format!("{:?}", stop),
                });
            }
        }

        // Publish.
        let (w, h, rgb) = m.render();
        {
            let mut s = shared.lock().unwrap();
            if rgb != last_rgb || s.frame.is_empty() {
                seq = seq.wrapping_add(1);
                s.frame = encode_frame(w, h, &rgb, seq);
                s.frame_seq = seq;
                last_rgb = rgb;
            }
            if m.console.len() > log_sent {
                s.push_log(&m.console[log_sent..]);
                log_sent = m.console.len();
            }
            s.status = format!(
                "{{\"what\":{},\"seconds\":{:.2},\"speed\":{:.0},\"ignition\":{},\"disc\":{},\"display\":{},\"lamps\":{},\"flash\":{},\"stopped\":{},\"note\":{}}}",
                json_str(&what),
                m.cpu.cycles as f64 / m.cycles_per_ms() as f64 / 1000.0,
                speed,
                ignition,
                disc_in,
                m.display_pos(),
                m.panel.active_lamps(),
                m.panel.lamps_flash,
                stopped.as_deref().map(json_str).unwrap_or_else(|| "null".into()),
                json_str(&note)
            );
        }

        // Keep to real time, and measure how close we get.
        let emulated_ms_total = emu_base_ms + m.cpu.cycles / m.cycles_per_ms();
        let target = Duration::from_millis(emulated_ms_total);
        let elapsed = start.elapsed() - Duration::from_millis(paused_ms);
        if stopped.is_some() {
            std::thread::sleep(Duration::from_millis(30));
            paused_ms += 30;
        } else if target > elapsed {
            std::thread::sleep(target - elapsed);
        } else if elapsed - target > Duration::from_millis(500) {
            // Too slow to keep up: do not try to catch up later.
            paused_ms += (elapsed - target).as_millis() as u64;
        }
        if wall.elapsed() >= Duration::from_secs(1) {
            let ms = (m.cpu.cycles.saturating_sub(cycles_mark)) / m.cycles_per_ms();
            speed = ms as f64 * 100.0 / wall.elapsed().as_millis().max(1) as f64;
            wall = Instant::now();
            cycles_mark = m.cpu.cycles;
        }
    }
}
