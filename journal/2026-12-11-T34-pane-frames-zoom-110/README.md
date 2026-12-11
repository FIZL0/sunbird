# T34 pane frames checked live at 110% zoom

F37 padded Discord's panes in by their frames, but only the unit test covered 110% zoom. The headless
check had no zoom step. This task adds one, and looks at the frames live at 110%.

## What I did

- Added a vimcord-check area `look_zoom`. It runs only when named:
  `VIMCORD_CHECK_AREAS=look_zoom scripts/dev-linux.sh vimcord-check`.
- The area is `check_look_zoom_steps` in scripts/dev-linux/check-look.sh. It:
  - sends Ctrl+= (Discord goes from 100% to 110%) and checks that the frames' label strip changed;
  - sets `CHECK_LOOK_ZOOM=110` and reruns `check_look_side_panels` (the DM profile and the member list:
    the members frame must follow each panel at its zoomed edge) and `check_look_friends` (the Friends
    page shot);
  - sends Ctrl+- back to 100% and checks that the label strip is as it was before.
- scripts/dev-linux/vimcord-check.sh gained a help paragraph for the area.
- `check_look_side_edge` now scales the panel width by `CHECK_LOOK_ZOOM` (a percent, default 100).
- `check_look_side_state`, only when the zoom is not 100, also accepts a border 1 px right of the
  expected column. At 110% a DM profile is 354.2 px wide, and GPUI rounds each frame edge on its own.
  Frame 4's left border was at x 929-930, not 928, measured from the screenshot.

## What failed or was learned

- Ctrl+0 does not reset zoom on this Discord build (2.0.100825). The shot after it was still at 110%.
  Ctrl+- does step back to 100%.
- Zoom does not persist across restarts. The next run started at 100%. Zoom is not stored in
  device_prefs.json.
- First run: the DM profile step failed at 110% as "partly". The cause was the 1 px rounding above.
  The tolerance fixed it.
- First run: "labels not back as before" after Ctrl+-. The strip was identical, pixel for pixel. The
  bug was in the script: `check_look_changes` and `check_look_friends` both overwrote the shell global
  `before`. The variable is renamed to `unzoomed`.
- Once, vimcord-check refused to start because another slot's Discord Phoenix was running. It was gone
  a minute later. The run was repeated.
- Area order matters. The zoom area's Ctrl-o walk back left the DM's message box focused. When `look`
  ran right after `look_zoom`, its DM profile step failed: Space m did nothing, and nothing was typed
  (the box still shows its placeholder). `look` passes on its own at 100% (F37). The help text says to
  run `look_zoom` on its own.
- Found while looking: the channel header row's right-hand icons sit on the boundary between frames 3
  and 4. In a server channel the member list icon is cut by frame 3's right border, at 100% too, so
  zoom does not cause it. In a DM at 110% the add-friend icon sits on frame 4's left border. The header
  row spans both frames. Filed as B90 (low).

## Checks

- Final run, headless sway at 1280x800, dev-fast libphoenix built from this branch:
  `VIMCORD_CHECK_AREAS="look_zoom look" scripts/dev-linux.sh vimcord-check`.
  - `look_zoom` passed fully. The labels changed on Ctrl+=. The members frame followed the DM profile
    and the member list at 110%. The labels were as before after Ctrl+-.
  - `look` then failed its DM profile step, for the focus reason above. This is area order, not the
    frames.
- Screenshots at 110% checked by eye. These sit inside their frames: the server rail icons, the channel
  sidebar (guild banner, search box), the messages header row (channel, DM, and Friends headers), the
  Friends tabs and search, the composer, the DM profile card, and the member list rows. The frames
  scale with the zoom: the labels and the title bar move down, and frames 2, 3 and 4 sit on the zoomed
  pane edges.
- Screenshots were deleted after looking, because they show private chats.
- Leftover state: none. The check closed Discord, and its zoom is back at 100%.

## Not verified

- Zoom levels other than 100% and 110%: 125%, and below 100%.
- Only a 1280x800 window.
- Only Linux, Discord 2.0.100825.
- The user panel at the bottom left still overlaps the rail and channel frames. This is known from F37.
  It was not looked at again.
- The `look` area after `look_zoom` in one run. It passes on its own at 100%.
