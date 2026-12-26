//! `G` and `g` `g` in the DM list walk the ring in steps (task B75).

use crate::{
   dm_list_walk::{
      DOWN_SETTLE_MS,
      DOWN_WATCH,
      Next,
      Pace,
      RingWalk,
      STEP_MS,
      STEP_ROWS,
      STEPS,
      TAIL_MS,
      TAIL_STEPS,
      UP_IDLE_BATCHES,
      UP_MAX_MS,
      UP_SETTLE_MAX_MS,
      UP_SETTLE_MS,
      UP_STEP_MS,
      UP_STEP_ROWS,
      UP_STEPS,
      UP_STILL_BATCHES,
      UP_STILL_MS,
      UP_TAIL_MS,
      UP_TAIL_STEPS,
      UP_WATCH,
      UP_WHEEL_READ_MS,
      UP_WHEEL_STEPS,
      WheelStep,
      FirstRows,
      Walk,
      WalkEnd,
      Watch,
      by_wheel,
      first_row,
      refocus_rounds,
      take_ends,
   },
   keymap::{
      Key,
      LIST_HALF_ROWS,
      Mode,
      Pane,
      Prefix,
      Press,
      list_key,
      step_at,
   },
};

/// What the keymap sends for `key` in the channels pane, after `pending`.
fn sends(pending: Option<Prefix>, key: Key) -> Vec<Press> {
   step_at(Pane::Channels, Mode::Normal, pending, false, false, None, key).sends
}

#[test]
fn big_g_and_gg_in_the_channels_pane_walk_instead_of_end_and_home() {
   // End and Home rang a row Discord had not drawn, and the focus was lost.
   assert_eq!(take_ends(Pane::Channels, sends(None, Key::ShiftG)), (vec![], Some(Walk::Down)));
   assert_eq!(take_ends(Pane::Channels, sends(Some(Prefix::G), Key::G)), (vec![], Some(Walk::Up)));
   // Each step sends ring keys, which go only while the list has the focus.
   for walk in [Walk::Down, Walk::Up] {
      let press = Press { key: walk.key(), ctrl: false, shift: false, alt: false };
      assert!(list_key(&press), "{walk:?}");
   }
}

#[test]
fn other_lists_and_keys_keep_what_they_send() {
   // The servers and members lists scroll to End and Home themselves.
   let end = sends(None, Key::ShiftG);
   assert_eq!(take_ends(Pane::Servers, end.clone()), (end.clone(), None));
   assert_eq!(take_ends(Pane::Members, end.clone()), (end, None));
   // Ctrl-d's Downs move within the rows Discord draws.
   let down = sends(None, Key::CtrlD);
   assert_eq!(down.len(), LIST_HALF_ROWS);
   assert_eq!(take_ends(Pane::Channels, down.clone()), (down, None));
   // Ctrl+End, for the message box, is no ring key: it stays.
   let ctrl_end = vec![Press { key: "End", ctrl: true, shift: false, alt: false }];
   assert_eq!(take_ends(Pane::Channels, ctrl_end.clone()), (ctrl_end, None));
}

#[test]
fn the_channels_pane_rings_a_row_twice_when_the_focus_comes_back() {
   // G after j (the message box has the focus) puts the focus back in the
   // list first: in the channels pane twice, as a first Shift+Tab, Tab now
   // and then rang the pane divider instead of a row (task B82).
   assert_eq!(refocus_rounds(Pane::Channels), 2);
   // The servers and members lists ring a row themselves: one jump.
   assert_eq!(refocus_rounds(Pane::Servers), 1);
   assert_eq!(refocus_rounds(Pane::Members), 1);
}

#[test]
fn g_s_fast_steps_reach_past_a_long_dm_list_in_about_two_seconds() {
   // Rows: more than a DM list shows in a few screens.
   assert!(STEP_ROWS * STEPS as usize >= 400);
   // Time: on a machine that is not busy, the ring is at the end once the
   // fast steps' waits are over: no more than 2 s (sending the keys adds a
   // little). The slower tail after them is for a busy machine (task B89).
   assert!(STEP_MS * STEPS <= 2_000);
   // Each step stays within the rows Discord draws below the ring, as
   // Ctrl-d's do.
   assert!(STEP_ROWS <= LIST_HALF_ROWS);
}

