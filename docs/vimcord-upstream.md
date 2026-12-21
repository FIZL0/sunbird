# Vimcord: the API changes to offer upstream

For Sunbird pull requests. The person submits them. Vimcord (`plugins/vimcord`) needs more from
the host than upstream's plugin API has: 15 new functions in `wit/ui.wit`, one in
`wit/appearance.wit`, and a few smaller changes. All are listed here, split into what to offer
upstream and what stays in the fork. Upstream's `wit/` had none of the new functions on
2026-12-21.

"Offer upstream" means a plugin other than Vimcord could use it and it finds what it needs in
Discord by pattern. "Fork only" means it rests on offsets measured build by build, on one
distribution's files, or on the shape of Vimcord's own UI. The new functions work on Linux
desktop only, except five that `wit/ui.wit` gives for desktop: `add-shortcut-with-repeats` (macOS
and Windows send no repeats), `current-place-names`, `drawn-messages`, `drawn-message` and
`show-message-cursor`.

## Offer upstream

| Function | What it does | Needs |
| --- | --- | --- |
| `send-key` | presses and releases a key in Discord (F2) | |
| `add-shortcut-with-repeats` | tells a held key's repeats from its press (F3) | |
| `current-place-names` | names of the open channel and server | |
| `drawn-messages` | ids of the chat rows on screen | |
| `drawn-message` | the message a row on screen draws | |
| `show-message-cursor` | marks one row as the cursor | |
| `scroll-list` | scrolls the chat list by any share of a page | |
| `align-message` | puts the cursor's row at the top, middle or bottom | `show-message-cursor`, `scroll-list` |
| `focus-list` | puts Discord's keyboard focus in the server, channel or member list | |
| `open-reaction-picker` | opens Discord's reaction picker on the cursor's message | `show-message-cursor`, `focus-list`'s F6 hook |
| `open-media-viewer` | opens Discord's media viewer on an attachment | `focus-list`'s F6 hook |

Smaller changes to offer with them:

- F1, plain keys as shortcuts (below).
- The `status-bar` slot of `mount`: a strip along the window's bottom.
- `tweaks.hide("composer.caret")`: hides the message box's blinking caret.

## Fork only

| Function | What it does | Why it stays |
| --- | --- | --- |
| `ringed-row` | the key of the row Discord's ring is on | offsets measured per Discord build; `failed` on any other |
| `ring-row` | puts the ring on the row with a key | the same, and checked live on the DM list only |
| `scroll-at` | a mouse wheel at any point of the window | a plugin can scroll anything by coordinates; Vimcord uses it for the DM list |
| `scroll-which-key` | scrolls the which-key box | only makes sense with the which-key box |
| `appearance.omarchy-colors` | the current Omarchy theme's colors file | reads one distribution's files |

The `which-key` slot of `mount` stays with `scroll-which-key`: the box is drawn after LazyVim's,
for Vimcord's keymap.

## F1: plain keys as shortcuts

**What.** `add-shortcut` (and `phoenix.ui.addShortcut`) no longer needs Ctrl or Alt on Linux
desktop, and accepts `Escape`, `Backspace`, `Space`, `Enter` (or `Return`), `Tab`, the arrows and
the US punctuation keys. Shift is matched exactly. A held key is always taken from Discord, so a
plugin changes mode by dropping its shortcuts and adding them again. Two changes reach existing
shortcuts on Linux: a held one now sends `press` again for each key repeat, and the keys pressed
after one wait until `on-event` returns, two seconds at most. macOS and Windows still refuse
plain keys. Keys follow the physical US QWERTY layout.

**Why.** A modal keymap has to take `j`, `k`, `g` and Escape without a modifier, and give them
back while the person types.

**Files.** `wit/ui.wit` (doc of `shortcut` and `add-shortcut`),
`crates/runtime-desktop/src/shortcuts.rs`, `crates/runtime-desktop/src/js/ui.rs`,
`crates/runtime/src/wasm/imports.rs`, `crates/runtime/phoenix.d.ts`.

## F2: `send-key`, so a plugin can press a key in Discord

**What.** `ui.send-key(key: shortcut)` presses and releases a letter, digit, punctuation key,
`Escape`, `Tab`, `Enter` (or `Return`), `Space`, an arrow, `Home`, `End`, `PageUp` or `PageDown`,
with ctrl, alt and shift, in Discord's focused window and past any held shortcut. Sent keys skip
the shortcut filter, so they cannot loop back into the plugin. It returns `invalid` on macOS,
Windows and for other keys, and `failed` before the window has had a key or pointer event.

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

**What.** `ui.add-shortcut-with-repeats(tag, repeats, shortcut)`. The first press of a held key
goes to `tag` as `press`, as with `add-shortcut`. Each repeat that the system sends while the key
stays down goes to `repeats` as `press`, or to no tag at all when `repeats` is `none`.
`add-shortcut`'s repeats arrive as presses to the same tag.

**Why.** With one press per key repeat, a plugin cannot tell a repeat from a press. A held `p` in
a modal keymap pinned and unpinned the message by turns, and a held `Space` `p` opened the pins
and then pinned the message under the cursor. Vimcord holds all its keys with this call and lets
only its motions repeat.

Why a new function and not a new case of the `event` variant: a component built against the old
variant would no longer match the host's type, so installed plugins would stop loading. A new
function leaves them as they are.

**Files.** `wit/ui.wit`, `crates/runtime/src/wasm/imports.rs`, `crates/runtime/src/lib.rs`,
`crates/runtime-desktop/src/shortcuts.rs`.

## Before the PR

These change a WIT interface, so plugin authors get them with the next `sunbird-sdk`. Vimcord is
the example user.
