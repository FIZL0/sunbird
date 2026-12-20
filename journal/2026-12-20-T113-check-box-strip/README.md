# T113: the check's message box strip

Result: fixed. The strip is now inside the message box, covers its text and stays out of a DM's profile panel. The box checks pass live in a DM.

## Task

`CHECK_BOX` in scripts/dev-linux/check-lib.sh is the screen strip the message box checks compare. It reached x 998, into a DM's profile panel (from x 969), which changes on its own.

## First session (a11f3b7a, on main)

- Width 606 to 400, so the strip ends at x 792.
- Offline test: scripts/dev-linux/check-box-strip-test.sh.
- Its live check was blocked by Discord's "Build expired" screen. Task B127 fixed that.
- No journal was written in the repo for that session.

## This session

- First live run with that strip, 2026-12-20: `VIMCORD_CHECK_AREAS="dm_ring box" scripts/dev-linux.sh vimcord-check`. Passed, exit 0, in a DM with the profile panel showing (seen in a screenshot).
- The screenshots showed the strip's height was wrong too. It was y 740 to 777 in a window 800 high. The box's inside is y 707 to 762 and its text y 726 to 743, the same in the channel and the DMs looked at.
- So the strip saw only the last rows of the text. It also covered the focus ring (y 764 to 767) and the pane frame (y 772 to 773) below the box.
- Comparing an empty box with one with "abc" typed in NORMAL: 29 pixels differed in the old strip, 779 in y 710 to 759. A key typed into the box in NORMAL could have gone nearly or wholly unseen.

## Change

- `CHECK_BOX` in scripts/dev-linux/check-lib.sh is now `"392,$((CHECK_H - 90)) 400x50"`: y 710 to 759 at 800 high, x 392 to 792.
- The offline test scripts/dev-linux/check-box-strip-test.sh also models the rows now. The strip must cover the text's whole height and nothing above or below the box.
- The test passes with the new strip. It fails with the old height and with the old 606 width. Both were tried in scratch copies.
- Second live run, same command, with the new strip: passed, exit 0, in a DM with the profile panel showing. The box held still in NORMAL, the caret blinked in INSERT, NORMAL's keys left the box unchanged and "def" in INSERT changed it. A screenshot cut to the strip shows the whole typed text and nothing outside the box.

## Not changed

- `check_walk_box_shots` in scripts/dev-linux/check-cursor-walk.sh sets its own copy of the old strip (y 740, 400x38). B126b is working in that area now, so this is filed as a follow-up, C3 (low priority, after B126b).

## Put back

The runs replace vimcord.wasm in the Discord data folder's plugins. The earlier copy was put back. The plugin list and launcher.conf were unchanged. The screenshots and logs were deleted.

## Not verified

- Windows of another height than 800. The strip follows the window's bottom by the same offset, but this was not run live at another height.
- Windows narrower than 1280. The strip's x is fixed, so on a narrow one a DM's profile panel could reach into it.
- Places with a notice instead of the box, such as a channel you cannot write in.
