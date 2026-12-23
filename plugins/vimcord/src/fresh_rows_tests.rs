//! Host tests for [`crate::fresh_rows`]: right after another channel opens,
//! the rows on screen are the last channel's until the list draws it, and
//! its first rows may still jump (task B182).

use crate::fresh_rows::{
   Fresh,
   OLD_MS,
   STILL_MS,
   Seen,
};

const A: Option<u64> = Some(1);
const B: Option<u64> = Some(2);

#[test]
fn the_first_rows_are_the_open_channels() {
   let mut seen = Seen::new();
   assert_eq!(seen.look(A, &[10, 11, 12], 0), Fresh::Same);
   assert_eq!(seen.look(A, &[11, 12, 13], 8), Fresh::Same);
}

#[test]
fn another_channel_is_stale_until_its_rows_draw_and_hold_still() {
   let mut seen = Seen::new();
   seen.look(A, &[10, 11, 12], 0);
   // Discord names B open before the list draws it.
   assert_eq!(seen.look(B, &[10, 11, 12], 10), Fresh::Stale);
   assert_eq!(seen.look(B, &[], 20), Fresh::Stale);
   assert_eq!(seen.look(B, &[50, 51], 30), Fresh::Stale);
   assert_eq!(seen.look(B, &[50, 51], 30 + STILL_MS - 1), Fresh::Stale);
   assert_eq!(seen.look(B, &[50, 51], 30 + STILL_MS), Fresh::New);
   assert_eq!(seen.look(B, &[50, 51, 52], 200), Fresh::Same);
}

#[test]
fn a_channel_that_draws_where_it_was_left_and_jumps_counts_once_it_jumped() {
   let mut seen = Seen::new();
   seen.look(A, &[10, 11, 12], 0);
   // B's list first draws where it was left, then at its newest.
   assert_eq!(seen.look(B, &[40, 41], 10), Fresh::Stale);
   assert_eq!(seen.look(B, &[55, 56], 40), Fresh::Stale);
   assert_eq!(seen.look(B, &[55, 56], 40 + STILL_MS), Fresh::New);
}

#[test]
fn the_rows_of_the_channel_before_stay_stale_after_more_looks() {
   let mut seen = Seen::new();
   seen.look(A, &[10, 11, 12], 0);
   assert_eq!(seen.look(B, &[11, 12], 500), Fresh::Stale);
   assert_eq!(seen.look(B, &[12], 1000), Fresh::Stale);
}

#[test]
fn a_thread_drawn_with_its_starter_message_counts() {
   let mut seen = Seen::new();
   seen.look(A, &[10, 11, 12], 0);
   // The thread's first row is message 11, on screen in A too.
   assert_eq!(seen.look(B, &[11, 60, 61], 10), Fresh::Stale);
   assert_eq!(seen.look(B, &[11, 60, 61], 10 + STILL_MS), Fresh::New);
}

#[test]
fn a_thread_of_only_its_starter_message_counts_after_a_while() {
   let mut seen = Seen::new();
   seen.look(A, &[10, 11, 12], 0);
   assert_eq!(seen.look(B, &[11], 10), Fresh::Stale);
   assert_eq!(seen.look(B, &[11], 10 + OLD_MS - 1), Fresh::Stale);
   assert_eq!(seen.look(B, &[11], 10 + OLD_MS), Fresh::Stale);
   assert_eq!(seen.look(B, &[11], 10 + OLD_MS + STILL_MS), Fresh::New);
}

#[test]
fn back_to_the_channel_before_it_drew_the_new_one() {
   let mut seen = Seen::new();
   seen.look(A, &[10, 11, 12], 0);
   assert_eq!(seen.look(B, &[10, 11, 12], 10), Fresh::Stale);
   assert_eq!(seen.look(A, &[10, 11, 12], 20), Fresh::Same);
}

#[test]
fn a_host_that_names_no_channel_keeps_the_rows() {
   let mut seen = Seen::new();
   assert_eq!(seen.look(None, &[10], 0), Fresh::Same);
   assert_eq!(seen.look(None, &[90], 8), Fresh::Same);
}
