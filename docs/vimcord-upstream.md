# Vimcord: the key API change to offer upstream

For a Sunbird pull request. The person submits it. Three small changes to the plugin UI API let
a plugin hold plain keys, press keys in Discord and tell a held key from a second tap, which is
all Vimcord (`plugins/vimcord`) needs from the host.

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

## F3: `add-shortcut-with-repeats`, so a plugin can tell a held key from a second tap

**What.** New `ui.add-shortcut-with-repeats(tag, repeats, shortcut)`. The first press of a held key
goes to `tag` as `press`, as with `add-shortcut`. Each repeat that the system sends while the key
stays down goes to `repeats` as `press`, or to no tag at all when `repeats` is `none`.
`add-shortcut` is unchanged: its repeats still arrive as presses to the same tag. Linux desktop
only, like F1 and F2.

**Why.** The Linux host sent one press per key repeat, and a plugin could not tell a repeat from a
press. A held `p` in a modal keymap pinned and unpinned the message by turns, and a held `Space` `p`
opened the pins and then pinned the message under the cursor. Vimcord holds all its keys with the
new call and lets only its motions repeat.

Why a new function and not a new case of the `event` variant: a component built against the old
variant would no longer match the host's type, so installed plugins would stop loading. A new
function leaves them as they are.

**Files.** `wit/ui.wit`, `crates/runtime/src/wasm/imports.rs`, `crates/runtime/src/lib.rs`,
`crates/runtime-desktop/src/shortcuts.rs`.

## Before the PR

All three are Linux desktop only and change a WIT interface, so plugin authors get the changes
with the next `sunbird-sdk`. Vimcord is the example user.