#[test]
fn gg_sends_its_ups_in_batches_with_a_wait_between() {
   // Ups 1 to 8 at a time, 10 to 30 ms apart, made Discord panic while the
   // list scrolled up; Ups that went together, then waited, never did
   // (task B85).
   let up = Walk::Up.pace();
   assert!(up.ms >= 200, "{up:?}");
   // A batch moves the ring through the rows Discord draws above it (about
   // 15 in the DM list), so it holds more Ups than those.
   assert!(up.rows >= 2 * LIST_HALF_ROWS, "{up:?}");
   // Rows: at 15 a batch, past a DM list longer than G's walk reaches.
   assert!(up.all_steps() as usize * 15 >= STEP_ROWS * STEPS as usize, "{up:?}");
   // On a machine that is not busy, the ring reaches Friends from the
   // bottom of a DM list of about 150 rows (about 10 batches) within the
   // batches before the tail, with room for a list twice as long.
   assert!(up.steps as usize * 15 >= 150 * 2, "{up:?}");
   // G's Downs, which never made Discord panic, keep their fast steps.
   let down = Walk::Down.pace();
   assert_eq!((down.rows, down.ms, down.steps), (STEP_ROWS, STEP_MS, STEPS));
}

#[test]
fn gg_keeps_sending_batches_slower_after_its_first_ones() {
   // At system loads of 40 to 120, 40 batches 200 ms apart ended with the
   // ring short of Friends (task B98): slower batches follow fewer fast ones,
   // as G's tail. The batches stay 40: the time between them counts.
   let up = Walk::Up.pace();
   assert_eq!(up, Pace {
      rows:       UP_STEP_ROWS,
      ms:         UP_STEP_MS,
      steps:      UP_STEPS,
      tail_steps: UP_TAIL_STEPS,
      tail_ms:    UP_TAIL_MS,
      watch:      Some(UP_WATCH),
   });
   assert!(UP_TAIL_STEPS > 0);
   assert_eq!(up.all_steps(), UP_STEPS + UP_TAIL_STEPS);
   // The first batches wait UP_STEP_MS, the tail's UP_TAIL_MS: longer, for
   // a frame or two under load.
   assert_eq!(up.wait_after(0), UP_STEP_MS);
   assert_eq!(up.wait_after(UP_STEPS - 1), UP_STEP_MS);
   assert_eq!(up.wait_after(UP_STEPS), UP_TAIL_MS);
   assert_eq!(up.wait_after(up.all_steps() - 1), UP_TAIL_MS);
   assert!(UP_TAIL_MS > UP_STEP_MS);
   // The tail waits at least as long, in all, as the first batches: the
   // walk gives a busy Discord more time than the 8 s that fell short.
   assert!(UP_TAIL_MS * UP_TAIL_STEPS >= UP_STEP_MS * UP_STEPS);
   let waits: u32 = (0..up.all_steps()).map(|step| up.wait_after(step)).sum();
   assert!(waits > 8_000, "{waits} ms");
   // Left alone, the whole walk ends within vimcord-check's 15 s wait for
   // its log line (at a load of about 55 it ended 8.6 to 9.4 s into it).
   assert!(waits <= 12_500, "{waits} ms");
}

