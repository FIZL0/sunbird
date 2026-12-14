# B90 pane frames: header icons off the frame boundary

T34's live look at 110% found that the channel header row's right-hand icons sit on the boundary between pane frames [3] and [4].
The fix keeps the whole header row inside frame [3]. The live check now passes, before and after, with Discord Phoenix signed in. The person signed it in on 2026-12-14.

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

## Live check, 2026-12-14 (signed in)

- Ran on omarchy-desktop, headless sway at 1280x800, Discord 2.0.100825, as two separate runs:
  - `VIMCORD_CHECK_AREAS=look scripts/dev-linux.sh vimcord-check`
  - `VIMCORD_CHECK_AREAS=look_zoom scripts/dev-linux.sh vimcord-check`
  - Both printed "vimcord-check passed".
- Before the fix:
  - The fix is already on main (b2adae3b, merged when the task blocked).
  - For the before run I reverted right_padding locally to the frame padding only (the main code before b2adae3b) and ran the look_zoom area.
  - At 110%, in a server channel the member list icon (x about 970) is cut by frame [3]'s right border (about x 981).
  - At 110%, in a DM the add-friend icon (x about 928) sits on frame [4]'s left border (about x 931), and the search box lies inside frame [4].
  - That is the bug as T34 reported it.
  - Then I put the fix back. git status is clean.
- After the fix:
  - look at 100%: member-list shot and DM profile shot. Every header icon (channel name, Follow, threads, mute, pin, members, search box; DM call, video, pin, add-friend, profile, search) lies wholly inside frame [3]. Frame [4] holds only the member list or profile.
  - look_zoom at 110%: the same in both shots. The search box ends about 3 px inside frame [3]'s right border.
  - In the DM at 110% the header title (the DM's name) is cut off by the narrower row. This is the cost named under What I did.
- The screenshots showed the person's chats, so they were deleted after looking.

## Checks

- Unit tests: 13 of 13 pane_frames tests pass after the fix.
- Live `look` and `look_zoom` runs with Discord signed in: the script passes either way (it does not measure header icons), so the check is the look at the shots. Before the fix they show the icons on the frame boundary; after it, every icon inside frame [3] (see the live check section).

## Not verified

- Whether the header row runs over the side panel on every page that has one: checked on a server channel with the member list and a DM with its profile only.
- Only Linux, Discord 2.0.100825, 1280x800.
