//! Host tests for [`crate::fresh_rows`]: right after another channel opens,
//! the rows on screen are the last channel's until the list draws it, and
//! its first rows may still jump (task B182).

use crate::fresh_rows::{
   FOREIGN_MS,
   Fresh,
   OLD_MS,
   STILL_MS,
   Seen,
};

const A: Option<u64> = Some(1);
const B: Option<u64> = Some(2);

/// The host knows no row's channel.
const fn unknown(_: u64) -> Option<u64> {
   None
}

/// Rows 10 to 19 are channel 1's messages, 20 to 29 channel 2's, and so on.
#[expect(clippy::unnecessary_wraps, reason = "as the host answers")]
const fn tens(row: u64) -> Option<u64> {
   Some(row / 10)
}

#[test]
fn the_first_rows_are_the_open_channels() {
   let mut seen = Seen::new();
   assert_eq!(seen.look(A, &[10, 11, 12], 0, unknown), Fresh::Same);
   assert_eq!(seen.look(A, &[11, 12, 13], 8, unknown), Fresh::Same);
}

#[test]
fn another_channel_is_stale_until_its_rows_draw_and_hold_still() {
   let mut seen = Seen::new();
   seen.look(A, &[10, 11, 12], 0, unknown);
   // Discord names B open before the list draws it.
   assert_eq!(seen.look(B, &[10, 11, 12], 10, unknown), Fresh::Stale);
   assert_eq!(seen.look(B, &[], 20, unknown), Fresh::Stale);
   assert_eq!(seen.look(B, &[50, 51], 30, unknown), Fresh::Stale);
   assert_eq!(seen.look(B, &[50, 51], 30 + STILL_MS - 1, unknown), Fresh::Stale);
   assert_eq!(seen.look(B, &[50, 51], 30 + STILL_MS, unknown), Fresh::New);
   assert_eq!(seen.look(B, &[50, 51, 52], 200, unknown), Fresh::Same);
}

#[test]
fn a_channel_that_draws_where_it_was_left_and_jumps_counts_once_it_jumped() {
   let mut seen = Seen::new();
   seen.look(A, &[10, 11, 12], 0, unknown);
   // B's list first draws where it was left, then at its newest.
   assert_eq!(seen.look(B, &[40, 41], 10, unknown), Fresh::Stale);
   assert_eq!(seen.look(B, &[55, 56], 40, unknown), Fresh::Stale);
   assert_eq!(seen.look(B, &[55, 56], 40 + STILL_MS, unknown), Fresh::New);
}

#[test]
fn the_rows_of_the_channel_before_stay_stale_after_more_looks() {
   let mut seen = Seen::new();
   seen.look(A, &[10, 11, 12], 0, unknown);
   assert_eq!(seen.look(B, &[11, 12], 500, unknown), Fresh::Stale);
   assert_eq!(seen.look(B, &[12], 1000, unknown), Fresh::Stale);
}

#[test]
fn a_thread_drawn_with_its_starter_message_counts() {
   let mut seen = Seen::new();
   seen.look(A, &[10, 11, 12], 0, unknown);
   // The thread's first row is message 11, on screen in A too.
   assert_eq!(seen.look(B, &[11, 60, 61], 10, unknown), Fresh::Stale);
   assert_eq!(seen.look(B, &[11, 60, 61], 10 + STILL_MS, unknown), Fresh::New);
}

#[test]
fn a_thread_of_only_its_starter_message_counts_after_a_while() {
   let mut seen = Seen::new();
   seen.look(A, &[10, 11, 12], 0, unknown);
   assert_eq!(seen.look(B, &[11], 10, unknown), Fresh::Stale);
   assert_eq!(seen.look(B, &[11], 10 + OLD_MS - 1, unknown), Fresh::Stale);
   assert_eq!(seen.look(B, &[11], 10 + OLD_MS, unknown), Fresh::Stale);
   assert_eq!(seen.look(B, &[11], 10 + OLD_MS + STILL_MS, unknown), Fresh::New);
}

