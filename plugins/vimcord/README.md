# Vimcord

Vim keys for Discord, as a Sunbird plugin. Linux desktop only: it needs plain-key
shortcuts (F1) and sending keys (F2), which macOS and Windows refuse.

The plugin ships disabled and unlisted. Enable it in the plugin settings.

## Modes

- **NORMAL** (the start): vimcord holds the keys below, so Discord never sees them,
  and turns them into Discord's own shortcuts. It also holds every other printable key and
  drops it, so nothing typed in NORMAL reaches the message box. Escape is not held, so it
  still closes popups. Enter, Tab, the arrows and Ctrl or Alt chords still pass through,
  except Ctrl+o and Ctrl+i, which NORMAL holds.
- **INSERT**: only Escape is held, so you can type. After `i`, Escape only returns to
  NORMAL and is not sent to Discord, so the draft, a reply and your place in the messages
  stay. Discord's own Escape marks the channel read and jumps the messages to the newest one.
  After Space Space, `/` or Space `s` `s`, Escape is sent, so it closes the quick switcher or
  search that vimcord opened.

The plugin does not see where focus is, so press `i` before you type. If Escape cannot be
held, INSERT falls back to NORMAL, so you are never locked out of the keyboard.

Keys follow their place on a US QWERTY keyboard, whatever the layout.

## Status bar

The mode shows in a status bar along the very bottom of the Discord Phoenix window, like
Neovim's lualine. It is a full-width strip, 20 pixels tall. The mode is a colored block at
the left end: `-- NORMAL --` on a blue fill, or `-- INSERT --` on a green fill. A pending
`g`, `Space`, `]`, `[`, `Space v` or `Space s` shows as separate text right after the block,
as in `-- NORMAL --` then `g`.
It is redrawn on every mode or prefix change.

The right end shows the open channel and its server as `#channel  server`, or a DM's people
when the chat has no name. It follows a channel opened with the mouse within a second.
Clicking the bar does nothing. The bar lies over the window's last 20 pixels and does not push Discord's layout
up. Sunbird's own dialogs draw over it.

This works on Linux desktop only. On Windows and macOS, and if Sunbird cannot draw it on
this Discord build, vimcord works without it and logs `no status bar`.

## Keymap

### NORMAL

| Keys | Sends to Discord | Does |
| --- | --- | --- |
| `i` | nothing | enters INSERT |
| `j` | Page Down | scrolls the messages down a page |
| `k` | Page Up | scrolls the messages up a page |
| `u` | Page Up | scrolls the messages up a page |
| `d` | Page Down | scrolls the messages down a page |
| `J` (Shift+j) | Alt+Down | next channel |
| `K` (Shift+k) | Alt+Up | previous channel |
| `g` `g` | Page Up, 10 times | scrolls 10 pages up, toward the oldest messages |
| `G` (Shift+g) | Page Down, 10 times | scrolls 10 pages down, toward the newest message |
| `g` `t` | Ctrl+Alt+Down | next server |
| `g` `T` (`g` then Shift+t) | Ctrl+Alt+Up | previous server |
| `Space` `Space` | Ctrl+K | opens the quick switcher and enters INSERT |
| `]` `u` | Alt+Shift+Down | next unread channel |
| `[` `u` | Alt+Shift+Up | previous unread channel |
| `]` `m` | Ctrl+Alt+Shift+Down | next unread channel with a mention |
| `[` `m` | Ctrl+Alt+Shift+Up | previous unread channel with a mention |
| `Ctrl+o` | Alt+Left | back (page history) |
| `Ctrl+i` | Alt+Right | forward |
| `/` | Ctrl+F | search this channel, and enters INSERT |
| `Space` `s` `s` | Ctrl+F | same as `/` |
| `Space` `i` | Ctrl+I | opens the inbox |
| `Space` `p` | Ctrl+P | opens the pins |
| `Space` `a` | Ctrl+Shift+U | attach a file (opens the file picker) |
| `Space` `r` | Shift+Escape | marks the server read |
| `Space` `v` `m` | Ctrl+Shift+M | mute |
| `Space` `v` `d` | Ctrl+Shift+D | deafen |
| `Space` `,` | Ctrl+, | Discord's user settings |
| `Space` then `` ` `` | Ctrl+Alt+Right | switches between the last server and your DMs (Phoenix's TOGGLE_PREVIOUS_GUILD) |
| `?` (Shift+/) | nothing | opens a page listing every binding; Escape or its Close button closes it |

The new keys are Phoenix's own defaults, read from its keyboard shortcuts list in the Linux
build of 2026-11-23 (UNREAD_NEXT/PREV, MENTION_CHANNEL_NEXT/PREV, NAVIGATE_BACK/FORWARD,
FOCUS_SEARCH, TOGGLE_INBOX, TOGGLE_CHANNEL_PINS, UPLOAD_FILE, MARK_SERVER_READ, TOGGLE_MUTE,
TOGGLE_DEAFEN, USER_SETTINGS, TOGGLE_PREVIOUS_GUILD). Ctrl+o and Ctrl+i are held with Ctrl in
NORMAL, so Discord's own Ctrl+I (inbox) is reached through `Space` `i` there. A pending `]`,
`[`, `Space` `v` or `Space` `s` shows in the status bar like `g`; any key that does not finish
it clears it. The mute and deafen keys are untested (vimcord-check never sends them, as they
change the account's voice state). Phoenix's list also has Ctrl+Shift+D near a bug-report
entry, so if `Space` `v` `d` opens something else, report it.

Every other printable key is held and dropped too: letters, digits, the US punctuation keys
(`-`, `=`, `[`, `]`, `;`, `'`, ``` ` ```, `\`, `,`, `.`, `/`), each plain and with Shift, and
Shift+Space. Nothing typed in NORMAL reaches the message box. Escape, Enter, Tab, the arrows
and Ctrl or Alt chords still pass through to Discord, except Ctrl+o and Ctrl+i, which are held.

A key that does not finish a pending `g` or `Space` clears it and does nothing else. `t` and
`T` alone do nothing; Escape in NORMAL is not held. Any other printable key does nothing too.

The message box has focus by default, so NORMAL sends no key that acts on its text. Up there
opens your last message to edit it, and Down, Home and End move the cursor; Ctrl+Home and
Ctrl+End move it too. Page Up and Page Down are Phoenix's own "scroll chat up / down" (its
keyboard shortcuts list names them `SCROLL_UP` and `SCROLL_DOWN`), which scroll the messages a
page wherever focus is. Phoenix has no key for the top or bottom of the messages that leaves
the message box alone, so `gg` and `G` page 10 times; press again to go further.

