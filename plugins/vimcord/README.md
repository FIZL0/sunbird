# Vimcord

Vim keys for Discord, as a Sunbird plugin. Linux desktop only: it needs plain-key
shortcuts (F1) and sending keys (F2), which macOS and Windows refuse.

The plugin ships disabled and unlisted. Enable it in the plugin settings.

## Modes

- **NORMAL** (the start): vimcord holds the keys below, so Discord never sees them,
  and turns them into Discord's own shortcuts. Escape is not held, so it still closes popups.
- **INSERT**: only Escape is held, so you can type. Escape sends Escape to Discord and
  returns to NORMAL.

The plugin does not see where focus is, so press `i` before you type. If Escape cannot be
held, INSERT falls back to NORMAL, so you are never locked out of the keyboard.

Keys follow their place on a US QWERTY keyboard, whatever the layout.

## Keymap

### NORMAL

| Keys | Sends to Discord | Does |
| --- | --- | --- |
| `i` | nothing | enters INSERT |
| `j` | Down | moves down |
| `k` | Up | moves up |
| `J` (Shift+j) | Alt+Down | next channel |
| `K` (Shift+k) | Alt+Up | previous channel |
| `g` `g` | Home | goes to the top |
| `G` (Shift+g) | End | goes to the bottom |
| `g` `t` | Ctrl+Alt+Down | next server |
| `g` `T` (`g` then Shift+t) | Ctrl+Alt+Up | previous server |
| `Space` `Space` | Ctrl+K | opens the quick switcher and enters INSERT |

A key that does not finish a pending `g` or `Space` clears it and does nothing else. `t` and
`T` alone do nothing; Escape in NORMAL is not held.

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
