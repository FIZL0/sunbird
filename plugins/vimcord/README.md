# Vimcord

Vim keys for Discord, as a Sunbird plugin. Linux desktop only: it needs plain-key
shortcuts (F1) and sending keys (F2), which macOS and Windows refuse.

The plugin ships disabled and unlisted. Enable it in the plugin settings.

## Modes

- **NORMAL** (the start): vimcord holds the keys below, so Discord never sees them,
  and turns them into Discord's own shortcuts. It also holds every other printable key and
  drops it, so nothing typed in NORMAL reaches the message box. Escape is not held, so it
  still closes popups. Enter, Tab, the arrows and Ctrl or Alt chords still pass through.
- **INSERT**: only Escape is held, so you can type. Escape sends Escape to Discord and
  returns to NORMAL.

The plugin does not see where focus is, so press `i` before you type. If Escape cannot be
held, INSERT falls back to NORMAL, so you are never locked out of the keyboard.

Keys follow their place on a US QWERTY keyboard, whatever the layout.

## Status bar

The mode shows in a status bar along the very bottom of the Discord Phoenix window, like
Neovim's lualine. It is a full-width strip, 20 pixels tall. The mode is a colored block at
the left end: `-- NORMAL --` on a blue fill, or `-- INSERT --` on a green fill. A pending
`g` or `Space` shows as separate text right after the block, as in `-- NORMAL --` then `g`.
It is redrawn on every mode or prefix change.

The right end is empty for now. The plugin API gives only the open channel's and server's
ids, not their names, so the channel or server name is not shown. Clicking the bar does
nothing. The bar lies over the window's last 20 pixels and does not push Discord's layout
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

Every other printable key is held and dropped too: letters, digits, the US punctuation keys
(`-`, `=`, `[`, `]`, `;`, `'`, ``` ` ```, `\`, `,`, `.`, `/`), each plain and with Shift, and
Shift+Space. Nothing typed in NORMAL reaches the message box. Escape, Enter, Tab, the arrows
and Ctrl or Alt chords still pass through to Discord.

A key that does not finish a pending `g` or `Space` clears it and does nothing else. `t` and
`T` alone do nothing; Escape in NORMAL is not held. Any other printable key does nothing too.

The message box has focus by default, so NORMAL sends no key that acts on its text. Up there
opens your last message to edit it, and Down, Home and End move the cursor; Ctrl+Home and
Ctrl+End move it too. Page Up and Page Down are Phoenix's own "scroll chat up / down" (its
keyboard shortcuts list names them `SCROLL_UP` and `SCROLL_DOWN`), which scroll the messages a
page wherever focus is. Phoenix has no key for the top or bottom of the messages that leaves
the message box alone, so `gg` and `G` page 10 times; press again to go further.

`u` and `d` page like `k` and `j`, a page each. Phoenix has no half-page scroll, so there is
no smaller step. Pages still glide for about half a second: Phoenix animates the page scroll
unless Discord's Reduced Motion is on, and vimcord does not turn that account setting on. A
switch that makes pages jump is planned (follow-up task F11a). `d` also clashes with the
planned `dd` (delete message) from task F4: F4 has to bind delete to another key, as `d` now
pages down.

### INSERT

| Keys | Sends to Discord | Does |
| --- | --- | --- |
| `Escape` | Escape | returns to NORMAL |

Every other key reaches Discord as typed.

## Build

From `plugins/`: `cargo build --release --locked`. The keymap is a pure function in
`src/keymap.rs`; its tests now run in the repo's test gate (`cargo test --workspace` at the
repo root) through the host-only crate `plugins/vimcord/host-tests`, which includes
`src/keymap.rs` by path, because the `plugins/` workspace builds std for wasm and cannot run
`cargo test` on the host. Run just them with `cargo test -p vimcord-host-tests` from the repo root.
