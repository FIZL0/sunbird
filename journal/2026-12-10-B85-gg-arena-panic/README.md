# B85: Discord Phoenix panics on vimcord's g g walk in the DM list

Result: fixed and reproduced. `g g` now sends its Ups 40 at once every 200 ms (40 batches, 8 s); `G` keeps 8 Downs every 30 ms.
The runtime's wake for sent keys now lands on GPUI's keyboard queue, on that keyboard's own wl_display.
The check `VIMCORD_CHECK_AREAS=list_hold sh scripts/dev-linux.sh vimcord-check` passed 3 times in a row with no panic at load 20-30 (16 cores).

## Reproduced on main's code

A temporary check area (never committed) ran vimcord-check's setup, then 1, Return, 2 and rounds of
walks in the DM list. Each walk waited for vimcord's "walked" log line, as list_hold does.

- Run 0 (load 28-30): 5 rounds of G then g g. No panic; every g g reached the top.
- Run 1 (load 12-14): list_hold's order in rounds (g g, Return on Friends, 2, G, Return on the last DM,
  2, g g, then j). Panic in round 4's g g from the last DM, about 2.7 s into the walk, before its
  "walked" line: "attempted to dereference an ArenaRef after its Arena was cleared" (gpui-pre
  arena.rs:257).
- Run 2 (load 18-19): 31 g g walks starting on Friends, so every Up hit the top row. No panic. So Ups
  at the top row are not the cause: the panic needs Ups that scroll the list up.
- Run 3 (load 23): rounds of G then g g. Panic in round 2's g g.

## Single Up every 30 ms

- Run 4 (load 22): g g sends 1 Up every 30 ms, 480 steps. Three walks, all reached the top and Friends
  opened. Pictures of the list every second: the list stopped changing after about 5 s, so this DM list
  is about 100-160 rows. In one walk the ring stood still mid-list for about 4 s (pictures 4 to 8
  identical, the whole crop), then reached Friends. Discord logged no hang then. Not explained.

## Bursts of 2

- Run 5 (load 13): 2 Ups every 30 ms, 240 steps. Panic on the very first g g (after 1, Return, 2).

## Single Up every 20 ms, and the runtime's hand-over

- Run 6 (load 29): 1 Up every 20 ms, 480 steps, 20 rounds of G then g g. No panic, but from round 3
  on every g g stopped with the list partway up and no ring shown (rounds 1-2 reached Friends).
- Run 7 (load 31): the same, 4 rounds with pictures every 0.25 s: all reached Friends.
- Run 8 (load 29, temporary runtime log of each hand-over of sent keys): during single-Up walks sent keys
  waited up to 4.2 s and went to Discord up to 272 at a time, in one dispatch. No panic.
