# B92: the double_click area's reply bar did not show, and the measure gave up on a short newest row

B91's after run failed in the double_click area of `vimcord-check`. The plugin's handler ran, but
the strip above the message box did not change (strip 280,676 64x26), so no reply bar showed.
This journal covers the three runs that looked at it, the change to
`scripts/dev-linux/check-double-click.sh`, and what is still open.

## What I did

1. Reproduced it on the main branch's script, before any change, in three runs.
   - Run 1, the four-area list (`VIMCORD_CHECK_AREAS='dm look escape_ladder double_click'`):
     passed. The click point was 280 254, because the newest row was a tall message. The reply
     bar showed and went on Escape.
   - Run 2, double_click alone: failed differently. Measuring gave up. Phoenix logged
     `row [270, 670, 664, 26] in list [270, 82, 680, 614]`. The newest message was a 26 px
     one-line message in a DM, and the profile panel narrowed the list. `z b` aligns the row
     with the bottom of the list, which lies under the message box. The click point (y 709) then
     fell past the 100 px-above-the-bottom limit, and the check logged "could not place the
     newest message's row". The screenshot confirmed the row was almost all under the box.
   - Run 3, the four-area list again: reproduced B92 exactly. Same click point (280 254) and same
     strip. The picture after the clicks shows the double click hit the row and selected the
     author's name. The handler logged `double click: reply on <id>`, but no reply bar showed
     anywhere. The strip read was right: the reply never appeared within the roughly 2 s before
     the picture. Phoenix logged no `commands:` warning, so `set_pending_reply` reported no error.
     The same run logged `foreground hang trigger=late_frame` warnings, and its escape ladder
     missed several status bar changes ('a: INSERT' left the bar as it was). So Discord was
     drawing late in that run.
   - Not found: whether the reply was set late or never. `client_commands::reply` in
     `crates/runtime-desktop/src/client_commands.rs` falls back silently when `message_origin`
     returns None, and nothing logs which path ran.

2. Fix, in `scripts/dev-linux/check-double-click.sh` only.
   - `check_double_click_measure` now loops. A new `check_double_click_measure_row` reads the
     align line and returns 2 when the row's click point lies under the message box. The check
     then presses k and `z b`, up to three times. The list is at its end, so the message above
     stays where it is drawn and `z b` logs where. A row taller than the list (one that starts
     above it) is clicked 16 px into its part inside the list.
   - `check_double_click_strip_until` reads the strip up to six times, 0.5 s apart, until it
     differs (after the double click) or matches the before read (after Escape). It says on
     stderr how many reads it took. This covers a late frame. It does not help if the reply is
     never set.
   - The failure message now names the click point and the strip.
   - Offline test of the measuring arithmetic, with fake log lines. The 26 px row returns 2. The
     picture row `[270, 288, 664, 382]` clicks at 278 330. A row starting above the list clicks
     at 278 124. T28's 1280x800 case still clicks at 278 668.

## Live check after the fix

- The four-area list, run once. The first try stopped in the dm area ("no DM open after Space `
  and 8 J"), before double_click ran. The second try passed: click 280 458, the bar showed on the
  first read, and it was gone after Escape. That run was in a different channel and needed no
  extra read, so it does not prove the late-frame case.
- double_click alone could not be run after the fix. The first try's debug shell did not answer
  within 60 s. The second showed the check's Discord logged out (login page), so no place had a
  message box. A person has to log the check's Discord in again before this can run. The
  screenshots from that run showed a login QR code and were deleted at once. All other
  screenshots were lost to a reboot or deleted.

## Not verified

- The `k` fallback, live: double_click alone with a short newest row.
- Whether the B92 failure was a late reply bar or a reply that was never set. It happened in 1
  of 3 runs here, and in B91's after run.
- Repeated runs.

## Next

Log in `client_commands::reply` which path ran: `set_pending_reply` ok, or `message_origin` None
and the menu fallback. Then a failing run says whether the reply was set.