#[test]
fn big_g_keeps_stepping_slower_after_its_fast_steps() {
   // At a load of about 45 the 60 fast steps ran out before Discord drew
   // the rows below the ring (task B89): slower steps follow them.
   let down = Walk::Down.pace();
   assert_eq!(down, Pace {
      rows:       STEP_ROWS,
      ms:         STEP_MS,
      steps:      STEPS,
      tail_steps: TAIL_STEPS,
      tail_ms:    TAIL_MS,
      watch:      Some(DOWN_WATCH),
   });
   assert_eq!(down.all_steps(), STEPS + TAIL_STEPS);
   // The fast steps wait STEP_MS, the tail's TAIL_MS: room for a frame.
   assert_eq!(down.wait_after(0), STEP_MS);
   assert_eq!(down.wait_after(STEPS - 1), STEP_MS);
   assert_eq!(down.wait_after(STEPS), TAIL_MS);
   assert_eq!(down.wait_after(down.all_steps() - 1), TAIL_MS);
   assert!(TAIL_MS > STEP_MS);
   // Left alone, the whole walk ends within vimcord-check's 15 s wait for
   // its log line, and within about 6 s for a person.
   let waits: u32 = (0..down.all_steps()).map(|step| down.wait_after(step)).sum();
   assert!(waits <= 6_000, "{waits} ms");
}

/// A Discord for [`RingWalk`]: the ring on row `row` (0 is Friends), each
/// batch handled `frame` ms after it went (a frame under load) and moving
/// the ring `step` rows (g g's 40 Ups: the 15 rows drawn above it; G's 8
/// Downs: 8), unless `dropped(batch)`.
struct Discord<F: Fn(u32) -> bool> {
   row:     u64,
   frame:   u32,
   dropped: F,
   /// Each batch: when it went, and when Discord handled it.
   batches: Vec<(u32, u32)>,
   /// Rows each batch moves the ring.
   step:    u64,
}

impl<F: Fn(u32) -> bool> Discord<F> {
   /// The ring's row `at` ms in.
   fn ring(&self, at: u32) -> u64 {
      let moved = self
         .batches
         .iter()
         .enumerate()
         .filter(|&(batch, &(_, handled))| handled <= at && !(self.dropped)(batch as u32))
         .count() as u64;
      self.row.saturating_sub(moved * self.step)
   }
}

/// What `press::walked` does for `g` `g` against `discord`: the batches it
/// sent, the ms it took, why it ended and the ring's row then.
fn walk_on<F: Fn(u32) -> bool>(discord: &mut Discord<F>) -> (u32, u32, WalkEnd, u64) {
   walk_with(discord, UP_WATCH)
}

/// [`walk_on`], paced on `watch`.
fn walk_with<F: Fn(u32) -> bool>(discord: &mut Discord<F>, watch: Watch) -> (u32, u32, WalkEnd, u64) {
   let mut walk = RingWalk::new(watch, discord.ring(0));
   let mut at = 0;
   loop {
      discord.batches.push((at, at + discord.frame));
      walk.sent(at);
      loop {
         match walk.next(Some(discord.ring(at)), at) {
            Next::Send => break,
            Next::Wait(ms) => at += ms,
            Next::End(end) => return (walk.batches, at, end, discord.ring(at)),
         }
      }
      assert!(walk.batches < 1_000, "the walk never ends");
   }
}

#[test]
fn gg_ends_soon_after_the_ring_stays_on_friends() {
   // On a machine that is not busy (a frame in 16 ms), the ring reaches
   // Friends from the bottom of a DM list of about 150 rows in 10 batches:
   // the walk ends two still batches later, in about 5 s, not after its
   // 12.5 s of fixed steps.
   let mut discord = Discord { row: 150, frame: 16, dropped: |_| false, batches: vec![], step: 15 };
   let (batches, took, end, row) = walk_on(&mut discord);
   assert_eq!((end, row), (WalkEnd::Still, 0));
   assert_eq!(batches, 10 + UP_STILL_BATCHES);
   assert!(took <= 10 * (UP_POLL + UP_SETTLE_MS) + UP_STILL_BATCHES * UP_STILL_MS, "{took} ms");
   assert!(took <= 6_000, "{took} ms");
}

