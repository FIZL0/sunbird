# Vimcord: the API changes to offer upstream

For Sunbird pull requests. The person submits them. Vimcord (`plugins/vimcord`) needs more from
the host than upstream's plugin API has: 17 new functions in `wit/ui.wit`, one in
`wit/appearance.wit`, and a few smaller changes. All are listed here, split into what to offer
upstream and what stays in the fork. Upstream 0.8.6 (9db86e4d) has none of the new functions in
its `wit/`, as checked at the C5 merge.

"Offer upstream" means a plugin other than Vimcord could use it and it finds what it needs in
Discord by pattern. "Fork only" means it rests on offsets measured build by build, on one
distribution's files, or on the shape of Vimcord's own UI. The new functions work on Linux
desktop only, except five that `wit/ui.wit` gives for desktop: `add-shortcut-with-repeats` (on
macOS and Windows it is `add-shortcut`, so no repeats are told apart), `current-place-names`,
`drawn-messages`, `drawn-message` and `show-message-cursor`.

## Offer upstream

| Function | What it does | Needs |
| --- | --- | --- |
| `send-key` | presses and releases a key in Discord (below) | |
| `add-shortcut-with-repeats` | a key by its place on a US keyboard, with or without a modifier, and tells its repeats from its press (below) | |
| `current-place-names` | names of the open channel and server | |
| `drawn-messages` | ids of the chat rows on screen | |
| `drawn-message` | the message a row on screen draws; upstream's `stores.drawn-message` is the same call, behind the gateway grant | |
| `show-message-cursor` | marks one row as the cursor | |
| `scroll-list` | scrolls the chat list by any share of a page | |
| `align-message` | puts the cursor's row at the top, middle or bottom | `show-message-cursor`, `scroll-list` |
| `focus-list` | puts Discord's keyboard focus in the server, channel or member list | |
| `open-reaction-picker` | opens Discord's reaction picker on the cursor's message | `show-message-cursor`, the F6 locator in `focus.rs` |
| `reply-to` | puts a reply to a message in its message box, with or without a ping, as the message's menu Reply does (below) | `show-message-cursor`, the F6 locator in `focus.rs`, upstream's delete-command locator |
| `edit-message` | opens a message to edit in its row, as the message's menu Edit does (below) | `show-message-cursor`, the F6 locator in `focus.rs`, upstream's delete-command locator |
| `open-media-viewer` | opens Discord's media viewer on an attachment | the F6 locator in `focus.rs`, `message_viewer.rs` |

Smaller changes to offer with them:

- The `status-bar` slot of `mount`: a strip along the window's bottom.
- `composer.caret`, a new id for `tweaks.hide` next to upstream's `dm.nitro`, `dm.shop` and
  `dm.quests`: hides the message box's blinking caret.

The table's functions rest on these locators in `crates/sigs/src/locate`, which the fork adds to
upstream's: `caret.rs`, `focus.rs`, `member_list.rs`, `message_viewer.rs`, `page_scroll.rs`,
`pane_update.rs` and `reaction_picker.rs`, plus `MessageRow::helper`, `MessageRow::chat_row` and
`MessageBody::highlight` in `message.rs`. They pass on Linux 2.0.100825, except `chat_row`, which
was checked on 2.0.101321 and 2.0.101652 only. `page_scroll.rs` misses on 2.0.101321, so
`scroll-list` and `align-message` are `not-found-in-this-build` there.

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

## `send-key`, so a plugin can press a key in Discord

**What.** `ui.send-key(key: shortcut)` presses and releases a letter, digit, punctuation key,
`Escape`, `Tab`, `Enter` (or `Return`), `Space`, an arrow, `Home`, `End`, `PageUp` or `PageDown`,
with ctrl, alt and shift, in Discord's focused window and, on Wayland, past any held shortcut
(below). Sent keys skip the shortcut filter, so they cannot loop back into the plugin. It returns
`invalid` on macOS,
Windows and for other keys, and `failed` before the window has had a key or pointer event.

- Wayland: the key is queued and handed to the saved `wl_keyboard` dispatcher from the hooked
  `wl_display_dispatch(_queue)_pending` on GPUI's thread, with modifier events around it,
  woken by a `wl_display.sync`.
