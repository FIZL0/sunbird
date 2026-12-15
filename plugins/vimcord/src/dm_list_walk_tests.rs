//! `G` and `g` `g` in the DM list walk the ring in steps (task B75).

use crate::{
   dm_list_walk::{
      Pace,
      STEP_MS,
      STEP_ROWS,
      STEPS,
      TAIL_MS,
      TAIL_STEPS,
      Rings,
      UP_MAX_MS,
      UP_STEP_MS,
      UP_STEP_ROWS,
      UP_STEPS,
      UP_STILL_MS,
      UP_STILL_STEPS,
      UP_TAIL_MS,
      UP_TAIL_STEPS,
      Walk,
      WalkEnd,
      Watch,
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
      watch:      Some(Watch {
         still_ms:    UP_STILL_MS,
         still_steps: UP_STILL_STEPS,
         max_ms:      UP_MAX_MS,
      }),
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
      watch:      None,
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

/// A walk of `walk` as `press::walked` runs it, with `ring(at)` the row the
/// ring is on `at` ms into the walk (`None`: `ringed-row` failed) and each
/// wait taking `late` ms more than asked: the steps it sent, the ms it took
/// and why it ended.
fn simulate(walk: Walk, late: u32, ring: impl Fn(u32) -> Option<u64>) -> (u32, u32, WalkEnd) {
   let pace = walk.pace();
   let mut rings = Rings::default();
   if pace.watch.is_some() {
      rings.note(ring(0), 0);
   }
   let mut at = 0;
   let mut step = 0;
   loop {
      at += pace.wait_after(step) + late;
      if pace.watch.is_some() {
         rings.note(ring(at), at);
      }
      if let Some(end) = pace.end_after(step, at, &rings) {
         return (step + 1, at, end);
      }
      step += 1;
      assert!(step < 1_000, "the walk never ends");
   }
}

/// A ring that moves up a row every `every` ms from row `from` until it
/// reaches row 0, Friends.
fn climbing(from: u64, every: u32) -> impl Fn(u32) -> Option<u64> {
   move |at| Some(from.saturating_sub(u64::from(at / every)))
}

#[test]
fn gg_ends_soon_after_the_ring_stays_on_friends() {
   // On a machine that is not busy, the ring reaches Friends from the
   // bottom of a DM list of about 150 rows in about 10 batches (2 s): the
   // walk ends about UP_STILL_MS later, not after its 12.5 s of steps.
   let (steps, took, end) = simulate(Walk::Up, 0, climbing(150, 2_000 / 150));
   assert_eq!(end, WalkEnd::Still);
   assert!(took <= 2_000 + UP_STILL_MS + UP_STEP_MS, "{took} ms, {steps} steps");
   assert!(steps < UP_STEPS, "{steps} steps");
}

#[test]
fn gg_keeps_sending_batches_while_the_ring_still_moves() {
   // At a load of 85 to 95 the walk of 12.6 s ended with the ring short of
   // Friends (task B107): a ring Discord still moves 13 s in keeps the walk
   // going past its steps, at the tail's pace, until it stays put.
   let (steps, took, end) = simulate(Walk::Up, 0, climbing(130, 100));
   let up = Walk::Up.pace();
   assert_eq!(end, WalkEnd::Still, "{took} ms");
   assert!(steps > up.all_steps(), "{steps} steps");
   assert!(took >= 13_000 + UP_STILL_MS, "{took} ms");
   // Discord running vimcord's waits late slows the walk, not its end.
   let (_, took, end) = simulate(Walk::Up, 150, climbing(110, 100));
   assert_eq!(end, WalkEnd::Still, "{took} ms");
   assert!(took <= UP_MAX_MS + UP_TAIL_MS + 150, "{took} ms");
}

#[test]
fn gg_ends_in_time_for_vimcord_checks_wait_whatever_the_ring_does() {
   // A ring that never stops moving (a list longer than the walk reaches)
   // ends the walk at UP_MAX_MS. vimcord-check waits about 5 to 7 s under
   // load before its 15 s wait for the walk's end: 15.5 s leaves it room.
   let (_, took, end) = simulate(Walk::Up, 0, |at| Some(u64::from(1_000_000 - at)));
   assert_eq!(end, WalkEnd::Time);
   assert!(took <= UP_MAX_MS + UP_TAIL_MS, "{took} ms");
   assert!(UP_MAX_MS + UP_TAIL_MS <= 15_500);
   // The walk's steps alone end before UP_MAX_MS, for the watch to add to.
   let up = Walk::Up.pace();
   let waits: u32 = (0..up.all_steps()).map(|step| up.wait_after(step)).sum();
   assert!(waits < UP_MAX_MS, "{waits} ms");
}

#[test]
fn gg_walks_all_its_steps_when_the_ring_does_not_move_or_cannot_be_read() {
   let up = Walk::Up.pace();
   let waits: u32 = (0..up.all_steps()).map(|step| up.wait_after(step)).sum();
   // From Friends, Ups move nothing: the walk sends its steps, as before.
   assert_eq!(simulate(Walk::Up, 0, |_| Some(7)), (up.all_steps(), waits, WalkEnd::Steps));
   // ringed-row fails on a Discord build it was not measured on: the same.
   assert_eq!(simulate(Walk::Up, 0, |_| None), (up.all_steps(), waits, WalkEnd::Steps));
   // A walk Discord runs so late it passes UP_MAX_MS ends there.
   let (_, took, end) = simulate(Walk::Up, 400, |_| None);
   assert_eq!(end, WalkEnd::Steps);
   assert!(took <= UP_MAX_MS + UP_TAIL_MS + 400, "{took} ms");
}

#[test]
fn gg_does_not_end_on_one_late_batch_that_left_the_ring() {
   // A busy Discord ran vimcord's wait 2.5 s late: one batch left the ring
   // where it was for longer than UP_STILL_MS, but Discord did not move it
   // because it ran nothing, so the walk goes on until UP_STILL_STEPS
   // batches in a row leave it.
   let mut rings = Rings::default();
   rings.note(Some(100), 0);
   rings.note(Some(90), 200);
   rings.note(Some(90), 2_900);
   let up = Walk::Up.pace();
   assert_eq!(up.end_after(2, 2_900, &rings), None);
   for (step, at) in [(3, 3_100), (4, 3_300)] {
      rings.note(Some(90), at);
      assert_eq!(up.end_after(step, at, &rings), None);
   }
   rings.note(Some(90), 3_500);
   assert_eq!(rings.still, UP_STILL_STEPS);
   assert_eq!(up.end_after(5, 3_500, &rings), Some(WalkEnd::Still));
}

#[test]
fn rings_count_moves_and_skip_failed_reads() {
   let mut rings = Rings::default();
   rings.note(None, 0);
   rings.note(Some(5), 200);
   assert_eq!((rings.moves, rings.still, rings.misses), (0, 0, 1));
   rings.note(Some(4), 400);
   rings.note(None, 600);
   rings.note(Some(4), 800);
   assert_eq!((rings.moves, rings.moved_at, rings.still, rings.misses), (1, 400, 1, 2));
   rings.note(Some(3), 1_000);
   assert_eq!((rings.moves, rings.moved_at, rings.still), (2, 1_000, 0));
}

#[test]
fn big_g_walks_all_its_steps_whatever_the_ring_does() {
   // G's walk has no watch: B107 changed only g g.
   let down = Walk::Down.pace();
   let waits: u32 = (0..down.all_steps()).map(|step| down.wait_after(step)).sum();
   assert_eq!(simulate(Walk::Down, 0, |at| Some(u64::from(at))), (down.all_steps(), waits, WalkEnd::Steps));
}