`u` and `d` page like `k` and `j`, a page each. Phoenix has no half-page scroll, so there is
no smaller step. Pages jump: vimcord holds Sunbird's `no-page-glide` tweak, so `j`, `k`, `u`,
`d`, `gg` and `G` move the messages at once, as with Discord's Reduced Motion, without turning
that account setting on. The tweak is Linux only; where the host refuses it, vimcord logs
"pages glide on this build" and pages glide for about half a second. `d` also clashes with the
planned `dd` (delete message) from task F4: F4 has to bind delete to another key, as `d` now
pages down.

### INSERT

| Keys | Sends to Discord | Does |
| --- | --- | --- |
| `Escape` | Escape only after Space Space, `/` or Space `s` `s`; nothing after `i` | returns to NORMAL |

A second Escape, in NORMAL, is not held, so it reaches Discord as before.

Every other key reaches Discord as typed.

### Not yet

- `Space` `v` `x` (disconnect from voice): Phoenix's "Disconnect From Voice Channel" keybind
  has no default key, so vimcord cannot send one. The key is held and does nothing.

## Install for everyday use

The site's Sunbird launcher downloads the upstream loader, which refuses vimcord ("needs a
newer Sunbird"). To use vimcord day to day, install this fork's loader beside it:

    scripts/dev-linux.sh vimcord-install

It builds the release loader and vimcord from this checkout, copies the loader and a launcher
into `~/.local/share/sunbird-vimcord/` (a folder of its own, which the site launcher's
auto-update never writes over), copies `vimcord.wasm` into Sunbird's plugins folder, and adds
a "Sunbird (vimcord)" entry to the app menu. It honours `XDG_DATA_HOME`, and the command itself
does not start or close Discord. Open "Sunbird (vimcord)" from the menu; like the site's entry,
it restarts a Discord that is running without its loader. The first time, turn vimcord on in
User Settings -> Sunbird. Run the command again after pulling to update. The plugins folder is
shared, so the site's Sunbird still finds `vimcord.wasm` and only notes in its log that it
refuses it. `scripts/dev-linux.sh vimcord-uninstall` removes the folder, the menu entry and
`vimcord.wasm` (also the copy `scripts/dev-linux.sh vimcord` installed), and leaves the site's
Sunbird launcher as it is.

## Build

From `plugins/`: `cargo build --release --locked`. The keymap is a pure function in
`src/keymap.rs`; its tests now run in the repo's test gate (`cargo test --workspace` at the
repo root) through the host-only crate `plugins/vimcord/host-tests`, which includes
`src/keymap.rs` by path, because the `plugins/` workspace builds std for wasm and cannot run
`cargo test` on the host. Run just them with `cargo test -p vimcord-host-tests` from the repo root.
