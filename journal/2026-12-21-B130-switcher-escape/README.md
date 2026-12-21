# B130: Escape closes the quick switcher in one press, text or not

## What the task is

Plan item B130 (vimcord): with text typed in the quick switcher, one Escape only emptied its box. A second Escape
was needed to close it. The goal is that one Escape closes the quick switcher, with or without typed text.

## Cause

Discord's Escape empties a switcher box that holds anything, and closes the switcher only when the box is empty.
vimcord sent one Escape, so a box with text stayed open.

## What was tried

probe.sh, beside this file, ran live in Discord Phoenix on 2026-12-21. The results below come from the screenshots.

- A: with text, two Escapes close the switcher.
- B: a period, Escape, Escape closes it.
- D: Ctrl+K in an open switcher with text closes it at once. If a click had closed the switcher, Ctrl+K would open a
  new one.
- G: Ctrl+F with the switcher open does nothing. The period after it lands in the switcher's box.
- E: after a click closed the switcher, a period lands in the message box. It is deleted again and never sent.

So a period, Escape, Escape is enough for an open switcher. After a click it is not enough. The period stays in the
message box, and both Escapes go to the chat.

The choice is search's keys: Ctrl+F, period, Escape, Escape (`close_search` in keymap.rs). With the switcher open,
Ctrl+F is ignored. With the switcher clicked away, Ctrl+F opens search, and search takes the period and both Escapes.

## What changed

- `plugins/vimcord/src/keymap.rs`: in `step_keys`, Escape in a finder sends `close_search()`. `step_search` gives one
  plain Escape itself for search with no channel open. That case used to fall through to the finder arm. Replies and
  edits still send one Escape.
- `scripts/dev-linux/check-switcher.sh`: `check_switcher_open` looks at the switcher's panel. `check_switcher_escape`
  sends one Escape and fails when the switcher still shows. `check_switcher_clicked_away` covers the click case.
- The README.md and FEEL.md that describe the quick switcher now say the same: one Escape closes it.

## Why B11's check missed it

B11's step in check-switcher.sh pressed Escape twice on purpose ("empties the search", then "closes the quick
switcher") and never looked whether the switcher still showed after the first. `check_switcher_escape` now does
look, and fails when it does.

## Checks

- Before the fix (new check on main's keymap.rs fails): `FAIL: 'Escape with text in the quick switcher' left the quick switcher: open`
  and `FAIL: 'Escape with text after Space f' left the quick switcher: open`.
- After the fix, the same check (`VIMCORD_CHECK_LONG_FIRST=1 VIMCORD_CHECK_AREAS=switcher scripts/dev-linux.sh vimcord-check`):
  "quick switcher closed" for all three cases. "message box unchanged" and no search open after the click, passed.
- A temporary probe on the Friends page, with text, empty, and clicked away: all closed in one Escape. Nothing was
  left in its search box.
- `cargo test --locked -p vimcord-host-tests`: 197 passed.
- `check-honeypot-test.sh` passed on the changed script.
- In a DM (temporary probe, not committed): with text, one Escape closed the switcher. After a click-away, Escape
  left the message box empty and no search open. Two earlier probe runs meant for a DM had landed on the Friends and
  Message Requests pages; Escape closed the switcher there too. Going to the DM opened a few DMs, as `J` does.
- All screenshots were deleted.

## Not verified

- That no Escape reached the chat was read from the screen and the key counts, not from the channel's read state.
- A click-away in a channel with no search box (perhaps a forum or voice page). The period could land, unsent, in the
  message box.
- Escape after Return in a finder is unchanged (B123) and was not tried.
- shellcheck is not installed here. `sh -n` passed.
