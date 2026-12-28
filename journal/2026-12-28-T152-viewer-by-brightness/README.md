# T152: the open check now sees the media viewer by the channels pane's brightness

Fixed on 2026-12-28 on this branch (task/T152), in `scripts/dev-linux/check-open.sh` (`git diff main...HEAD`), with a host test in `scripts/dev-linux/check-open-covered-test.sh`. The `open` area failed with "Return left the channel list as it was: no media viewer over the window" though the viewer was open. Found in B188.

## Why it failed

`check_open_differs` counted the pixels that changed under the viewer with `magick compare -metric AE -fuzz 8%` against a limit of 7560. On the ImageMagick here (7.1.2-36) AE is not a count of pixels: it adds up how far each pixel differs. Two 100x100 pictures of #141414 and #020202 give 705.9, not 10000; white against #141414 gives 9215.7. Under the viewer the ground of the system24 palette goes from #141414 to #020202, so the sum stays small.

On real channels pane pictures (280x540 = 151200 pixels), before against with the viewer: AE 7304 at 8% fuzz, just under the limit. At 4% it is 16214 and at 0% 16232, so moving to 4% fuzz would clear the limit only about 2 times over.

## The fix

- Mean brightness (0-255) of the channels pane: 29.5 before the viewer, 2.7 with it, 29.5 after Escape. What changes by itself moved it by 0.01. A new `check_open_covered` calls the window covered when it is less than half as bright as before.
- `check_open_differs` keeps its limit and fuzz; only its comment changed. The settings step in `check-panels.sh` uses it too. Settings have the same fill as the channels pane, so brightness would call open settings closed, though their pictures show private details. A first attempt replaced it outright; the search for callers caught that.
- After Escape both are asked: the pane must not be dimmed, and must look as it did before. The old comparison alone would have missed a viewer that stayed open, as it missed one that opened.

## Host test

`scripts/dev-linux/check-open-covered-test.sh`: 11 made-picture cases (dark, black and light palettes, avatar changes, unreadable pictures). All pass. The other host tests also pass: check-bare-return-test, check-shots-cleanup-test, check-honeypot-test.

## Live

The plain `VIMCORD_CHECK_AREAS=open` run was done on the old code and passed only by skipping: none of the last 15 (then 80) messages of the most recent channel had an image. So a scratch steps file (`VIMCORD_CHECK_STEPS`, not committed) walked with `J` to a place with an image among its latest 12 messages, then ran the real `check_open_steps` there. The old code failed there with the task's message. The new code passed twice in a row on the same message (system24, which the check always pins), with "the media viewer covers the window" and "the channel list shows again".

Then the plain `VIMCORD_CHECK_AREAS=open scripts/dev-linux.sh vimcord-check` on the new code, with no scratch file: passed 2 of 2, and both runs opened the viewer and closed it (the place with the image had become the most recent channel).

The screenshots were deleted; none are committed.

## Not verified

- A light palette live. The check pins system24; light pictures were made only.
- `check-list-hold.sh` also uses AE with 8% fuzz. Whether its limits are right given what AE measures was not looked into.
