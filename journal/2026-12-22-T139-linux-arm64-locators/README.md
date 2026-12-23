# T139: check-discord.sh on linux-aarch64

`sh scripts/check-discord.sh linux-aarch64 target/release/sigscan <cache>` missed 4
locators on the only Linux arm64 pin, 0.1.0.2498: caret paint, page scroll, focus
jump and message media viewer. All four are vimcord's, read only on Linux x86-64
(caret paint already refused anything else, with a "Linux only" miss).

Linux arm64 Phoenix stops at 2498 (AGENTS.md, Discord pins), so porting these to
a build nobody gets updates for is not worth it. Picked the brief's second way,
scoped to these four locators rather than the whole script: a new
`on_linux_x86` in `crates/sigs/src/locate.rs` reports "Linux x86-64 only" on
Linux arm64, the way "GPUI linux loop" and "window frames" already do, and
leaves other platforms on `on_linux`'s "Linux only". The rest of the check
still runs on Linux arm64, so a regression in the locators that do pass there
still fails. The runtime is unchanged: on Linux arm64 these features were not
found before and still are not.

Tried first: `cargo build -p sigs` and `-p phoenix-sigs --bin sigscan`; the
binary is its own package, `-p sigscan`.

Results, with sigscan rebuilt here:

- `check-discord.sh linux-aarch64`: exit 0. The four show `Linux x86-64 only`.
- `check-discord.sh linux-x86_64`: caret paint, focus jump and message media
  viewer still locate on both pins. It exits 1 on page scroll ("virtual list
  page scroll matched 2 times", on 2.0.101652 and 2.0.101321). That path does
  not change here: on x86-64 `on_linux_x86` calls `on_linux` as before. Filed as
  a follow-up bug.
- `cargo clippy -p phoenix-sigs`: no warnings.

**Not verified**: the Nix `locators-linux-aarch64` check in circus. It runs the
same script on the same package, so the result should match the local run.
