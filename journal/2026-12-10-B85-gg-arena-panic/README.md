# B85: Discord Phoenix panics on vimcord's g g walk in the DM list

(work in progress)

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
