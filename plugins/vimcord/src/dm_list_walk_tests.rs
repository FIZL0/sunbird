//! `G` and `g` `g` in the DM list walk the ring in steps (task B75).

use crate::{
   dm_list_walk::{
      FRIENDS_ROW,
      STEP_MS,
      STEP_ROWS,
      STEPS,
      Walk,
      dm_open,
      named_row,
      refocus_rounds,
      ring_or_walk,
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
fn g_g_in_the_dm_list_names_friends_and_rings_it_without_a_walk() {
   // A DM is open: a channel with no server (task F47b).
   assert!(dm_open(true, false));
   let mut asked = vec![];
   let left = ring_or_walk(Walk::Up, true, |row| {
      asked.push(row);
      Ok::<(), ()>(())
   });
   assert_eq!(asked, vec![FRIENDS_ROW]);
   assert_eq!(left, None, "the call put the ring on Friends: no Ups");
}

#[test]
fn a_failed_ring_row_call_falls_back_to_the_walk() {
   // Discord's ring was not found (another build): the Ups walk instead.
   let mut asked = vec![];
   let left = ring_or_walk(Walk::Up, true, |row| {
      asked.push(row);
      Err("failed")
   });
   assert_eq!(asked, vec![FRIENDS_ROW]);
   assert_eq!(left, Some(Walk::Up));
}

#[test]
fn rows_vimcord_has_no_number_for_walk_without_the_call() {
   let never = |row: u32| -> Result<(), ()> { panic!("asked to ring row {row}") };
   // G: the last DM's number is Discord's own.
   assert_eq!(named_row(Walk::Down, true), None);
   assert_eq!(ring_or_walk(Walk::Down, true, never), Some(Walk::Down));
   // A server's channel list: its rows have numbers of their own, and 105
   // there would take the ring off the rows.
   assert!(!dm_open(true, true));
   assert_eq!(ring_or_walk(Walk::Up, dm_open(true, true), never), Some(Walk::Up));
   assert_eq!(ring_or_walk(Walk::Down, false, never), Some(Walk::Down));
   // No names (the host cannot tell): not taken for a DM.
   assert!(!dm_open(false, false));
   assert!(!dm_open(false, true));
}

#[test]
fn a_walk_reaches_past_a_long_dm_list_in_about_two_seconds() {
   // Rows: more than a DM list shows in a few screens.
   assert!(STEP_ROWS * STEPS as usize >= 400);
   // Time: the next key stops it, but a walk left alone ends soon: its
   // waits add up to no more than 2 s (sending the keys adds a little).
   assert!(STEP_MS * STEPS <= 2_000);
   // Each step stays within the rows Discord draws below the ring, as
   // Ctrl-d's do.
   assert!(STEP_ROWS <= LIST_HALF_ROWS);
}