#[test]
fn gg_sends_no_batch_before_discord_handled_the_last_one() {
   // At a load of 85 to 95 Discord drew a frame every 300 to 580 ms, and
   // batches 200 ms apart came two to a frame: the walk fell short of
   // Friends, and Discord panicked in it (task B107). Paced on the ring, a
   // batch goes only once the last one moved the ring and Discord had as
   // long again to draw the rows above.
   for frame in [300, 450, 580] {
      let mut discord = Discord { row: 150, frame, dropped: |_| false, batches: vec![], step: 15 };
      let (_, took, end, row) = walk_on(&mut discord);
      // On Friends; at 580 ms frames the time may end the still batches.
      assert_eq!(row, 0, "frame {frame} ms: {end:?}");
      assert!(end == WalkEnd::Still || (frame == 580 && end == WalkEnd::Time), "frame {frame} ms: {end:?}");
      // Each batch that moved the ring (not the still ones on Friends).
      for pair in discord.batches.windows(2) {
         let ((_, handled), (next, _)) = (pair[0], pair[1]);
         if discord.ring(handled - 1) != discord.ring(handled) {
            assert!(next >= handled + frame.min(UP_SETTLE_MAX_MS) - UP_POLL, "frame {frame} ms: {pair:?}");
         }
      }
      // And it still ends in time for vimcord-check's wait.
      assert!(took <= UP_MAX_MS, "frame {frame} ms: {took} ms");
   }
}

/// How late a read of the ring can see a move: one poll.
const UP_POLL: u32 = super::dm_list_walk::UP_POLL_MS;

#[test]
fn gg_goes_on_past_batches_a_busy_discord_dropped() {
   // Discord dropped Ups when it was this busy: a dropped batch moves
   // nothing, and the next one goes after UP_STILL_MS. Two dropped batches
   // in a row do not end the walk.
   let mut discord = Discord { row: 90, frame: 300, dropped: |batch| batch % 5 == 1 || batch % 5 == 2, batches: vec![], step: 15 };
   let (_, took, end, row) = walk_on(&mut discord);
   assert_eq!((end, row), (WalkEnd::Still, 0), "{took} ms");
   // The first four batches dropped: the walk has not seen the ring move
   // yet, and waits for UP_IDLE_BATCHES before it gives up.
   let mut discord = Discord { row: 60, frame: 300, dropped: |batch| batch < 4, batches: vec![], step: 15 };
   let (_, took, end, row) = walk_on(&mut discord);
   assert_eq!((end, row), (WalkEnd::Still, 0), "{took} ms");
}

#[test]
fn gg_goes_on_while_the_ring_cannot_be_read() {
   // ringed-row failed partway through a walk (Discord freed the ring's
   // page): batches whose reads failed are not known to have moved nothing,
   // so they do not end the walk as one on Friends; the time does.
   let mut walk = RingWalk::new(UP_WATCH, 100);
   let mut at = 0;
   let end = loop {
      walk.sent(at);
      match walk.next(None, at) {
         Next::Wait(ms) => at += ms,
         other => panic!("{other:?}"),
      }
      let next = loop {
         match walk.next(None, at) {
            Next::Wait(ms) => at += ms,
            next => break next,
         }
      };
      if let Next::End(end) = next {
         break end;
      }
   };
   assert_eq!(end, WalkEnd::Time);
   assert!(walk.misses > 0);
}

#[test]
fn gg_ends_in_time_for_vimcord_checks_wait_whatever_discord_does() {
   // vimcord-check's step takes about 5 to 7 s under load before its 15 s
   // wait for the walk's end starts: a walk of up to 16 s leaves it room.
   // A list longer than the walk reaches in UP_MAX_MS ends it there.
   let mut discord = Discord { row: 100_000, frame: 500, dropped: |_| false, batches: vec![], step: 15 };
   let (_, took, end, _) = walk_on(&mut discord);
   assert_eq!(end, WalkEnd::Time);
   assert!(took <= 16_000, "{took} ms");
   // From Friends, Ups move nothing: UP_IDLE_BATCHES batches, and the end.
   let mut discord = Discord { row: 0, frame: 16, dropped: |_| false, batches: vec![], step: 15 };
   let (batches, took, end, _) = walk_on(&mut discord);
   assert_eq!((batches, end), (UP_IDLE_BATCHES, WalkEnd::Still));
   assert!(took <= UP_IDLE_BATCHES * UP_STILL_MS + UP_POLL, "{took} ms");
}

