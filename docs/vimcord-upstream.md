# Vimcord: the key API change to offer upstream

For a Sunbird pull request. The person submits it. Two small changes to the plugin UI API let
a plugin hold plain keys and press keys in Discord, which is all Vimcord (`plugins/vimcord`)
needs from the host.

## F1: plain keys, Escape and Space as shortcuts

**What.** `add-shortcut` (and `phoenix.ui.addShortcut`) no longer needs Ctrl or Alt on Linux
desktop, and accepts the key names `Escape` and `Space`. Shift is matched exactly as before.
A held key is always taken from Discord, so a plugin changes mode by dropping its shortcuts
and adding them again. macOS and Windows still refuse plain keys and the new names. Keys
follow the physical US QWERTY layout (evdev codes). Ctrl+Shift+C is unchanged.

**Why.** A modal keymap has to take `j`, `k`, `g` and Escape without a modifier, and give them
back while the person types.

**Files.** `wit/ui.wit` (doc of `shortcut` and `add-shortcut`),
`crates/runtime-desktop/src/shortcuts.rs`, `crates/runtime-desktop/src/js/ui.rs`,
`crates/runtime/src/wasm/imports.rs`, `crates/runtime/phoenix.d.ts`.

## F2: `send-key`, so a plugin can press a key in Discord

**What.** New `ui.send-key(key: shortcut)` presses and releases a letter, digit, `Escape`,
`Space`, `Up`, `Down`, `Home`, `End`, `PageUp` or `PageDown`, with ctrl, alt and shift, in
Discord's focused window and past any held shortcut. Sent keys skip the shortcut filter, so
they cannot loop back into the plugin. It returns `invalid` on macOS, Windows and for other
keys, and `failed` before the window has had a key or pointer event (Wayland).

- Wayland: the key is queued and handed to the saved `wl_keyboard` dispatcher from the hooked
  `wl_display_dispatch(_queue)_pending` on GPUI's thread, with modifier events around it,
  woken by a `wl_display.sync`.
- X11: synthetic key events are handed out of `next_event`, woken by a discarded
  `get_input_focus` reply.

**Why.** A held key is gone from Discord, so Vimcord turns `j` into Down, `gg` into Home and
so on by sending Discord's own keys.

**Files.** `wit/ui.wit`, `crates/runtime/src/platform.rs`, `crates/runtime/src/lib.rs`,
`crates/runtime/src/wasm/imports.rs`, `crates/runtime-desktop/src/lib.rs`,
`crates/runtime-desktop/src/shortcuts.rs`.

## Before the PR

Both are Linux desktop only and change a WIT interface, so plugin authors get the new
function with the next `sunbird-sdk`. Vimcord is the example user.