- Runs 9-10 (main's 8-Up walk, with the log): every hand-over was in a dispatch of one queue, never
  nested. Run 9 (load 6-12): 30 rounds, no panic. Run 10 (load 27-36, 20 busy loops of mine): panic in
  round 7's g g, about 0.9 s into the walk, after a hand-over had returned (Discord's wayland layer
  queues the events and handles them later, so the panic is in Discord's own handling).
- Run 11 (load 31-34, single Up every 20 ms): waits of up to 7 s, during which Discord's thread ran only
  about 5 dispatches through the hooks: the runtime's wake did not wake it.

## The wake

The runtime wakes GPUI's thread for sent keys with a `wl_display.sync` whose callback it destroys at
once, so libwayland drops the answer and no event lands on GPUI's queue.

- First try: the sync made on a wrapper of the display set to GPUI's keyboard queue, the callback kept
  until GPUI's thread takes the keys. Run 12 (load 45): single Ups were handed over with 0 ms waits, then
  Discord aborted: libwayland logged "Proxy and queue point to different wl_displays". Discord holds a
  second Wayland connection, and the runtime's `DISPLAY` was whichever display a hooked dispatch last
  named. So the old wake may also have gone to the wrong connection.
- Fix: `DISPLAY` is now the display of the dispatch GPUI's `wl_keyboard` events came in on. Run 13
  (load 37): no abort; a temporary counter saw 29 hooked dispatches on the other display. Single Ups went
  over at once (0 ms waits), and Discord panicked in round 5's g g with them. So steady Ups 20 ms apart
  panic too once they arrive on time; the earlier single-Up walks were spared by the waits and floods.

## Spaced batches of Ups

- Run 14 (load 37): all 480 Ups of g g at once, in one hand-over. 11 walks, no panic, but each stopped about a screen up: Ups sent together move the ring only through the rows Discord has drawn, so one batch cannot reach Friends.
- Run 15 (load 36): 40 Ups at once every 300 ms, 40 steps. 11 walks, no panic, every round ended with the ring on Friends, and Return opened Friends.
- Run 16 (load 23): 40 Ups at once every 200 ms, 6 walks with pictures every 0.25 s. No panic. The list stopped moving about 2.3 s into each walk, so Friends is reached in about 2.5 s from the bottom of this DM list (about 150 rows). Round 6's wheel check failed because the probe did not wait for that walk's end (the wheel overlapped its last batches); not counted.

## What landed

- `plugins/vimcord/src/dm_list_walk.rs`: `Pace` and `Walk::pace()`. Up: `UP_STEP_ROWS` 40, `UP_STEP_MS` 200, `UP_STEPS` 40. Down keeps `STEP_ROWS` 8, `STEP_MS` 30, `STEPS` 60.
- `plugins/vimcord/src/press.rs`: the walk uses `walk.pace()`; the "walked" log line keeps its form (vimcord-check greps it).
- `crates/runtime-desktop/src/shortcuts.rs`: `queue_wake` makes the `wl_display.sync` on a wrapper of the display set to GPUI's keyboard queue and keeps the callback until GPUI's thread takes the keys (`drop_wakes`, run before the pending flag is read, so a key sent in between keeps its wake). It falls back to the old wake when the keyboard is on the default queue or libwayland lacks the wrapper calls. `DISPLAY` is now set only when a `wl_keyboard` event comes in, from the display of that dispatch (a thread-local `DISPATCH_DISPLAY`).
- Tests: `gg_sends_its_ups_in_batches_with_a_wait_between` (vimcord host tests); the runtime test `sent_keys_reach_gpui_on_x11_then_wayland` now dispatches Mesa's queue on another display before the sends and checks that the wake goes through a wrapper of the keyboard's display, set to GPUI's queue, and that both wake callbacks are destroyed once the keys go. Its stand-in queues became aligned `u64` statics: a `u8` static at an odd address looked like the default queue's name (low bit set).

## Results under load (the task's check)

Full list_hold, with 8 busy loops of mine on top of other slots:

- Final run 1: passed. g g walks ended 5.2-6.2 s after the step's wait; G and g g in the DM list both left the list at its end (wheel moved 0 px).
- Final run 2 (load 22-26): passed.
- Final run 3 (load 20-22): passed.

## What tried and failed

- Bursts of 2 Ups every 30 ms: panic on the first g g.
- 1 Up every 20 ms: no panic while sent keys were starved (run 6, 8), but stopped mid-list from round 3 on in run 6; once the wake fix made them arrive on time, panic in round 5 (run 13).
- All 480 Ups at once: no panic, but never reached Friends.
- First wake fix used the runtime's old `DISPLAY` (the last display any hooked dispatch named): Discord aborted with libwayland's "Proxy and queue point to different wl_displays".

## Not verified

- Why Discord panics: the panic is in Discord's own code (gpui-pre arena.rs:257), with no symbols in its backtrace. What is shown: steady Ups during an upward scroll panic (8 every 30 ms, 2 every 30 ms, 1 every 10 or 20 ms), and batches of Ups with 200-300 ms between never did in 18 probe walks plus 6 in the final runs. The cause inside Discord is not known, so a heavier load or a longer DM list may still hit it.
- Which connection the second wl_display is: a temporary counter saw 29 hooked dispatches on it in one run; not identified.
- Loads above 37: not run (the brief asks 20-40). Final runs were at 20-30.
- A real person holding the Up key in Discord's DM list (40 repeats a second) may hit the same panic without vimcord; not tried, since the check has no physical keyboard and this is Discord's own behaviour.
- The 4 s still list in run 4 round 1 is likely the starved wake (keys waited, then went in one batch), not shown directly.
- X11: the wake change is Wayland only; the X11 path is unchanged and was not run.
- macOS and Windows: not touched (Linux-only code).
- Privacy: all screenshots were looked at as blurred crops locally and deleted; none committed.
- The 8 busy loops of mine end by themselves (40 min timeout); no pid was kept to stop them sooner.