- X11: synthetic key events are handed out of `next_event`, woken by a discarded
  `get_input_focus` reply.

**Held shortcuts.** On Wayland a sent key passes the keys held with `add-shortcut`. On X11 GPUI
handles its events later, so a key held with `add-shortcut` still takes a sent key.

**Why.** A held key is gone from Discord, so Vimcord turns `j` into Down, `gg` into Home and
so on by sending Discord's own keys.

**Files.** `wit/ui.wit`, `crates/runtime/src/platform.rs`, `crates/runtime/src/lib.rs`,
`crates/runtime/src/wasm/imports.rs`, `crates/runtime-desktop/src/lib.rs`,
`crates/runtime-desktop/src/shortcuts.rs`.

## `add-shortcut-with-repeats`, plain keys whose repeats a plugin can tell from a second tap

**What.** `ui.add-shortcut-with-repeats(tag, repeats, shortcut)` takes a key by its place on a US
QWERTY keyboard: a letter, digit, US punctuation key, Space, Escape, Backspace, Enter (or Return),
Tab, or an arrow. It works with or without Ctrl or Alt, and Shift is matched exactly. On Linux it
sees the key before GPUI does, and keeps the keys pressed meanwhile back until its handler has
returned. The first press of a held key goes to `tag` as `press`. Each repeat that the system
sends while the key stays down goes to `repeats` as `press`, or to no tag at all when `repeats`
is `none`. On macOS and Windows it is `add-shortcut`, which refuses plain keys and sends each
repeat to `tag`. Its host type is `KeySpec` and its method `add_key`. While the settings record a
shortcut, the Ctrl and Alt keys a plugin holds go to the recorder.

`add-shortcut` is upstream's, unchanged, with Ctrl or Alt required.

**Why.** A modal keymap has to take `j`, `k`, `g` and Escape without a modifier, and give them
back while the person types. With one press per key repeat, a plugin cannot tell a repeat from a
press. A held `p` in a modal keymap pinned and unpinned the message by turns, and a held `Space`
`p` opened the pins and then pinned the message under the cursor. Vimcord holds all its keys with
this call and lets only its motions repeat.

Why a new function and not a new case of the `event` variant: a component built against the old
variant would no longer match the host's type, so installed plugins would stop loading. A new
function leaves them as they are.

**Files.** `wit/ui.wit`, `crates/runtime/src/platform.rs` (`KeySpec`, `add_key`),
`crates/runtime/src/wasm/imports.rs`, `crates/runtime/src/lib.rs`,
`crates/runtime-desktop/src/lib.rs` (`add_key`), `crates/runtime-desktop/src/physical_keys.rs`,
`crates/runtime-desktop/src/key_order.rs`, `crates/runtime-desktop/src/shortcuts.rs`.

## `reply-to`, a reply in the message box

**What.** `ui.reply-to(id, ping)` puts a reply to message `id` in its channel's message box, as the
message's menu Reply does, pinging its author when `ping` is true. Your own messages never ping
you. Nothing is sent. Like `open-reaction-picker`, it presses the F6 jump and waits for Discord to
take the call, and it runs Discord's message command runner, which the menu's Reply and
Shift+Delete run through, on the pane that drew the message. Linux desktop only:
`not-found-in-this-build` where Discord's message commands, or what `open-reaction-picker` needs,
was not found.

**Why.** Vimcord's `r` and `R` used Discord's named commands for a reply, which upstream 0.8.6
removed. The menu's own Reply runs in their place.

**`edit-message`.** `ui.edit-message(id)` takes the same path with command 1, Discord's Edit, and
opens message `id` to edit in its row. The caller must check that the message is by the current
user: Discord's Edit is there only on the user's own messages. Nothing is sent. Vimcord's `e` used
Up before, which reaches only the last message.

**Files.** `wit/ui.wit`, `crates/runtime/src/platform.rs`, `crates/runtime/src/wasm/imports.rs`,
`crates/runtime-desktop/src/lib.rs`, `crates/runtime-desktop/src/reactions/picker.rs`,
`crates/runtime-desktop/src/delete_confirm.rs`.

## Before the PR

These change a WIT interface, so plugin authors get them with the next `sunbird-sdk`. Vimcord is
the example user.
