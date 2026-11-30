# Firmware update disc and file formats

Everything here was worked out from one disc (volume label
`FW_0220_0650`, three hardware variants).  The parsers are in
`src/fw.rs`.

## Disc layout

A plain ISO 9660 CD-ROM:

| file | contents |
|------|----------|
| `00.VNS` | Text-ish table naming the files below per variant (`LDR` = loader, `PRG` = program set). |
| `LDM.BIN`, `574/LDM.BIN`, `B48/LDM.BIN` | The update loader for each hardware variant.  The boot ROM loads the matching one into RAM and runs it. |
| `LOADING.KWI` | All software for all variants (see below).  Contains the loaders again. |
| `INDEX.TXT`, `574INDEX.TXT`, `B48INDEX.TXT` | Version summary per variant: `SOFIDX` (the software index shown in the unit's version screen), `NAVVER`, `AUDVER`. |
| `A*.MOT` | Motorola S-record images for a second processor ("AudiRnse", the radio/audio controller).  Not examined yet. |
| `SDS/` | Speech dialogue data (prompts, recogniser data) per language. |

On this disc:

| variant | SOFIDX | NAVVER   | AUDVER   |
|---------|--------|----------|----------|
| V220    | 0650   | V2200815 | A2210141 |
| V574    | 0220   | V5741040 | A5740022 |
| VB48    | 0700   | VB481000 | A5740022 |

## LOADING.KWI

Big-endian.  Offsets in bytes.

    0x00   header (not decoded; 0x11 holds the number of variants)
    0x14   one 0x40 byte summary per variant
             +0x04  name, e.g. "V220"
             +0x38  software version, 4 characters, e.g. "0815"
    then   one 0x100 byte block per variant
             +0x04  name
             +0x44  number of modules (16 bit)
             +0x48  module records, 16 bytes each:
                      name[8]  ("LDM", "OSM", "APM", ...)
                      offset   (32 bit, in units of 2 bytes from the
                                start of this variant's data)
                      size     (32 bit, bytes, a multiple of 0x800)
             +0xf8  first sector of this variant's data (5 bytes)
             +0xfd  number of sectors (3 bytes)

Sectors are 0x800 bytes.

## Modules

| name | tag    | role |
|------|--------|------|
| LDM  | `.LDR` | update loader; runs from RAM |
| OSM  | `.OS ` | RTOS kernel, drivers, most middleware |
| APM  | `.APL` | main application (navigation, user interface) |
| AUM  | `.APL` | second application module (not examined yet) |
| APFM | `.APL` | small application support module |
| FONT | `.FNT` | font renderer and fonts |
| VRM  | `.ETC` | voice recognition |
| DIG  | `.ETC` | (V574/VB48 only) |

Every module starts with the same header:

    0x00  tag, 4 characters, then CR LF
    0x06  version, 8 characters, then CR LF
    0x10  build date "Mmm dd yyyy"
    0x20  build time "hh:mm:ss"
    0x30  "AISIN AW co.LTD"
    0x6d  CR LF 0x1a
    0x70  load address of the header itself (32 bit)
    0x74  image size in bytes including the header
    0x78  checksum: sum of the big-endian 32-bit words from 0x80 to the
          end of the image (last word zero-padded)
    0x80  entry points: init 1, init 2, start, (a fourth, unused so far)

All 23 modules on the disc pass the checksum.

Code is SH-4, big-endian.  Modules other than the loader execute in place
from flash.  Load addresses with the top bits set (0x80xxxxxx) are the
same physical location seen through the CPU's P1 window.

### V220 flash layout

| address    | module |
|------------|--------|
| 0x0000000  | boot ROM (not on the disc), six 8 KiB sectors |
| 0x000c000  | module directory, 256 bytes |
| 0x000c100  | OSM |
| 0x0280000  | APM |
| 0x0ae0000  | AUM |
| 0x0dfb000  | APFM |
| 0x0e00000  | not touched by an update: user data (flash file system) |
| 0x1000000  | VRM |
| 0x1180000  | FONT |

The loader erases 0x00c000-0xdfffff and 0x1000000-0x17fffff before
programming.

### Module directory

Written by the loader after a successful update, read by the OS at
start-up to verify and initialise the other modules:

    0x00  ".OS "  version[8]  address(32)     the OS module itself
    0x10  "00 0815"       project code, space, software version
    0x1c  "0650"          SOFIDX
    0x20  NAVVER[8]  AUDVER[8]
    0x30  ".IDX"
    0x5c  number of further modules (32 bit)
    0x60  tag[4] version[8] address(32)       one record per module,
                                              in the order APM, APFM,
                                              AUM, FONT, VRM

`fw::module_directory` reproduces it; the test in `tests/disc.rs` compares
it with what the emulated loader writes.

## Variants seen

| variant | hardware | market | disc | software index |
|---------|----------|--------|------|----------------|
| V220 | 192 | Europe | FW_0220_0650 | 0650 |
| V222 | 192 | North America | NA_FW_0320_0350 | 0350 |
| V574 | 193 | Europe | FW_0220_0650 | 0220 |
| V575 | 193 | North America | NA_FW_0320_0350 | 0320 |
| VB48 | 193 family | not known | FW_0220_0650 | 0700 |

The North America sets have fewer modules (no `APFM` and `VRM` in V222,
no `VRM` and `DIG` in V575) and V575 is installed by the same loader
build as V574.

## Module directory

After an update the loader writes a directory of the installed modules
right below the OS module.  There are two layouts.  V220's loader uses
the one described in `fw::module_directory`.  Every other loader writes
the compact one of `fw::module_directory_compact`: 256 bytes on the 192
(V222), 512 on the 193.  Its fourth field starts with a two-digit code
that follows the variant ("00" for V220, V574 and VB48, "02" for V222,
"01" for V575) - presumably the market.


## Changing a module

`rnse repack disc.iso dir out.iso` writes a copy of an update disc with
the modules found in `dir` (as `rnse extract` lays them out) in place of
the disc's.  A replacement has to be as long as the module it replaces,
with the same load address and size in its header; its checksum is put
right, and nothing else on the disc is touched.  With the modules as
extracted the copy is the disc, byte for byte.  The loader is not
replaced: the disc has it a second time outside the container, for the
boot ROM.

Tried in the emulator with the North American disc (V575, software
0320): one menu text changed in `APM` (two places, 19 bytes each), the
disc repacked (42 bytes differ from the original: the text and the
checksum), the update run by the disc's own loader, and the unit
started from the flash it left.  The loader accepts the module, writes
it, and the menu shows the new text.

What the loader does with a module it does not like matters more.
With the same change and the old checksum it stops with its "cannot
read, check the disc" message - after it has erased everything:

    FLASH ERASE START ADDR=400000 SIZE=c00000
    FLASH ERASE START ADDR=1c00000 SIZE=1400000
    FLASH WRITE START ADDR=b00000 SIZE=52f0        (APFM)
    MSG_CANNOTREAD, MSG_CHECKDISK

It erases the OS and the applications first and checks each module
only as it comes to write it.  A unit that was given a bad disc is
therefore left without software, and so is one whose update was
interrupted; getting it back is up to the boot ROM, which has to start
a loader from a disc on its own.  That it does so is how every update
must work, but the boot ROM is not on any disc and what exactly it
needs to see has not been observed (see boot-rom.md).  None of this
has been tried on a unit.

## A program behind a module

`rnse staged disc.iso V575 program.bin out.iso` writes a copy of a
193's disc on which the module `APFM` is longer: the stock module as it
is, and behind it a program of one's own that the stock software calls
at the stages of its start (`fw::staged_module`).  It
rests on three things, first seen with the North American disc (V575,
software 0320) in the emulator, and since then on a bench unit (below):

* **`APFM`'s entry points walk lists.**  Each of the three loads the
  address of a list of functions into r14 with its fifth instruction
  and calls them in turn up to a zero (stage 1: one function; stage 2:
  three; stage 3: none).  The new module has three lists of its own
  behind the program, the stock functions and then the program's, and
  the three addresses in the code point at them.  Nothing else of the
  stock code changes.  The boot ROM calls every module's entry points
  ([boot-rom.md](boot-rom.md), "Starting the OS"), so the program runs
  without a change to the OS or the application.
* **There is room in flash.**  `APFM` is 0x52ec bytes at 0xb00000 and
  the next module (`FONT`) begins at 0xe49000; the loader erases
  0x400000-0xffffff and writes nothing else there from this disc.  The
  program lies at the module's size rounded up to 4 KiB (0x80b06000)
  and executes in place.
* **The loader takes a module of another length**, and from another
  place in the container.  The module's record in `LOADING.KWI` has its
  offset and length, and the variant's block its count of sectors;
  `fw::replace_module_any_length` puts the new module behind the last
  variant's data and changes those, leaving every other module where it
  was.  The container no longer fits between its neighbours on the
  disc, so the copy has it at the end of the image, with the directory
  record and the volume's size changed to match (the old one stays,
  named by nothing).  The loader wrote `ADDR=b00000 SIZE=60a0` for a
  program of 0x9c bytes, the software started from that flash called it
  at stages 1 and 2, and its screens were the stock software's,
  pixel for pixel (`tests/disc.rs`,
  `program_behind_apfm_is_installed_and_called`).

The program starts with `"RNST"`, the address it is linked for, the
addresses of its functions for the three stages (zero for none), and a
count of patches with three words each: an address in another module
of the variant, the long word expected there and the one to put
(`fw::staged_patches`).  That is for the addresses of routines in the
stock code's literal pools: a program puts a routine of its own in the
place of one of the stock software's and calls that one itself.  A word
that is not as expected stops the packing, so a program made for one
build is not packed with another.
The stock software's `printf` takes its format and
arguments on the stack, as everything built with its compiler does.

**On a unit** (a bench 193, V575 software 1050 from the disc of index
0230, 2026-11-28; the programs are rnse-sdbridge's `aastock/diag.c`):

* The loader of that disc takes the longer module, the boot ROM starts
  the software from that flash, and the software runs as before: a
  program whose three functions only return ran beside it unnoticed.
  A disc left in the drive at its own index is not taken again.
* **Stage 1 is called, and is too early to claim RAM.**  A claim of
  the boot ROM's pool 0 made there (services 4 and 5, where the pool
  stood as the emulator has it) did not hold: the operating system's
  own pool header was in that RAM afterwards.  What undoes it is not
  known.
* **Stage 2 is where a program claims RAM and describes tasks**, as
  the stock modules do.  The program's function runs behind `APFM`'s
  own; the pool stood at 0x0caf0fe8 then, as in the emulator.  A task
  described there (the OS's service 30) was started with the OS's own.
* **Stage 3 is not called.**  The program counted the calls of its
  function in the third entry's list: none.  What a program would do
  there (the tick handler's slot, for one) it does from its task once
  the software runs: the table of handlers was at 0x8e8d0400 with the
  tick handler 0x804cc3e4 in it, as in the emulator.

The emulator's stand-in for the boot ROM follows the last three
(`Machine::start_os`): a 193's other modules get no third call, and
pool 0 is put back to where it stood before `APFM`'s first entry when
the second entries begin.

Not established: the container's first 0x14 bytes are not decoded
(V5740002 takes the longer file).  It is an installation in flash: see
the rules on flashing in `CLAUDE.md`.
