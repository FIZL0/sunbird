//! The reaction picker's close, told from Discord's focus (task B184). The
//! keys are those read live in Microcord.

use crate::picker_watch::{
   Outside,
   PickerWatch,
};

const BOX: u64 = 0x1_0000_0001;
const LIST_ROW: u64 = 0x31_0000_0001;
const SEARCH: u64 = 0x6b_0000_0017;
const CATEGORY: u64 = 0x7a_0000_0019;
const PASSING: u64 = 0x2a_0000_001d;

fn outside(keys: &[u64]) -> Outside {
   let mut outside = Outside::default();
   for key in keys {
      outside.note(*key);
   }
   outside
}

/// The reads of the focus until the picker counts as closed, or `None`.
fn closes_at(outside: &Outside, reads: &[Option<u64>]) -> Option<usize> {
   let mut watch = PickerWatch::default();
   reads.iter().position(|read| watch.closed(outside, *read))
}

#[test]
fn a_click_that_closes_the_picker_is_told() {
   let reads = [Some(SEARCH), Some(SEARCH), Some(PASSING), Some(BOX)];
   assert_eq!(closes_at(&outside(&[BOX]), &reads), Some(3));
}

#[test]
fn the_picker_is_not_closed_before_it_took_the_focus() {
   assert_eq!(closes_at(&outside(&[BOX]), &[Some(BOX), Some(BOX), Some(SEARCH)]), None);
}

#[test]
fn a_click_on_a_button_in_the_picker_leaves_it_open() {
   let reads = [Some(SEARCH), Some(CATEGORY), Some(SEARCH), Some(PASSING)];
   assert_eq!(closes_at(&outside(&[BOX, LIST_ROW]), &reads), None);
}

#[test]
fn the_close_is_told_when_a_list_had_the_focus_before() {
   // 2, Escape, k, +: a row of the list has the focus at the +, and the close
   // gives it to the message box, whose key the 2 noted.
   let reads = [Some(LIST_ROW), Some(SEARCH), Some(BOX)];
   assert_eq!(closes_at(&outside(&[BOX, LIST_ROW]), &reads), Some(2));
}

#[test]
fn a_focus_that_cannot_be_read_says_nothing() {
   assert_eq!(closes_at(&outside(&[BOX]), &[None, Some(SEARCH), None, None]), None);
}

#[test]
fn only_the_latest_keys_are_kept_and_one_noted_again_stays() {
   let mut outside = outside(&[BOX, LIST_ROW]);
   for row in 0..6 {
      outside.note(row);
   }
   outside.note(BOX);
   outside.note(6);
   assert_eq!(closes_at(&outside, &[Some(SEARCH), Some(BOX)]), Some(1));
   assert_eq!(closes_at(&outside, &[Some(SEARCH), Some(LIST_ROW)]), None);
}
