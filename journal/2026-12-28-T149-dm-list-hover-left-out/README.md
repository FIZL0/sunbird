# T149: a hover look left under the wheel's pointer is not a scroll of the DM list

Fixed on 2026-12-28 on this branch (task/T149), in `scripts/dev-linux/check-list-hold.sh` (`git diff main...HEAD`), with a host test in `scripts/dev-linux/check-dm-hover-test.sh`. Found by B115's fixC run.

## Why it failed

B115's fixC run failed at `g g in the DM list` with 8476 pixels counted as scrolled, while the list was at its top. Only the hover look on the row under the check's own pointer differed.

`check_dm_list_hover_gone` stopped as soon as two pictures 0.5 s apart were alike. A hover that stays gives that too. With an animated nameplate the pictures were never alike, so the check ran out its 3 s. Neither case meant the hover had gone.

## The fix

- `check_dm_list_hover_gone` now waits until the list looks as it did before the wheel (`$1-b.png`), but for what changes by itself (`$1-self.png`), 3 s at most. It moves the pointer again on each try, in case Discord missed that it left.
- If 1000 pixels or more still differ, `check_dm_list_leave_row` leaves out the row under the pointer (68 px either way of 590, the row's band with the padding slack) and counts the rest. The count is printed with the total.
- A real scroll moves every row, so it still fails.
- Host test: `scripts/dev-linux/check-dm-hover-test.sh`, 9 cases: a hover that goes, one that stays, one that moves; padding shifts with and without a hover; real scrolls of 44 and 150 px, with and without a hover. On the old code 4 of the 9 fail, the hover cases, with the reported message. On the new code all pass.

## Live

The same 5 final `list_hold` runs as T150 (3 wheel notches each time): the wheel scrolled the DM list no further after `G`, after `g g`, and after the holds' `G`, in all 5. The scroll was 0 to 180 pixels. The 6 earlier runs also showed no scroll, at loads up to about 37.

The screenshots were deleted; none are committed.

## Not verified

- A hover look that really stays never came up live. The leave-out line was only seen in the host test.
- Loads of 85 and up.