#[test]
fn a_ring_walk_waits_as_long_as_the_ring_took_to_move_within_bounds() {
   let mut walk = RingWalk::new(UP_WATCH, 100);
   walk.sent(0);
   assert_eq!(walk.next(Some(100), 0), Next::Wait(UP_POLL));
   // Moved fast: the shortest wait, which never made Discord panic (B85).
   assert_eq!(walk.next(Some(85), 50), Next::Wait(UP_SETTLE_MS));
   assert_eq!(walk.next(Some(85), 250), Next::Send);
   // Moved in 700 ms: 700 ms more.
   walk.sent(250);
   assert_eq!(walk.next(Some(70), 950), Next::Wait(700));
   assert_eq!(walk.next(Some(70), 1_650), Next::Send);
   // Moved in 1.4 s: no more than UP_SETTLE_MAX_MS.
   walk.sent(1_650);
   assert_eq!(walk.next(Some(55), 3_050), Next::Wait(UP_SETTLE_MAX_MS));
   assert_eq!((walk.moves, walk.batches, walk.slowest), (3, 3, 1_400));
   // A read that failed counts, and is waited past like a ring that stayed.
   walk.next(Some(55), 4_050);
   walk.sent(4_050);
   assert_eq!(walk.next(None, 4_100), Next::Wait(UP_POLL));
   assert_eq!(walk.misses, 1);
   // A batch that moved nothing in UP_STILL_MS: the next goes, and the
   // third in a row ends the walk.
   let mut at = 4_050 + UP_STILL_MS;
   assert_eq!(walk.next(Some(55), at), Next::Send);
   walk.sent(at);
   at += UP_STILL_MS;
   assert_eq!(walk.next(Some(55), at), Next::Send);
   walk.sent(at);
   at += UP_STILL_MS;
   assert_eq!(walk.next(Some(55), at), Next::End(WalkEnd::Still));
}

#[test]
fn a_ring_walk_counts_a_move_from_where_the_ring_was_when_the_batch_went() {
   // Discord handled a batch over two frames: the ring moved again during
   // the wait after its first move. The next batch's move is one from where
   // the ring was when it went, not the one before (fix5's live run sent
   // every batch 200 ms after the last, as each counted as moved at once).
   let mut walk = RingWalk::new(UP_WATCH, 100);
   walk.sent(0);
   assert_eq!(walk.next(Some(90), 400), Next::Wait(400));
   assert_eq!(walk.next(Some(85), 800), Next::Send);
   walk.sent(800);
   assert_eq!(walk.next(Some(85), 800), Next::Wait(UP_POLL));
   assert_eq!(walk.next(Some(85), 1_100), Next::Wait(UP_POLL));
   assert_eq!(walk.next(Some(70), 1_200), Next::Wait(400));
}

#[test]
fn big_g_and_gg_both_pace_on_the_ring() {
   // G's fixed 100 steps fell short of the last DM at a load of 85 to 95
   // (task B116): it paces on the ring as g g does (B107), with its own
   // batches and waits.
   assert_eq!(Walk::Down.pace().watch, Some(DOWN_WATCH));
   assert_eq!(Walk::Up.pace().watch, Some(UP_WATCH));
}

/// What `press::walked` does for `G` against `discord`, whose row counts
/// the rows left below the ring (0 is the last DM): as [`walk_on`], paced
/// on [`DOWN_WATCH`].
fn walk_down<F: Fn(u32) -> bool>(discord: &mut Discord<F>) -> (u32, u32, WalkEnd, u64) {
   walk_with(discord, DOWN_WATCH)
}

/// Rows one of `G`'s batches moves the ring at most: its 8 Downs.
const G_STEP: u64 = STEP_ROWS as u64;

