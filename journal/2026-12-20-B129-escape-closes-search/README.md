# B129: Escape closes search in one press

## What the task is

Plan item B129 (vimcord): after `/`, Escape left Discord's search open. One surplus Escape would reach the chat and mark the channel read. The goal is that one Escape closes search whole, in a server and in a DM, with or without typed text.

## Cause

Discord's Escape empties a search box that holds anything and closes search only when the box is empty. In a server the box starts with an `in: <channel>` chip, which `/` and `Space` `s` `s` put there. Typed text also counts as "something". vimcord cannot see what was typed, so it cannot know how many Escapes are needed.

Escapes needed to close search, measured live in Discord Phoenix 2.0.100825 on 2026-12-20:

| Where and how search opened | Empty box | Box with typed text |
| --- | --- | --- |
| Server, `/` or `Space` `s` `s` | 2 | 2 |
| Server, `Space` `s` `g` | 1 | 2 |
| DM, `/`, `Space` `s` `s` or `Space` `s` `g` | 1 | 2 |

Before the fix vimcord sent one Escape after search opened, so every state in the table that needs two left search open. Sending two always would be one too many for an empty box, and that one reaches the chat.

## What changed

- `plugins/vimcord/src/keymap.rs`: `Step::search` builds the step for a search that vimcord opened (`/`, `Space` `s` `s`, `Space` `s` `g`). `close_search` is the sequence sent for one Escape: Ctrl+F, a period, Escape, Escape. Ctrl+F puts the focus back in the search box if it moved away, and the period keeps the box from ever being empty. `step_search` maps a key in search's INSERT: Escape gives `close_search`, Return gives no step (it picks a result, as in the quick switcher), and other keys type.
- `plugins/vimcord/src/press.rs`: a `SEARCH` flag beside `FINDER` records that the open finder is search, and in INSERT such keys go through `keymap::step_search`.
- `scripts/dev-linux/check-panels.sh`: `check_search_open` looks at the top of the window's right side for Discord's blue focus ring of the search box and for its Filters popup, and prints `ring`, `popup`, both, or nothing. `check_search_escape` checks that search is open, sends one Escape, and fails if the ring or popup is still there. If it is still there it sends one more Escape and fails. It is used after `/`, after `/` with text, after `Space` `s` `s`, after `Space` `s` `g`, and after `Space` `s` `g` with text.
- `scripts/dev-linux/check-honeypot-test.sh`: a stand-in for `check_search_escape`, which sends one Escape and asks only that the screen change. It lets the honeypot test run the steps that call it.

The quick switcher (Space Space, Space `f`, Ctrl+K) is unchanged: its Escape sends one Escape, so with text typed in it the first press only empties it and a second closes it.

With no channel open (the Friends page), Escape stays one plain Escape.

## Why F9's check missed it

F9 was about the mode display and about NORMAL's `k` and `gg` editing the message box. Its check never opened search. Its live run was skipped because the person's Discord was open. The later search steps only asked that the screen changed after Escape, and the chip going away satisfied that, so the leftover search passed.

## What was tried

- Probe 1: its detector read a fixed place meant for a server. With a DM open it saw nothing, so it pressed Escape three times per case. Up to two surplus Escapes reached one DM, which may have marked it read.
- Probe 2: found the blue ring wherever the search box is, and stopped pressing once search was closed. That is the detector `check_search_open` now uses.

## Checks

All live runs: `VIMCORD_CHECK_LONG_FIRST=1 VIMCORD_CHECK_AREAS=panels scripts/dev-linux.sh vimcord-check`, Discord 2.0.100825.

- Before the fix (fails on main's keymap.rs and press.rs, with the new check): `FAIL: 'Escape leaves search' left search open: ring popup still on screen`, the same for `/` with text, Space s s, and Space s g with text. Space s g with an empty box passed, as the task says.
- After: all five say "search closed: no focus ring, no popup", and vimcord-check passed.
- With the final code, a temporary probe area (not committed) after panels: `/`, `/` with text, Space s s, Space s g and Space s g with text in a server and in a DM, one Escape each. All ten closed whole and the message box looked as before. Also `/`, text, a mouse click into the message box, then Escape, in a server and in a DM: the text and chip went, and the message box stayed empty.
- The first version sent a space, not a period. On the Friends page, which has no channel search, a space could press the button or row Discord's focus is on, so it is a period now, and one plain Escape when no channel is open.
- `cargo test -p vimcord-host-tests`: 187 passed. `check-honeypot-test.sh`: passed.
- All screenshots were deleted.

## Not verified

- That no surplus Escape reached the chat was read from the counts (a box holding something takes exactly two, in every state tried), not from the channel's read state.
- On the Friends page the status bar still named the last channel, so vimcord may still think a channel is open there and send the period sequence. `/` then Escape there changed nothing visible.
- Places with no search box that count as an open channel (perhaps a voice channel's page or a forum) were not tried: Ctrl+F would do nothing there and the period could land, unsent, in a message box that has the focus.
- Escape after Return in search is unchanged (two Escapes, task B123) and was not tried.
- shellcheck and rustfmt for the plugins' nightly toolchain: not run.
