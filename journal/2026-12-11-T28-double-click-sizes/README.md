# T28 double_click area at sizes other than 1280x800

B76 left one check undone: the double_click area at window sizes other than 1280x800. The area refused
to run at those sizes without a click point set by hand. It now measures where to click from where
Phoenix drew the newest message's row. With that, it passed live at 760, 1000, 1280 and 1600 wide (800
high).

## What I found

- The first live run at 1280x800 failed, before any change. The fixed click point (393, 400) landed on
  a picture and opened the media viewer. The channel sidebar here ends at x 270, not at about 392 as
  when B76 measured it. That also means:
  - The strip check reported "the reply bar shows" falsely, because the viewer covered the strip.
  - The plugin's handler never ran, which the log check caught.
- So the click point does not depend on the window's width. It depends on the channel sidebar's width,
  which the person can drag.

## What I did (`scripts/dev-linux/check-double-click.sh`)

- `check_double_click_measure`, after G:
  - It sends `z b` twice. Each `z b` makes Phoenix log
    `list scroll: align Bottom, row [x, y, w, h] in list [x, y, w, h]` in window pixels (list_scroll.rs).
  - The first line is read before the align scrolled the row (by 40 px at 1280x800), so the second line
    is the one that counts. This mistake made my second run click the gap above the row.
  - It adds the window's offset on the headless screen. `check_double_click_origin` reads it from sway's
    tree: the window rect plus window_rect, which comes to 0,26.
  - The click point is the row's left padding: 8 px in, and 16 px down, or half the row's height for a
    shorter row.
  - It returns 1 when no align line comes, or when the point falls outside the list. The area then fails
    and names `VIMCORD_CHECK_DOUBLE_CLICK_AT`, which still sets the point by hand.
- The reply-bar strip keeps the measured y: `CHECK_H - 124`, which is 676. The list's bottom lies under
  the message box (list bottom 722 on screen, box top about 710), so the bottom does not place the bar.
  The strip's x now comes from the list's left edge plus 8.
- The strip is 64 px wide, down from 400:
  - My third run showed the reply bar, and Escape dropped it, but the Escape step still failed.
  - The cause: the double click also selects a word of the row (its author's name), and that selection
    stays after Escape. The 400 px strip took in the selected name.
  - The first 64 px take in the bar's "Replying to" over the row's avatar column, and no row text.
  - Checked on that run's pictures: the strip before the double click and after Escape had the same
    cksum, and the strip with the bar had a different one.
- The refusal at widths other than 1280 is gone. vimcord-check.sh's help says the area runs at any
  `VIMCORD_CHECK_W`.

## Check (live, headless sway, `VIMCORD_CHECK_AREAS=double_click`)

| Width | Click point | Handler ran | Reply bar shown | Escape dropped it | Result |
|---|---|---|---|---|---|
| 1280 | 280 668 | yes | yes | yes | passed |
| 1000 | 280 668 | yes | yes | yes | passed |
| 1600 | 280 668 | yes | yes | yes | passed |
| 760 | 280 646 | yes | yes | yes | passed |

At 760 wide the row wraps to 92 px high, so the click point moved up to 646. I looked at the picture
after the double click at 1000 and 760: it shows "Replying to (a display name)" above the message box. I deleted
the screenshots afterwards, because they show chats.

## Spec review and what it led to

The review found three problems, all now fixed.

- A click point set by hand (`VIMCORD_CHECK_DOUBLE_CLICK_AT`) skipped the measuring step. So it kept the
  old 400 px strip at x 400, the strip that takes in the selected name.
  - Fix: the area now always measures. The point set by hand only replaces the click point.
  - If measuring fails, the strip falls back to `400,CHECK_H-124 64x26`.
- The failure message named only "no align line". It now names every reason the measuring step gives
  up.
- The in-list test let the click point fall under the message box, which covers the list's bottom.
  - Fix: the point must now be at least 100 px above the window's bottom. The box's top is 90 px above
    it at 800 high.

The review also noted that every run so far was 800 high. So I made the height a setting:

- `check-lib.sh` takes `VIMCORD_CHECK_H` (default 800).
- `CHECK_BOX`'s y now follows the height (`CHECK_H - 60`, still 740 at 800 high). Without that,
  check_box_place would find no message box in a taller window.
- `CHECK_MAIN` and the other fixed places still assume 800, so the other areas do not follow
  `VIMCORD_CHECK_H` yet.

| Run | Measured point | Reply bar strip | Result |
|---|---|---|---|
| 1280x1000 | 280 868 | 280,876 | passed: handler ran, bar shown, gone after Escape |
| 1280x800, `VIMCORD_CHECK_DOUBLE_CLICK_AT="280 668"` | 280 668 | 280,676 | passed |

At 1280x1000 I looked at the picture: the reply bar shows above the box, at the y the check reads.

## Not verified

- A channel sidebar of another width: Discord keeps the width the person dragged it to, and I did not
  change the person's layout. The x the click uses comes from Phoenix's own row bounds, so it follows
  the sidebar. At every size tried, the list started at x 270.
- Heights other than 800 and 1000. That the reply bar sits at `CHECK_H - 124` was seen at those two
  only.
- The fallback strip for a click point set by hand when measuring fails. No run had measuring fail.
