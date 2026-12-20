# B126b: a held j or k keeps up with the key repeats

Result: fixed on the installed Linux build (2.0.100825). Of 72 key repeats, 69 to 71 now move the cursor (57 and 59 before), and the longest pause is 66 ms. The cursor_walk check passes five runs in a row. It fails on main's code, as B126a showed.

## Why earlier fixes missed it

- B72, B94 and B101a counted messages or allowed lost repeats.
- B126a's check counts moves per repeat, so it caught this.

## Before the fix (main's code)

The check ran with main's code and temporary trace lines, on 2026-12-20, at load about 9. It failed both holds.

- "held k: 72 key repeats due, 57 moves, longest gap between moves 148 ms"
- "held j: 72 key repeats due, 59 moves, longest gap between moves 214 ms"
- No cursor bar was shown after the held k.

## Causes, from the trace

1. Host: Discord builds rows far above the screen once, to measure them, often four at a time. The host took them for the rows on screen. The cursor jumped to a message off screen, and the next repeats waited.
2. Host: after a nudge, the new rows are built before the old ones. The two parts were taken as two frames, so the cursor's row was missing. Showing the cursor from vimcord's thread also cut a frame in half.
3. vimcord: a sped-up key went 3 rows straight to the edge row. It then had nothing to move until the next nudge drew.
4. vimcord: a wait for 3 rows waited its full 60 ms, although 1 or 2 rows were already drawn.
5. vimcord: a nudge of a fifth of a page was less than one tall row.

## What changed

- `crates/runtime-desktop/src/nudge_rows.rs`: new. A row joins the rows on screen once it is built twice within 100 ms, in a frame that reaches a row on screen. It is used only after scrolls of at most 0.8 page. Larger jumps keep the old rules.
- `crates/runtime-desktop/src/message_cursor.rs` and `crates/runtime-desktop/src/list_scroll.rs`: call it. `crates/runtime-desktop/src/lib.rs` declares it.
- `plugins/vimcord/src/cursor_steps.rs`: new pure functions `pace`, `margin`, `reach`, `stitch`, `needs_more` and `at_edge`. `drew` and `landing` now take what is drawn.
- `plugins/vimcord/src/cursor.rs`: uses them. It waits 40 ms between nudges ahead. 120 ms after a held key's last press it scrolls the list back, up to three times, if the cursor's row is off screen; the cursor stays on its message.
- `shortcuts.rs` needed no change, as B126a said.
- One B112 test expectation changed. A wait of 3 rows now lands short of the edge row.

## After the fix (final code)

Five runs in a row all passed, at load 0.7 to 1.1. Each line gives moves of 72 due, and the longest gap.

- Run 1: k 70 moves, 66 ms. j 71 moves, 52 ms.
- Run 2: k 70 moves, 58 ms. j 70 moves, 55 ms.
- Run 3: k 69 moves, 58 ms. j 71 moves, 53 ms.
- Run 4: k 69 moves, 58 ms. j 71 moves, 49 ms.
- Run 5: k 70 moves, 58 ms. j 71 moves, 50 ms.

In every hold there were 0 moves after release. The bar was on screen during and after each hold.

The 20 single presses each way kept their order, and none was skipped.

A fast burst of 10 separate taps moved 10 up and 10 back, in order. In earlier runs, and on main, one or two taps of a burst were sometimes lost.

The "scroll cursor_keys" areas passed once on the final code.

Host tests: 186 vimcord and 168 phoenix-runtime-desktop tests pass.

Trade-off: a held key now moves about 98 to 105 messages in 2 s, instead of 124 to 132 on main. It slows near the edge.

## Tried and failed

Each was measured live.

- Dropping gone rows only after 40 ms made vimcord count 11 rows for a screen of 3 tall ones. It scrolled the cursor off, and the k gap was 206 ms.
- Dropping them by frame order, but waiting for a cursor row just off screen, gave j gaps of 207 ms.
- With repeats fixed, a nudge on every repeat scrolled the cursor off. Two of three runs failed on the missing bar only.
- Waiting 40 ms between nudges fixed the bar. It still left 106 ms gaps at tall rows, until the nudge was made half a page, up to 0.8 page from the edge row.
- A probe that took bar shots every 16 ms, on the version just before the last change, found no bar in 1 to 2 of 60 shots per hold. The probe was removed.

## Found on the way

- The spec review found two faults in the first version, both fixed. The host could put the nudge's last frame back over another channel's rows (unit test added). A single j landing on the edge row could skip the scroll that shows the whole row.
- With the second one fixed, the slow walk failed three runs in a row: k onto a very tall message, then j, j went down and up again. The rows on screen had not changed, so vimcord took the k's nudge from 560 ms before for one still on its way. A nudge now counts as on its way for 250 ms at most, and only for its own direction.
- After that, one run of three had no bar on screen after a held k. Rows are counted, not measured, so a hold's last nudge can still take the cursor just off screen. That is why the list scrolls back.

## Not verified

- The before run was at load about 9, and the after runs were at about 1. B126a's before runs failed at load about 4. The final code was not measured under heavy load. An earlier version of the fix passed the repeat counts at load 3 to 4.4.
- Discord 2.0.1, macOS, Windows and arm64.
- The person's own keyboard and session. Headless sway was used, at the same repeat rate and delay.
- Reaching the oldest loaded message (B111).

## Put back

The vimcord.wasm in the Discord data folder was restored to the copy from before the runs. The trace lines and the probe were removed. The screenshots and logs were deleted.
