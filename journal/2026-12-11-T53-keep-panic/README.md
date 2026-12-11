# T53 vimcord-check keeps what a Discord panic needs to be read

vimcord-check now launches Discord with `RUST_BACKTRACE=1`. When check_alive sees a `panicked` line, it
copies the Discord log and Discord's module bases to two kept files and prints their names. Before
this, the next check wrote over the log. Discord is stripped, so a backtrace without the module bases
is only bare addresses.

## What I did

- `scripts/dev-linux/check-lib.sh`:
  - `check_keep_maps` saves the `discord-phoenix` and `libphoenix` lines of `/proc/<pid>/maps` in
    `CHECK_MAPS`.
  - `check_keep_panic` writes `<stamp>-log.txt` (a copy of `$LOG`) and `<stamp>-maps.txt` to
    `CHECK_PANIC_DIR`, and says both names on stderr. It runs once per check. If the maps were never
    read, the maps file says so.
  - `check_alive` calls `check_keep_panic` when it finds a panic.
  - `CHECK_PANIC_DIR` is `VIMCORD_CHECK_PANICS`, or by default
    `~/.local/state/sunbird/vimcord-check-panics`. It is not under /tmp, so the files survive the next
    check and a reboot.
- `scripts/dev-linux/vimcord-check.sh`:
  - passes `RUST_BACKTRACE="${RUST_BACKTRACE:-1}"` to `vimcord`, the same way it passes `PATH` and
    `SUNBIRD_NO_X11`. `launch` in dev-linux.sh hands the environment on to Discord.
  - calls `check_keep_maps` as soon as Discord's pid is read from its window. The maps are taken then
    because Discord's process may be gone by the time the panic is seen.
  - its help text describes the above.

## Check

I wrote a scratch area, `t53-test.sh`, in the session's scratchpad. It:

- starts a copy of `sleep` named `discord-phoenix` as `DISCORD_PID`;
- writes a log with a `panicked` line;
- sources check-lib.sh, then calls `check_keep_maps`;
- stops the process, then calls `check_alive` twice.

Result:

- `check_alive` returned 1 and named `…/kept/<stamp>-log.txt` and `…/kept/<stamp>-maps.txt`.
- The maps file held the five `discord-phoenix` maps lines.
- The kept log was the same as the log (`cmp`).
- The second call failed again but kept no second pair of files.

I also checked the maps of a live Discord, started by a vimcord-check run for T28.

- What failed: the first version grepped for `discord-phoenix|libphoenix`. That matched 192 lines,
  including Discord's data files: its cache sqlite, its crash folder, and wasm caches. The cache path
  holds the account's id.
- What I changed: `check_keep_maps` now keeps only lines whose path is one of these:
  - the binary (`…/discord-phoenix`);
  - `libphoenix*`;
  - a `.so` in `lib/discord-phoenix/`.
- Result on the live process:
  - 176 lines of `~/.local/opt/discord-phoenix/bin/discord-phoenix`;
  - 4 lines of `libdiscord_media_core.so`;
  - 4 lines of the worktree's `target/dev-fast/libphoenix.so`.
- I ran the scratch area again after the change, and it still passed.

## Spec review

- What it found: the log was copied as soon as the `panicked` line showed. With `RUST_BACKTRACE=1`,
  the backtrace frames are written after that line, so the kept log could miss them.
- The fix: `check_keep_panic` now waits until the log stops growing before copying it. It counts the
  log as done after half a second without change, and waits 5 s at most.
- Check: a scratch run where a background loop added six frame lines 0.3 s apart after the panic. The
  kept log held all six.
- The help text now names the lines the maps file really keeps: the binary's, its libraries' and
  libphoenix's.
- `stamp` was renamed `panic_stamp`, so it cannot overwrite a variable of the same name in the other
  check scripts.

## Not verified

- A real Discord panic: none came up to catch. F48 could not reproduce the ArenaRef panic either.
- That `RUST_BACKTRACE=1` adds frames to Phoenix's panic line in the log: there was no live panic to
  see it on.
