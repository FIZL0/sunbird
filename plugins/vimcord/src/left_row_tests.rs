//! Whether the focus jump landed on the row left in the channel list (task
//! B195). The keys are those read live in Microcord.

use crate::left_row::LeftRows;

const GENERAL: u64 = 0x31_0000_0001;
const LAST_VOICE: u64 = 0x7b_0000_0001;
const MESSAGE_BOX: u64 = 0x01_0000_0001;
const DM_LIST: u64 = 0xaf_0000_0003;
const DM_LIST_LATER: u64 = 0xb6_0000_0021;
const FRIENDS: u64 = 0x26_0000_0001;

#[test]
fn the_row_g_left_is_known_when_the_jump_lands_on_it() {
   let mut left = LeftRows::new();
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
   let mut left = LeftRows::new();
   assert!(!left.landed(Some(DM_LIST), false));
   left.note(Some(FRIENDS));
   // The server's name lags behind a click on Home.
   assert!(!left.landed(Some(DM_LIST_LATER), true));
   // No row was rung: a key pressed there must not make it one.
   left.note(Some(DM_LIST_LATER));
   assert!(!left.landed(Some(DM_LIST_LATER), false));
}

#[test]
fn a_visit_to_the_dm_list_keeps_the_servers_row() {
   let mut left = LeftRows::new();
   left.landed(Some(GENERAL), true);
   left.note(Some(LAST_VOICE));
   assert!(!left.landed(Some(DM_LIST), false));
   left.note(Some(FRIENDS));
   assert!(left.landed(Some(LAST_VOICE), true));
}

#[test]
fn a_ring_still_moving_at_escape_is_read_again_before_the_jump() {
   let mut left = LeftRows::new();
   left.landed(Some(GENERAL), true);
   // Ctrl-d, then Escape before Discord took its Downs.
   left.note(Some(GENERAL));
   left.leaving(Some(LAST_VOICE));
   assert!(left.landed(Some(LAST_VOICE), true));
   // With the focus in the message box, the row noted before is kept.
   left.note(Some(FRIENDS));
   left.leaving(Some(MESSAGE_BOX));
   assert!(left.landed(Some(FRIENDS), false));
}

#[test]
fn rows_only_passed_are_not_kept_and_old_visits_go() {
   let mut left = LeftRows::new();
   left.landed(Some(GENERAL), true);
   left.note(Some(FRIENDS));
   left.note(Some(LAST_VOICE));
   assert!(!left.landed(Some(FRIENDS), true));
   assert!(left.landed(Some(LAST_VOICE), true));
   for visit in 0..64 {
      left.note(Some(0x100_0000_0001 + (visit << 32)));
      left.landed(Some(GENERAL), true);
   }
   assert!(!left.landed(Some(LAST_VOICE), true));
}

#[test]
fn where_the_focus_cannot_be_read_the_server_says_it() {
   let mut left = LeftRows::new();
   left.note(None);
   assert!(left.landed(None, true));
   assert!(!left.landed(None, false));
}
