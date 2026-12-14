//! Host tests for [`crate::hold_speed`]: a held j or k speeds up, taps do
//! not (task B94).

use crate::hold_speed::{
   FAST_PRESSES,
   Hold,
   REPEAT_GAP_MS,
   SLOW_PRESSES,
   TOP_SPEED,
};

/// The messages each of `n` presses `every` ms apart moves, from `start`.
fn presses(hold: &mut Hold, start: u64, every: u64, n: u32, down: bool) -> Vec<usize> {
   (0..u64::from(n)).map(|i| hold.press(start + i * every, down)).collect()
}

#[test]
fn a_tap_moves_one_message() {
   let mut hold = Hold::new();
   assert_eq!(hold.press(1_000, true), 1);
   assert_eq!(hold.press(5_000, false), 1);
}

#[test]
fn taps_by_hand_never_speed_up() {
   let mut hold = Hold::new();
   // 10 taps a second, faster than a person taps for long.
   assert!(presses(&mut hold, 0, 100, 50, false).iter().all(|&n| n == 1));
}

#[test]
fn a_quick_burst_of_ten_moves_one_message_per_press() {
   let mut hold = Hold::new();
   // vimcord-check's burst: wtype's 40 ms between keys.
   assert!(presses(&mut hold, 0, 40, SLOW_PRESSES, true).iter().all(|&n| n == 1));
}

#[test]
fn a_held_key_speeds_up_after_its_first_presses() {
   let mut hold = Hold::new();
   let moves = presses(&mut hold, 0, 25, 70, false);
   let slow = usize::try_from(SLOW_PRESSES).unwrap();
   let fast = usize::try_from(FAST_PRESSES).unwrap();
   assert!(moves[..slow].iter().all(|&n| n == 1), "{moves:?}");
   assert!(moves[slow..fast].iter().all(|&n| n == 2), "{moves:?}");
   assert!(moves[fast..].iter().all(|&n| n == TOP_SPEED), "{moves:?}");
}

#[test]
fn a_two_second_hold_at_40_a_second_moves_well_over_60_messages() {
   let mut hold = Hold::new();
   // The first press, then repeats every 25 ms after 250 ms: about 71 in 2 s.
   let mut moved = hold.press(0, false);
   moved += presses(&mut hold, 250, 25, 70, false).iter().sum::<usize>();
   // Even with a quarter of the repeats dropped at the list's edge.
   assert!(moved * 3 / 4 >= 60, "moved {moved}");
}

#[test]
fn letting_go_or_turning_back_starts_slow_again() {
   let mut hold = Hold::new();
   presses(&mut hold, 0, 25, 30, true);
   assert_eq!(hold.speed(), TOP_SPEED);
   // The other way at once: a new run.
   assert_eq!(hold.press(30 * 25, false), 1);
   presses(&mut hold, 1_000, 25, 30, false);
   // A gap longer than a repeat's: let go and pressed again.
   assert_eq!(hold.press(1_000 + 29 * 25 + REPEAT_GAP_MS + 1, false), 1);
}

#[test]
fn the_repeat_delay_does_not_break_a_hold() {
   let mut hold = Hold::new();
   // The first press, then 250 ms until the first repeat: the repeat starts
   // a new run, still slow, and the hold speeds up from there.
   assert_eq!(hold.press(0, true), 1);
   let moves = presses(&mut hold, 250, 25, 30, true);
   assert_eq!(moves[0], 1);
   assert_eq!(*moves.last().unwrap(), TOP_SPEED);
}