#[test]
fn back_to_the_channel_before_it_drew_the_new_one() {
   let mut seen = Seen::new();
   seen.look(A, &[10, 11, 12], 0, unknown);
   assert_eq!(seen.look(B, &[10, 11, 12], 10, unknown), Fresh::Stale);
   assert_eq!(seen.look(A, &[10, 11, 12], 20, unknown), Fresh::Same);
}

#[test]
fn a_host_that_names_no_channel_keeps_the_rows() {
   let mut seen = Seen::new();
   assert_eq!(seen.look(None, &[10], 0, unknown), Fresh::Same);
   assert_eq!(seen.look(None, &[90], 8, unknown), Fresh::Same);
}

#[test]
fn rows_of_a_channel_never_looked_at_are_stale_however_still() {
   let mut seen = Seen::new();
   seen.look(A, &[10, 11, 12], 0, tens);
   // Channel 3, a DM, was opened with the mouse and never looked at; then B,
   // which loads for the first time.
   assert_eq!(seen.look(B, &[30, 31], 5000, tens), Fresh::Stale);
   assert_eq!(seen.look(B, &[30, 31], 5000 + STILL_MS, tens), Fresh::Stale);
   assert_eq!(seen.look(B, &[30, 31], 5000 + 3 * OLD_MS, tens), Fresh::Stale);
   assert_eq!(seen.look(B, &[20, 21], 8100, tens), Fresh::Stale);
   assert_eq!(seen.look(B, &[20, 21], 8100 + STILL_MS, tens), Fresh::New);
}

#[test]
fn the_first_look_and_a_channel_come_back_to_can_be_stale_too() {
   let mut seen = Seen::new();
   assert_eq!(seen.look(A, &[30, 31], 0, tens), Fresh::Stale);
   assert_eq!(seen.look(A, &[10, 11], 50, tens), Fresh::Same);
   // Away to channel 3 and back with no look there.
   assert_eq!(seen.look(A, &[30, 31], 900, tens), Fresh::Stale);
   assert_eq!(seen.look(A, &[10, 11], 950, tens), Fresh::Same);
}

#[test]
fn a_threads_starter_message_is_not_another_channels() {
   // Thread 11 was started from message 11 of channel 1.
   let thread = Some(11);
   let home = |row| if row < 20 { Some(1) } else { thread };
   let mut seen = Seen::new();
   seen.look(A, &[10, 11, 12], 0, home);
   // The parent's rows hold that message too.
   assert_eq!(seen.look(thread, &[10, 11, 12], 2 * OLD_MS, home), Fresh::Stale);
   assert_eq!(seen.look(thread, &[10, 11, 12], 4 * OLD_MS, home), Fresh::Stale);
   assert_eq!(seen.look(thread, &[11, 60], 5000, home), Fresh::Stale);
   assert_eq!(seen.look(thread, &[11, 60], 5000 + STILL_MS, home), Fresh::New);
   assert_eq!(seen.look(thread, &[11], 6000, home), Fresh::Same);
}

#[test]
fn a_channel_left_and_opened_again_waits_anew() {
   let mut seen = Seen::new();
   seen.look(A, &[10, 11], 0, tens);
   assert_eq!(seen.look(B, &[30, 31], 100, tens), Fresh::Stale);
   // Left before it drew, with no look elsewhere, and opened again from a DM.
   let later = 100 + 2 * FOREIGN_MS;
   assert_eq!(seen.look(B, &[30, 31], later, tens), Fresh::Stale);
   assert_eq!(seen.look(B, &[30, 31], later + STILL_MS, tens), Fresh::Stale);
}

#[test]
fn another_channels_rows_count_in_the_end() {
   let mut seen = Seen::new();
   seen.look(A, &[10, 11], 0, tens);
   for at in (100..100 + FOREIGN_MS).step_by(100) {
      assert_eq!(seen.look(A, &[30, 31], at, tens), Fresh::Stale);
   }
   assert_eq!(seen.look(A, &[30, 31], 100 + FOREIGN_MS, tens), Fresh::Same);
   assert_eq!(seen.look(A, &[31, 32], 108 + FOREIGN_MS, tens), Fresh::Same);
   // Another channel starts over.
   assert_eq!(seen.look(B, &[31, 32], 200 + FOREIGN_MS, tens), Fresh::Stale);
}
