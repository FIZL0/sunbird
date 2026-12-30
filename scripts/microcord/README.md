# Live plugin tests with Microcord

Run Linux Phoenix against [Microcord](https://github.com/microcord/server) on Linux or
WSL2. The same server handles REST, CDN requests and the compressed WebSocket gateway.
The fixture creates three users and seeds one guild with a reserved test ID in a fresh
PostgreSQL database. It uses the API for channels, invites, messages, blocks and settings.
Each API action can trigger normal gateway events, and the live tests wait for the
client to handle them. Microcord is the only live backend. Offline scenarios use in-memory fixtures.

## Run

Use a regular user with sudo for namespace setup. The guest needs Bash, util-linux,
iproute2, procps, PostgreSQL server and client (`pg_config` on PATH), Python 3 with
SQLite, curl, OpenSSL, socat, Xvfb, D-Bus, busctl, gnome-keyring and secret-tool.
Install the usual Linux Phoenix libraries and the Rust and Binaryen tools for Sunbird.
Keep the checkouts, client and binaries outside `/tmp` since the guest mounts its own.

From the Sunbird root, set `PHOENIX` to the installed Linux `discord-phoenix` executable.
The commands below use the Microcord revision tested with Phoenix 2.0.101321.

```bash
git clone https://github.com/microcord/server ../microcord-server
git -C ../microcord-server checkout 54b3e04911da5e87f202f033e71b0af2daaca2a7
export CARGO_TARGET_DIR="$PWD/target"
cargo build --locked --manifest-path ../microcord-server/Cargo.toml --bin dcb
cargo build --locked --profile dev-fast -p phoenix-loader -p plugin-harness -p plugin-pack
bin="$CARGO_TARGET_DIR/dev-fast"
manifests=(plugins/*/Cargo.toml)
"$bin/plugin-pack" "${manifests[@]%/Cargo.toml}" --out "$bin/microcord-plugins"
bash scripts/microcord/run.sh "$CARGO_TARGET_DIR/debug/dcb" "$bin/plugin-harness" \
  "$bin/libphoenix.so" "$PHOENIX" "$bin/microcord-plugins"
```

Set `SUNBIRD_LIVE_SEED` to replay a different sequence. The standard suite needs
canary, game-activity-toggle, clear-urls, block-keywords and no-blocked-messages.
The runner starts a private network with only loopback, a temporary hosts file,
a local TLS certificate, a private session bus, a fresh keyring and a fresh client
profile. These disappear when the command exits. No system trust changes are needed.
Where the host has systemd-resolved, run.sh hides its socket (`/run/systemd/resolve`) inside
the guest, because nsswitch's `resolve` module would otherwise answer discord.com's real
address and Phoenix could not sign in to Microcord.
Use only trusted local plugins. The guest still has the user's filesystem permissions.
Voice, external services and native Windows or macOS behavior are outside this suite.
vimcord's `mc_voice` check below does join a voice channel, on Microcord's own voice server.

## Interactive testing

Append `--console` to the Linux command above. The console starts after Phoenix
signs in and opens the test channel. The initial aliases are `me`, `friend` and
`stranger`. Type `help` for commands and `quit` to discard the session.

```text
user alice
say alice Hello from the test server
edit alice Edited text
typing alice
delete alice
```

`user` registers a disposable account and joins it to the guild. These commands
use REST, so the database and gateway stay in sync. Edits and deletes target
the last message sent by that user from the console.

To test a transient dispatch, use `event NAME JSON`. For example, type
`event TYPING_START {"guild_id":"$guild","channel_id":"$channel","user_id":"$alice","timestamp":1797800000}`.
Quoted placeholders expand to test IDs. The console checks for a new event
of that name in Phoenix. This uses Microcord's PostgreSQL bus for the current
test account only. It does not persist the change or create a REST resource.
The notification limit is 7,800 bytes including the envelope.

## Custom scenarios

Append a command to the same invocation to run it in place of the suite. Phoenix
signs in and receives a link to the test channel before the command starts. Wait for
the UI or expected cache row before asserting a result. The working directory is the
temporary home. Use absolute paths for scripts and for outputs you want to keep.

Append `python3 /absolute/path/scenario.py` to run a script like this one. The
helper sends requests directly to Microcord on loopback. The three accounts
use `me`, `friend` and `stranger`. Keep the temporary credentials private.

```python
import json
from pathlib import Path
from fixture import request

test = json.loads(Path("data/microcord.json").read_text())
messages = f"/channels/{test['channel']}/messages"
sent = request("POST", messages, test["me"], {"content": "My own message"})
path = f"{messages}/{sent['id']}"
request("PATCH", path, test["me"], {"content": "Edited by the fixture"})
request("DELETE", path, test["me"])
request("POST", messages, test["friend"], {"content": "Hello from another member"})
```

## vimcord's checks

`scripts/dev-linux/check-microcord.sh [area ...]` runs the vimcord checks that change an
account (react, send) against Microcord's disposable accounts, never the person's own.
It needs no sudo. It uses an unprivileged user namespace
(`unshare --user --map-root-user --net --mount --pid`) with only loopback, a private
`/tmp` and a private hosts file. Then it maps back to the person's uid for the guest,
since PostgreSQL refuses to run as root. Inside, the host's systemd-resolved socket
(`/run/systemd/resolve`) is hidden, because nsswitch's `resolve` module would answer
discord.com's real address and skip the hosts file.

The guest starts with `env -i`, and HOME and every XDG folder sit under `/tmp`.
`fixture.py`'s keyring step (`private_session()`) refuses to start unless the network is
loopback only, `/tmp/hosts` exists, and HOME, XDG_RUNTIME_DIR, XDG_DATA_HOME and the
session bus are all under `/tmp`. An inherited XDG_DATA_HOME once let the keyring write
into the person's own keyrings (T143).

The guest runs `scripts/dev-linux.sh vimcord-check` with its own headless sway and wtype,
using the areas in `scripts/microcord/vimcord-steps.sh` (passed as `VIMCORD_CHECK_STEPS`).
The honeypot guard runs there as it does elsewhere, and the start area (mc_start) fails if it cannot read the fixture's #general.

The areas:

- `mc_react`: + on a message, then Return, adds the reaction. + then a mouse click on an
  emoji closes the picker and reacts (F38a1b), and vimcord goes back to NORMAL (B184; the
  area fails when it stays in INSERT). Then, with a list holding Discord's focus before +,
  a click on a category in the picker leaves INSERT, and a click outside it comes back to NORMAL.
- `mc_first_gg`: with `2`, `j`, `j`, `G`, then `g` `g` in a DM list with 40 extra group DMs,
  `g` `g` goes by the wheel and rings Friends, with the first row's key unknown, known and
  stale after `j` onto Nitro (B185).
- `mc_dm_send`: in a DM, `i`, a word, Escape, Return sends the draft with no toast, and so
  does the numpad's Enter (B125).
- `mc_look`: vimcord-check's look area in a DM named with " | ", then the members pane step
  in a group DM named with " | " (B157).
- `mc_click_open`: a click on a server icon outside any folder, then at once `G k k k`,
  keeps the cursor's bar on screen, 4 times, for both servers in turn (B182).
  With `MICROCORD_LAG_MS=50` (needs `tc`) only Discord's own traffic to Microcord (port 443)
  is delayed, so a channel opened for the first time draws late. B183's failure comes more often then.
  It waits up to 10 s for the server's name in the window title, then up to 10 s for the cursor's
  bar, says how long after the click each came, and needs the bar still there 1.5 s after it was
  first seen. With no bar it prints what vimcord logged since the click. Beside a loaded machine it
  can still fail with no bar, when none of the keys had an effect (B607, not traced).
- `mc_hold`: a 2 s held `k` in #long, a channel of 150 messages, on the disposable account.
  It keeps up with the key repeats until the oldest message Discord has loaded (B111). It is not
  in the default run, as it measures time. It fails when messages are skipped: Microcord says how
  far up the cursor ended, and the check compares that with the moves. If the held `k` moved at
  least 60 messages and did not stop at the oldest message loaded, the check also holds `j` back
  down and judges it the same way. For a loaded machine:
  `MICROCORD_HOLD_LOOPS=6 taskset -c 0,1 scripts/dev-linux/check-microcord.sh mc_hold`.
- `mc_tall`: a held `k`, then 14 single presses of `k`, in #tall, a channel of 30 messages where
  one has 45 lines and one has 80, so both are taller than the screen. It fails when the held `k`
  does not reach the oldest message, when the presses move less than 12 messages up, or when a
  message is skipped. It is not in the default run. Run it as
  `MICROCORD_LAG_MS=150 scripts/dev-linux/check-microcord.sh mc_tall`.
- `mc_wheel` (scripts/microcord/wheel.sh): in #long, `G k k`, a mouse wheel up of 1, 3, 8, 2 and 5
  notches (11 tries) with the pointer left in place, then `k`: at least 18 px of the message
  cursor's bar must show above the message box each time (B194). Before it, `mc_wheel_screen_keys`
  (B196): `L` as the first key in #long after a wheel up of 3; `L` after `G k k` and wheels up of
  3, 5, 8, 3, 5 and 2; then 6 presses each of `u` and of `Ctrl-u` after `G k k`, and `u u u` at once,
  3 times. Then (B198), in #tall: `Ctrl-y` as the first key after a wheel up of 3, and `L` after `G`
  and wheels up of 5, 8 and 12. Then (B197), in #long after `G k k` and 4 `Ctrl-u`: 3 presses each
  of `d`, `Ctrl-d`, `Ctrl-f`, `d` and `Ctrl-d`; then in #tall at the channel's top, `gg`,
  `Ctrl-u`, `Ctrl-e`, and `j` must be on the second oldest message, 3 times. With
  `MICROCORD_HOLD_LOOPS=N`, that step pins Discord's main thread to one processor with N busy loops
  (B365), so it draws late. Then (B201), in
  #long, for `j` and then `k`, 6 tries each: `G`, 4 `Ctrl-u`, `H`, a mouse wheel down of 3, 5, 8,
  3, 5 and 8 notches, then the key; the message cursor must not land on a first row cut off at the
  top. Each look needs at least 18 px of the cursor's bar to show, and a look with less is measured
  again 3 s later before it counts as a miss. A try during which Discord stalled (a main thread
  stall of 2 s or more, as Discord logs it) is made again, 3 at most, for every look, but not for
  the `gg` step at #tall's top with `MICROCORD_HOLD_LOOPS`, which slows Discord on purpose. Each
  repeat starts from its own place (its `G k k`, or opening the channel); `u`, `Ctrl-u`, `d`,
  `Ctrl-d` and `Ctrl-f` repeat as a whole series. Only the last try counts. Slow drawing with no
  such stall is not repeated either, and a single `j` or `k` after a wheel can still fail there
  (B567); the other looks no longer do since B505. At the
  channel's end `L` still takes the newest message, and a `k` from there is 1 up. When the link
  command that opens a channel dies (a second Discord killed by real-time signal 30 on a starved
  machine, T167), the check opens the link again, 5 times at most. It is not in the default run.
- `mc_ends` (scripts/microcord/wheel.sh, B200): 10 times, #tall is opened where a wheel up of 12
  left it (after a look at #long), then `gg` and `j`: the `j` must be on the second oldest
  message; then 10 times the same with `G` and `k`, which must be on the second newest. The bug
  mostly shows on the first `gg` after Discord starts, on a busy machine. `MICROCORD_HOLD_LOOPS=N`
  starts N busy loops on one processor and keeps Discord's main thread there, so it draws late for
  each `gg` and `G` (B365). Then 4 s pass after `gg` or `G` before the `j` or `k`, else 2 s. For the slow drawing
  case, run `MICROCORD_HOLD_LOOPS=30 scripts/dev-linux/check-microcord.sh mc_ends`. It is not in
  the default run.
- `mc_new_keyboard` (scripts/microcord/keyboards.sh, B202): 1000 presses of j and k in the DM list,
  each from a keyboard of its own, while four virtual pointers come and go, so Discord keeps
  replacing its wl_keyboard. It fails when Discord crashes. Not in the default run. Run it as
  `GLIBC_TUNABLES=glibc.malloc.perturb=165 scripts/dev-linux/check-microcord.sh mc_new_keyboard`:
  freed memory is then overwritten, so any use of it fails.
- `mc_touchpad` (scripts/microcord/touchpad.sh, T164): in #long, `G k k`, then two fingers scroll
  up on a kernel touchpad (uinput) that the check's sway reads with libinput, in 5 kinds of swipe
  (slow, usual, fast, three and four in a row), and `k` 3 s and 1 s after. The message `k` lands
  on must be more than one above the message the cursor was on, with at least 18 px of the message cursor's bar showing. It is not in the
  default run. Naming it turns on `VIMCORD_CHECK_KEYBOARD=kernel` and `VIMCORD_CHECK_TOUCHPAD=1` by
  itself, so the keys come from the kernel keyboard.
- `mc_touchpad_g` (scripts/microcord/touchpad.sh, B398): in #long, 5 times, four fast two-finger
  swipes up (about 145 messages, after which Discord drops the newest), then `G`, 5 s, `k`. The `k`
  must be 1 up. It is not in the default run. It turns on the same variables as `mc_touchpad`, and
  it can run with `MICROCORD_LAG_MS=200`.
- `mc_voice`: 2, then G or Ctrl-d, then Return joins a voice channel of Microcord's own voice
  server (T159), and the check tools see Discord record sound there, joined muted too. The guest's
  microphone and speakers are silent, so the person's are never used. It adds 12 voice channels
  below the text channels. It is not in the default run. Run it as
  `scripts/dev-linux/check-microcord.sh mc_voice`.

Each area prints `RESULT <area>: PASS|FAIL (...)`, repeated at the end. The run fails when
any area fails.

`VIMCORD_CHECK_KEYBOARD=kernel scripts/dev-linux/check-microcord.sh mc_first_gg` types with a
kernel keyboard (uinput) instead of wtype, for checks that ask for a physical keyboard. The
check's sway grabs it, so no key reaches the desktop, and refuses every other input device.
The keyboard types only while grabbed. The run prints what sway opened and stops if it is
anything else. Keys are down 70 ms, so bursts are slower than wtype's. It needs cc, write
access to `/dev/uinput` and read access to `/dev/input` (often the input group).
`scripts/dev-linux/kernel-keyboard-test.py` tests the keyboard without sway or Discord. The
touchpad that `mc_touchpad` adds (`scripts/dev-linux/kernel-touchpad.py`) is grabbed by sway too,
so no finger goes down unless grabbed and the desktop never scrolls; `kernel-touchpad-test.py`
tests it without sway or Discord.

`scripts/microcord/vimcord.py seed` adds the friend's display name "Sunny | away", a second
server "Open Server" in the harness ID range (no server folders exist, so both sit outside
any), 40 messages in each server's channel, a DM with the friend, and a group DM named
"Sunny | Visitor". A fresh account's quick switcher has no recent channel, so the steps
replace vimcord-check's first open (Ctrl+K Return) with #general's discord:// link, and
each area opens its place by its link too. When a signal kills the link command (a second
Discord; exit 192, real-time signal 30, on a starved machine: T167, B528) before the window
title changes, the check says so and opens the link again, 5 times at most.

It needs Discord Phoenix (`DISCORD_APP` or `~/.local/opt/discord-phoenix`), the cargo
toolchain, sway, swaymsg, wtype, grim, jq, socat, openssl, curl, python3, dbus-daemon,
gnome-keyring-daemon, secret-tool, busctl, unshare and ip, plus PostgreSQL's `initdb` and
`postgres` on PATH, in `SUNBIRD_PG_BIN`, or under `~/.cache/sunbird/postgresql/usr/bin`.
`mc_voice` also needs pipewire, wireplumber, pipewire-pulse and pactl.
On Arch-based systems without the postgresql package, download
`postgresql-<version>-x86_64.pkg.tar.zst` and its `.sig`, check it with
`pacman-key --verify <file>.sig`, then run `tar -C ~/.cache/sunbird/postgresql -xf <file> usr`.

Microcord's dcb comes from `MICROCORD_DCB`, or the script clones microcord/server at
flake.lock's revision into `~/.cache/sunbird/microcord-server` and builds it the first
time. Screenshots and Discord's log go to `MICROCORD_CHECK_OUT` (default a new
`~/.cache/sunbird/microcord-check.*` folder) and show only disposable accounts. A full run
takes about 8 minutes.

The Linux, Windows and macOS live checks share the Microcord revision pinned in
`flake.lock`. Linux runs it inside the VM. The Windows and macOS guests reach
the builder's server through QEMU and SSH respectively. The profile files are
temporary test inputs and must stay out of build outputs and logs.
