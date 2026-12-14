# B90 pane frames: header icons off the frame boundary

T34's live look at 110% found that the channel header row's right-hand icons sit on the boundary between pane frames [3] and [4].
The fix keeps the whole header row inside frame [3]. The live check is still blocked, because Discord Phoenix is logged out here.

## What I did

- Changed `right_padding(edges, pad, side)` in crates/runtime-desktop/src/pane_frames.rs.
  - The header rows (`channel-header`, `friends-header`) now add the width of the side panel the frames last drew to the right padding.
  - The side panel is the member list (265 px) or the DM profile (322 px) at 100% zoom. The width is in rems, so it follows zoom.
  - Other panes keep the frame's padding only.
- Added the unit test `the_header_row_lies_inside_the_messages_frame` in the pane_frames.rs tests.
  - It checks the member list, the DM profile and no panel, at 100% and 110%.
  - The header row's right edge must sit inside frame [3]'s inner box.
- Kept the whole header inside frame [3]. I did not split it at the boundary.
  - Discord has no separate id for the header's right-hand part that we know of. Splitting would need more reverse work.
  - Padding the row puts every icon wholly inside one frame.
  - The cost: frame [4] has an empty strip at its top where the header used to run, and the header title has less room.

## What failed or was learned

- Before the fix, the new test failed on main's code: "Members at 1: the header row's right 1270 past 1005".
- After the fix, 13 of 13 pane_frames tests pass.
- Timing: the header reads the side the previous frame drew. When a panel shows, its render forces a redraw. When it hides, the 200 ms watch redraws. So the header follows the panel one frame late at most.
- The live check failed before any header shot. Discord Phoenix opened on its login page ("Welcome back!", logged out). The check stopped at "open a channel", the palette steps and "no DM open". Same login block as T60. Screenshots were deleted.

## Checks

- Unit tests: 13 of 13 pane_frames tests pass after the fix.
- Live check on main's code, headless sway at 1280x800: `VIMCORD_CHECK_AREAS=look scripts/dev-linux.sh vimcord-check`. It stopped at the login page, so it checked nothing about the header.

## Not verified

- The live look before and after the fix: the `look` and `look_zoom` runs, the member list and DM profile shots, and every header icon wholly inside frame [3] or [4]. Discord Phoenix on this machine is logged out. A person has to log in first.
- Whether the header row runs over the side panel on every page that has one. This is assumed from T34's report and the brief.
- How the empty strip at frame [4]'s top looks.
- Only Linux, Discord 2.0.100825.
