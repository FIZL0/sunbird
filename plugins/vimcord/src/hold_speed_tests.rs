//! Host tests for [`crate::hold_speed`]: a held j or k speeds up, taps do
//! not (task B94), and a busy machine's late repeats keep it going (B189).

use crate::hold_speed::{
   FAST_PRESSES,
   Hold,
   MOST_CAUGHT_UP,
   REPEAT_MS,
   SLOW_PRESSES,
   TOP_SPEED,
};

/// The messages each of `n` key repeats `every` ms apart moves, from `start`.
fn repeats(hold: &mut Hold, start: u64, every: u64, n: u32, down: bool) -> Vec<usize> {
   (0..u64::from(n)).map(|i| hold.press(start + i * every, down, true)).collect()
}

/// A key pressed at 0 ms and held through `n` repeats 25 ms apart, from
/// 250 ms.
fn held(n: u32, down: bool) -> (Hold, Vec<usize>) {
   let mut hold = Hold::new();
   let mut moves = vec![hold.press(0, down, false)];
   moves.extend(repeats(&mut hold, 250, 25, n, down));
   (hold, moves)
}

#[test]
fn taps_move_one_message_however_quick() {
   for every in [0, 20, 40, 100, 150, 5_000] {
      let mut hold = Hold::new();
      for i in 0..50 {
         assert_eq!(hold.press(i * every, false, false), 1, "{every} ms apart");
         assert!(!hold.repeating());
      }
   }
}

#[test]
fn a_held_key_speeds_up_after_its_first_presses() {
   let (hold, moves) = held(70, false);
   let slow = usize::try_from(SLOW_PRESSES).unwrap();
   let fast = usize::try_from(FAST_PRESSES).unwrap();
   assert!(hold.repeating());
   assert!(moves[..slow].iter().all(|&n| n == 1), "{moves:?}");
   assert!(moves[slow..fast].iter().all(|&n| n == 2), "{moves:?}");
   assert!(moves[fast..].iter().all(|&n| n == TOP_SPEED), "{moves:?}");
   // Even with a quarter of the repeats dropped at the list's edge.
   let moved: usize = moves.iter().sum();
   assert!(moved * 3 / 4 >= 60, "moved {moved}");
}

#[test]
fn a_tap_or_turning_back_starts_slow_again() {
   let (mut hold, _) = held(30, true);
   // Right after letting go: a tap moves one, with no catching up.
   assert_eq!(hold.press(1_100, true, false), 1);
   assert!(!hold.repeating());
   let (mut hold, _) = held(30, true);
   assert_eq!(hold.press(1_000, false, true), 1);
}

#[test]
fn a_held_key_keeps_its_speed_however_late_a_repeat_comes() {
   // Seen with Discord on two busy cores: 206 ms (B101a), 371 ms (B189).
   for late in [107, 206, 371, 2_000] {
      let (mut hold, _) = held(30, false);
      let last = 250 + 29 * 25;
      // The 31 presses so far, 25 ms apart, are ahead of one every 40 ms.
      let due = (29 * 25 + late) / REPEAT_MS + 2;
      let counts = usize::try_from(due.saturating_sub(31).clamp(1, 4)).unwrap();
      assert_eq!(hold.press(last + late, false, true), counts * TOP_SPEED, "{late} ms late");
      assert!(hold.repeating());
      // Those that come with it, in a bunch, move their own share only.
      assert_eq!(repeats(&mut hold, last + late, 0, 3, false), vec![TOP_SPEED; 3]);
   }
}

#[test]
fn a_late_repeat_counts_for_those_that_never_came_up_to_a_few() {
   // A repeat every 100 ms, four of ten of a held key's.
   let mut hold = Hold::new();
   let mut moved = hold.press(0, false, false);
   let moves = repeats(&mut hold, 250, 100, 18, false);
   moved += moves.iter().sum::<usize>();
   assert!(moved >= 70, "moved {moved}: {moves:?}");
   let most = usize::try_from(MOST_CAUGHT_UP).unwrap() * TOP_SPEED;
   assert_eq!(hold.press(60_000, false, true), most);
}