#[test]
fn big_g_reaches_the_last_dm_when_discord_draws_a_frame_every_300_to_580_ms() {
   // At a load of 85 to 95 Discord drew a frame every 150 to 870 ms, and
   // G's fixed 100 steps in 5.8 s gave it too few frames: the walk ended a
   // screen short of the last DM (B107, and B116's run on main at load 94).
   // Paced on the ring, each batch goes once the last one moved the ring, so
   // the walk takes as many frames as the list needs, and ends once the
   // ring stays on the last DM.
   for frame in [16, 300, 450, 580] {
      let mut discord = Discord { row: 150, frame, dropped: |_| false, batches: vec![], step: G_STEP };
      let (_, took, end, row) = walk_down(&mut discord);
      // On the last DM; at 580 ms frames the time may end the still batches.
      assert_eq!(row, 0, "frame {frame} ms: {end:?} in {took} ms");
      assert!(end == WalkEnd::Still || (frame == 580 && end == WalkEnd::Time), "frame {frame} ms: {end:?}");
      // In time for vimcord-check's 15 s wait for the walk's end.
      assert!(took <= UP_MAX_MS, "frame {frame} ms: {took} ms");
      // A batch that moved the ring is followed within a read and G's short
      // wait, not g g's wait as long again (fix2 ran out of time with it).
      for pair in discord.batches.windows(2) {
         let ((_, handled), (next, _)) = (pair[0], pair[1]);
         if discord.ring(handled - 1) != discord.ring(handled) {
            assert!(next <= handled + UP_POLL + DOWN_SETTLE_MS, "frame {frame} ms: {pair:?}");
         }
      }
   }
}

#[test]
fn big_g_stops_at_its_time_when_every_frame_takes_870_ms() {
   // The walk's limit: when every frame takes as long as the slowest seen
   // at load 85 to 95, 150 rows take longer than the 15 s vimcord-check
   // waits, and the walk ends there, short. Live, most frames were faster
   // (40 to 50 moves in 10.6 to 13.4 s, B116's runs fix5 to fix8).
   let mut discord = Discord { row: 150, frame: 870, dropped: |_| false, batches: vec![], step: G_STEP };
   let (_, took, end, row) = walk_down(&mut discord);
   assert_eq!(end, WalkEnd::Time, "{took} ms, row {row}");
   assert!(row > 0 && took <= UP_MAX_MS + UP_POLL, "{took} ms, row {row}");
}

#[test]
fn big_g_ends_about_as_soon_as_before_when_discord_is_not_busy() {
   // A frame in 16 ms: 19 batches of 8 rows each, then the still batches on
   // the last DM; no longer than G's fixed walk (5.8 s).
   let mut discord = Discord { row: 150, frame: 16, dropped: |_| false, batches: vec![], step: G_STEP };
   let (batches, took, end, row) = walk_down(&mut discord);
   assert_eq!((end, row), (WalkEnd::Still, 0));
   assert_eq!(batches, 19 + UP_STILL_BATCHES);
   let fixed: u32 = (0..Walk::Down.pace().all_steps()).map(|step| Walk::Down.pace().wait_after(step)).sum();
   assert!(took <= fixed, "{took} ms, fixed {fixed} ms");
   // Its waits after a move are G's shorter ones, not g g's.
   assert!(DOWN_SETTLE_MS < UP_SETTLE_MS);
   let with_ups_waits = walk_with(&mut Discord { row: 150, frame: 16, dropped: |_| false, batches: vec![], step: G_STEP }, UP_WATCH);
   assert!(took < with_ups_waits.1, "{took} ms, with g g's waits {} ms", with_ups_waits.1);
}

#[test]
fn big_g_goes_on_past_batches_a_busy_discord_dropped() {
   // Two batches dropped in a row do not end the walk short.
   let mut discord = Discord { row: 150, frame: 300, dropped: |batch| batch == 3 || batch == 4, batches: vec![], step: G_STEP };
   let (_, took, end, row) = walk_down(&mut discord);
   assert_eq!(row, 0, "{end:?} in {took} ms");
}

