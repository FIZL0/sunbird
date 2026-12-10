# B81: vimcord DM list: j after 2 left pane 2 and later keys typed into the message box

## Question

Does the DM list ring break on `j` after `2`, as reported in R19a: the first `j` or Escape leaves pane 2 for pane 3,
the ring does not move, and later keys go into the message box?

Result: reproduced, and the cause is the probe's keys, not vimcord. No vimcord code changed. A new vimcord-check area,
`dm_ring`, guards the behaviour.

## What I did

- Added `scripts/dev-linux/check-dm-ring.sh` (area `dm_ring`, sourced by `vimcord-check.sh`). Run it with
  `VIMCORD_CHECK_AREAS=dm_ring sh scripts/dev-linux.sh vimcord-check`.
- Steps: `1`, Return (DMs open), `2`, and open a DM if none is open (`check_dm_open`). Then `1`, Return again so Discord
  restores that DM, which is the reported start state. Then `2`, then `j`, `j`, `k`, `2`, `k`. Each `j` and `k`
  must change the window title (a DM opened) and leave the left part of the status bar (mode and pane, "2 channels")
  as it was. Escape returns to the messages pane.
- It is opt-in: not in the default area list, so it cannot change where later areas (`double_click`, `escape_ladder`)
  start.
- Run 1 (main's vimcord, headless sway, 1280x800): `j` after `2` opened the next DM, but the step failed. The whole
  status bar was compared, and its right end names the open channel. The pane label stayed "2 channels". The check now
  compares only the bar's left 640 pixels.
- Run 1 screenshots, looked at blurred: after `2` the blue ring was on Friends (the row Discord rang last in the list),
  not on the open DM. After `j` the next DM row, one row down, took the open-row look. The blue ring left the list,
  because Discord gives the message box its focus on open. vimcord stayed in pane 2.
- Run 2 (this time Discord restored the last DM at start, the exact reported state): every step passed. `j`, `j`, `k`,
  `2`, `k` each opened a DM, and the status bar stayed "2 channels" NORMAL. `vimcord-check` passed.
- Same run 2, a temporary probe at the end (removed before commit) sent the report's keys with plain `wtype`, with no
  `WTYPE_US` prefix, after `2`. The status bar went to "3 messages" after a plain `wtype j`, which is the report.
  Then plain `wtype j 2 k` put text in the message box (the box was ringed and held typed characters). The probe then
  emptied the box (`i`, Ctrl+a, BackSpace, Escape), and its screenshot showed the placeholder again.
- After the spec review, each `j` and `k` step also measures the DM list (`CHECK_DM_LIST`): at least 1000 pixels must
  change there outside what changes by itself, as `check_list_ring_pixels` counts. The step now fails when the title
  stays, the bar strip is half the window wide (it follows `VIMCORD_CHECK_W`), and the second `2` checks that the
  pane stayed.
- Run 3 (the committed area, main's vimcord): passed. The DM list moved 19092, 9234, 9034 and 19495 pixels on `j`,
  `j`, `k` and `k`. The larger first and last ones also take the blue ring off Friends.

## Cause

- `wtype` gives each key it types the next keycode of its own keymap, and vimcord matches evdev codes. The first key
  typed lands on evdev 1, which is Escape. So vimcord took `j` as Escape and went to the messages pane.
- Discord reads keysyms, so the later keys typed as text into the box, which then had the focus.
- The comment on `WTYPE_US` in `scripts/dev-linux/check-lib.sh` says the same. R19a1 found that plain `wtype` typed
  "1j" into the box. R19a's probe used plain `wtype`.

## Check wording

- The task asked that `j` after `2` move the ring one row. In the channels pane `j` opens the next channel (Alt+Down,
  by design, task B73). What moves one row is the open row. Discord's blue ring goes to the message box.
- The area checks that a DM opened, that the DM list's rows moved, and that the pane stayed.
- Escape after `2` going to pane 3 is vimcord's design (Escape backs out of a list pane), not part of the bug. Down is
  no vimcord key in NORMAL. The report saw Down typed into the box because Discord's focus was already there. Neither
  is a step in the area.
- After `2` the blue ring is on the row Discord rang last in the list (Friends here), not always on the open DM. That
  is the Shift+Tab, Tab of B75.

## Not verified

- A real desktop with a real keyboard. Only headless sway with `wtype` was tested. A real keyboard sends evdev codes
  directly, so the plain-`wtype` cause cannot happen there.
- `dm_ring` inside a full `vimcord-check` run (all areas). It was only run alone, and it is opt-in.
- That the ring moves exactly one row. The area measures that the DM list's rows changed, not by how many rows. One
  row was seen by eye in run 1's blurred screenshots.

## Cleanup

- Screenshots deleted (they show private chats). None committed.
- The temporary probe was removed.
- The message box draft typed by the probe was emptied in the same run.
