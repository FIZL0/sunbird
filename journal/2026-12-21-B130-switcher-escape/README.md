# B130: Escape in the quick switcher with text typed only empties it

Not fixed yet, no code changed. The session that carried B130 with B136 ended first: Discord on this machine was held
by task R79, and what to send can only be found out live.

## Why B11's check missed it

B11's step in check-switcher.sh pressed Escape twice on purpose ("empties the search", then "closes the quick
switcher") and never looked whether the switcher still showed after the first.

## What is ready

probe.sh, beside this file: a temporary vimcord-check area. Append it to scripts/dev-linux/check-switcher.sh, run
`VIMCORD_CHECK_LONG_FIRST=1 VIMCORD_CHECK_AREAS=switcher_probe scripts/dev-linux.sh vimcord-check`, look at the
screenshots, then take it out again. It never ran. It asks:

- A: how many Escapes close the switcher with text in it.
- B: whether a period, Escape, Escape closes it.
- D: what Ctrl+K does in an open switcher with text.
- G: what Ctrl+F does while the switcher is open (whether it closes it, or puts the focus back in its box).
- E: after a click closed the switcher, where a period lands (it is deleted again, never sent).

## Read from the code, not tried

- With the switcher closed by a click, a period would likely land in the message box, and both Escapes reach the
  chat, which marks the channel read. Today one Escape reaches it there.
- The change belongs in keymap.rs: a finder that is not search and not the reaction picker (step_keys, the
  `Key::Escape if opened` arm). escape_after_what_vimcord_opened_still_closes_it, ctrl_k_opens_the_quick_switcher_in_insert
  and space_f_opens_the_quick_switcher_as_space_space_does expect one Escape there now.
- The check needs to see the switcher itself, as check_search_open does for search. A screen that changed proves nothing.

## Not verified

Everything above but B11's check: nothing ran live.