#[test]
fn g_g_goes_by_the_wheel_and_g_by_downs() {
   // g g's Ups made Discord panic once a batch ended with the ring above
   // the view (B115); G's Downs never did.
   assert!(by_wheel(Walk::Up));
   assert!(!by_wheel(Walk::Down));
}

#[test]
fn g_g_by_the_wheel_rings_the_first_row_after_a_slow_frame() {
   // The Home runs the wheel; the first row is rung after a frame as slow
   // as the 930 ms seen at load 37, and all ends within vimcord-check's
   // 15 s wait for the walk's end.
   assert_eq!(UP_WHEEL_STEPS[0], (0, WheelStep::Key("Home")));
   assert!(UP_WHEEL_STEPS.windows(2).all(|pair| pair[0].0 < pair[1].0));
   let ring = UP_WHEEL_STEPS.iter().find(|(_, step)| *step == WheelStep::RingFirst).map(|(at, _)| *at);
   assert!(ring >= Some(930), "{ring:?}");
   assert!(UP_WHEEL_STEPS[UP_WHEEL_STEPS.len() - 1].0 + UP_WHEEL_READ_MS < UP_MAX_MS);
}

#[test]
fn g_g_by_the_wheel_draws_the_ring_with_a_down_then_an_up() {
   // The ring put on the first row draws at the list's next update: a Down
   // steps to the second row, and the Up back to the first. No Up before
   // the Down, which would step from the first row to nothing.
   let after: Vec<WheelStep> = UP_WHEEL_STEPS.iter().map(|(_, step)| *step).skip_while(|step| *step != WheelStep::RingFirst).collect();
   // The last Up moves nothing from the first row, and leaves any other: a
   // learned key that is not the first row's any more is told (B185).
   assert_eq!(after, [WheelStep::RingFirst, WheelStep::Key("Down"), WheelStep::Key("Up"), WheelStep::Key("Up")]);
}

#[test]
fn first_rows_are_kept_per_list() {
   let mut rows = FirstRows::default();
   assert_eq!(rows.get(None), None);
   rows.learn(None, 7);
   rows.learn(Some("A server".to_owned()), 9);
   assert_eq!(rows.get(None), Some(7));
   assert_eq!(rows.get(Some("A server")), Some(9));
   assert_eq!(rows.get(Some("Another")), None);
   // A list's row learned again replaces the old one.
   rows.learn(None, 8);
   assert_eq!(rows.get(None), Some(8));
   rows.forget(None);
   assert_eq!(rows.get(None), None);
   assert_eq!(rows.get(Some("A server")), Some(9));
}

/// What [`first_row`] says of the list `rows` with the ring on row `at` once
/// `g` `g`'s Ups went: read there, after a Down, an Up and one more Up.
fn proven(rows: &[u64], at: usize) -> Option<u64> {
   let below = (at + 1).min(rows.len() - 1);
   let back = below.saturating_sub(1);
   let still = back.saturating_sub(1);
   first_row(Some(rows[at]), Some(rows[below]), Some(rows[back]), Some(rows[still]))
}

#[test]
fn only_the_first_row_is_learned() {
   let rows = [0x28, 0x29, 0x2a, 0x2b];
   assert_eq!(proven(&rows, 0), Some(0x28));
   // The Ups stopped short, as when a busy Discord dropped some: a Down and
   // an Up come back to these rows too, and the last Up leaves them.
   for at in 1..rows.len() {
      assert_eq!(proven(&rows, at), None, "row {at}");
   }
}

#[test]
fn a_ring_that_cannot_be_told_is_not_learned() {
   // Beside the list, on its search button: Down and Up move nothing. B115
   // read that button's key as the first row's, right after the focus jump.
   let button = Some(0x76);
   assert_eq!(first_row(button, button, button, button), None);
   // Read before Discord took the Ups: the Up does not come back to it.
   assert_eq!(first_row(button, Some(0x29), Some(0x28), Some(0x28)), None);
   // The ring could not be read.
   assert_eq!(first_row(None, Some(0x29), None, None), None);
   assert_eq!(first_row(Some(0x28), None, Some(0x28), Some(0x28)), None);
}
