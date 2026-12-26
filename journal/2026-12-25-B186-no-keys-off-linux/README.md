# B186: vimcord holds no keys where the host refuses them

Fixed on 2026-12-25 in the branch task/B186's code (`git diff main...HEAD`). On Windows and macOS vimcord held Ctrl+K and 10 other Ctrl keys it could not send on, so Discord's quick switcher did not open. Now it tries one plain key at start and, where the host refuses it, holds no keys at all. Found by T145 in the Windows VM.

## Before (the check failing on main)

New test `holds_keys_only_where_it_can_send_them_on` in crates/plugin-harness/tests/plugins/vimcord.rs, run against vimcord.wasm built from main's plugin code:

- FAILED as windows and as macos: `held where no key can be sent on: ["ctrl+O", "ctrl+I", "ctrl+E", "ctrl+Y", "ctrl+D", "ctrl+U", "ctrl+F", "ctrl+B", "ctrl+K", "ctrl+H", "ctrl+L"]`
- passed as linux.

Those 11 keys match the T145 finding (99 keys refused at start). plugin-harness trace, two starts: windows 22 holds taken, 198 refused.

## The fix

- plugins/vimcord/src/press.rs: `host_has_keys` tries plain `j` and lets it go at once. Where the host refuses it, lib.rs init applies only the look and stops: no keys, mode, message cursor or status bar, and one log line, `vimcord's keys are off: it needs Linux desktop (invalid)`.
- plugins/vimcord/src/look_shown.rs: no log line for pane frames where the answer is not-on-this-platform, so there is one line in all.
- send-key is not tried separately: it would press a key in Discord, and the hosts that refuse it are the same ones that refuse plain keys.
- The colors stay, since T145 saw them work on Windows.

## The harness

The plugin-harness recorder now answers `add_key` and `send_key` as each client does: Linux takes any key; macOS and Windows take only Ctrl and Alt keys and refuse send-key; phones refuse both. `App::shortcuts` and `App::logged` read back the holds and log lines. This needed the workspace `log` crate as a dependency of plugin-harness.

## After

- The same test passes as linux, windows and macos.
- Trace, two starts: windows and macos 0 taken, 2 refused (the one try per start).
- Linux: 222 taken against 220 before. The only difference is the one `j` try per start; the mode's 110 holds are the same, in the same order.

## How to run it

scripts/test-plugins.nu needs nu, which is not on this machine, so its steps were run by hand:

1. `cargo build --release -p stand-in -p sigscan -p plugin-pack`
2. `sigscan <discord-phoenix> events` to target/plugin-tests/events/linux.events
3. `plugin-pack --dev plugins/vimcord --out target/plugin-tests/plugins`
4. `cargo test -p plugin-harness --test plugins -- vimcord` with SUNBIRD_STAND_IN, SUNBIRD_EVENTS and SUNBIRD_PLUGINS set.

No Windows or macOS Discord binary was here, so the Linux build's event list was copied as windows.events and macos.events. vimcord's keys do not depend on it. This test is not part of the gate: `cargo test --workspace` skips the plugins test target.

## Tried and failed

- log::set_boxed_logger is not available with the log features used here. A static logger is.

## Not verified

- On a real Windows or macOS Discord, that Ctrl+K opens the quick switcher with vimcord on. The Windows VM was not started for this task; the harness plays the host's answers, taken from the runtime's code and T145.
