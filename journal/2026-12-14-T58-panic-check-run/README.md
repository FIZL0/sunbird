# T58: run the panic check on a real panic

Task: T53 made vimcord-check keep the log and Discord's module maps when it
sees a panic, but only tested that with a fake panic line and a stand-in
process. No real Discord panic came up, and F48 could not reproduce the
ArenaRef panic. This run makes a real panic in the real Discord process.

## What I did

1. Made a panic on purpose. No Discord panic can be caused on demand, and
   Discord Phoenix is logged out here. So I added a temporary thread in
   `crates/runtime-desktop/src/lib.rs` (`Platform::started`) that panics
   12 s after start. It was never committed. (A 25 s panic came too late:
   the check had already ended about 20 s after start.)
2. Ran `VIMCORD_CHECK_AREAS=" " scripts/dev-linux.sh vimcord-check` with
   `VIMCORD_CHECK_PANICS` in a scratch folder. Afterwards I removed the scratch
   panic (`lib.rs` is as on main) and deleted the kept files and screenshots.
3. Run with `RUST_BACKTRACE=full`: check_alive printed
   "FAIL: panic after 'start'", with the panic line and the paths of the kept
   `-log.txt` and `-maps.txt`. The log had the whole backtrace.
   - Frame 16 is Discord's own, a bare `<unknown>` at 0x563d2ff11dff, inside
     the kept discord-phoenix line 563d2ff0f000-563d301f1000.
   - I checked the reading rule on a named frame. Frame 10 (the
     `Platform::started` closure) is at 0x7fc7ea1927f7. Minus libphoenix's
     offset-0 line start 0x7fc7e9800000 gives 0x9927f7, and
     `addr2line -f -C -e target/dev-fast/libphoenix.so 0x9927f7` gives that
     same function. Using the file offset of the code line gave a wrong
     function, because the code segment's address is 0x1000 past its file
     offset.
4. Bug found: with the check's default `RUST_BACKTRACE=1`, the backtrace had
   only 3 named frames, no addresses, and "Some details are omitted, run with
   RUST_BACKTRACE=full". Discord's frames were left out, so the kept maps had
   nothing to be read against. T53's design did not work for the case it was
   for.
5. Fixed `scripts/dev-linux/vimcord-check.sh` and `check-lib.sh`:
   - The check launches Discord with `RUST_BACKTRACE=full`, always: after the
     review, a `RUST_BACKTRACE=1` from the shell no longer brings the bug
     back.
   - The check's help says so.
   - The kept maps file starts with two `#` lines on how to read a frame: the
     address minus the start of its file's offset-00000000 line, then
     `addr2line -f -C -e <file> 0x<address>`.
6. Third run, the fixed check with no `RUST_BACKTRACE` set: caught at 'start',
   and the frames have addresses. Discord's frame 16 is at 0x558cfc95fdff, in
   the kept discord-phoenix code line. By the reading rule it is 0xa81bdff,
   the same in-file address as in the first run (the load base differed).
   The discord-phoenix offset-0 line started at 0x563d256f6000 in the first
   run, and 0xa81bdff lies in the binary's code segment (`readelf -lW`: R E
   from 0xa819480), so the rule holds for the binary too.

## Review

- Fixed: a `RUST_BACKTRACE` set in the shell no longer wins over `full`.
- Fixed: the help line is wrapped.
- Checked: the reading rule on discord-phoenix (above), not only libphoenix.
- Kept: changing the default to `full` and the maps file's `#` lines were
  not asked by T58, but without them the kept files cannot be read.

## Result

The panic path works on a real panic in Discord's process. The check fails at
'start' with the panic line, keeps the log (with the whole backtrace) and the
maps, and Discord's frames have addresses that read the same across runs. The
check now runs with the full backtrace by default.

## Not verified

- A real Discord panic from Discord's own code (e.g. the ArenaRef panic)
  caught by check_alive. None can be caused on demand, and Discord Phoenix is
  logged out here, so those areas do not run.
- A panic on Discord's own UI thread. The scratch panic was on a thread of our
  runtime inside Discord's process, so a UI-thread backtrace (mostly Discord
  frames) was not seen.
- Names for Discord's bare frames. Discord is stripped, so only the addresses
  were checked: they fall inside the kept lines and read the same across runs.
- Libc frames (17, 18) are not in the kept maps. The maps keep only the
  binary, libphoenix and Discord's own .so files (T53's choice). Discord's
  frames did not need them.
