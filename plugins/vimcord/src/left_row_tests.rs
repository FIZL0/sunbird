//! Whether the focus jump landed on the row left in the channel list (task
//! B195). The keys are those read live in Microcord.

use crate::left_row::LeftRow;

const GENERAL: u64 = 0x31_0000_0001;
const LAST_VOICE: u64 = 0x7b_0000_0001;
const DM_LIST: u64 = 0xaf_0000_0003;
const DM_LIST_LATER: u64 = 0xb6_0000_0021;
const FRIENDS: u64 = 0x26_0000_0001;

#[test]
fn the_row_g_left_is_known_when_the_jump_lands_on_it() {
   let mut left = LeftRow::new();
   // 2 lands on the open channel; G is pressed there, Escape on the last row.
   assert!(!left.landed(Some(GENERAL), true));
   left.note(Some(GENERAL));
   left.note(Some(LAST_VOICE));
   // Each 2 after it, not every second one.
   for _ in 0..3 {
      assert!(left.landed(Some(LAST_VOICE), true));
      left.note(Some(LAST_VOICE));
   }
   // Discord went back to the open channel's row: the keys ring it.
   assert!(!left.landed(Some(GENERAL), true));
}

#[test]
fn the_dm_list_itself_is_no_row() {
   let mut left = LeftRow::new();
   assert!(!left.landed(Some(DM_LIST), false));
   left.note(Some(FRIENDS));
   // The server's name lags behind a click on Home.
   assert!(!left.landed(Some(DM_LIST_LATER), true));
   // No row was rung: a key pressed there must not make it one.
   left.note(Some(DM_LIST_LATER));
   assert!(!left.landed(Some(DM_LIST_LATER), false));
}

#[test]
fn where_the_focus_cannot_be_read_the_server_says_it() {
   let mut left = LeftRow::new();
   left.note(None);
   assert!(left.landed(None, true));
   assert!(!left.landed(None, false));
}
