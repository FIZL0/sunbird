//! Where the channels pane's ring was left, to scroll the list there (task
//! B79).

use crate::{
   dm_list_scroll::{
      END_LINES,
      NEAR_ROWS,
      RingPlace,
   },
   dm_list_walk::Walk,
   keymap::Press,
};

const fn key(key: &'static str) -> Press {
   Press { key, ctrl: false, shift: false, alt: false }
}

fn downs(rows: usize) -> Vec<Press> {
   vec![key("Down"); rows]
}

fn ups(rows: usize) -> Vec<Press> {
   vec![key("Up"); rows]
}

#[test]
fn an_unknown_ring_scrolls_nothing() {
   assert_eq!(RingPlace::unknown().lines(), None);
   assert_eq!(RingPlace::default().lines(), None);
   // Ring keys do not make it known.
   assert_eq!(RingPlace::unknown().after(&downs(3)).lines(), None);
}

#[test]
fn a_fresh_discord_scrolls_to_the_top() {
   assert_eq!(RingPlace::start().lines(), Some(-END_LINES));
}

#[test]
fn g_scrolls_to_the_bottom_and_g_g_to_the_top() {
   assert_eq!(RingPlace::walked(Walk::Down).lines(), Some(END_LINES));
   assert_eq!(RingPlace::walked(Walk::Up).lines(), Some(-END_LINES));
}

#[test]
fn one_ctrl_d_from_the_top_keeps_the_top() {
   let place = RingPlace::walked(Walk::Up).after(&downs(NEAR_ROWS));
   assert_eq!(place.lines(), Some(-END_LINES));
}

#[test]
fn rows_past_the_near_ones_forget_the_ring() {
   let place = RingPlace::walked(Walk::Up).after(&downs(NEAR_ROWS));
   assert_eq!(place.after(&downs(1)).lines(), None);
   let place = RingPlace::walked(Walk::Down).after(&ups(NEAR_ROWS + 1));
   assert_eq!(place.lines(), None);
}

#[test]
fn rows_back_toward_the_end_count_down() {
   let place = RingPlace::walked(Walk::Up).after(&downs(NEAR_ROWS)).after(&ups(NEAR_ROWS));
   assert_eq!(place.after(&downs(NEAR_ROWS)).lines(), Some(-END_LINES));
   // Past the end the ring stays on it.
   let place = RingPlace::walked(Walk::Down).after(&downs(5)).after(&ups(NEAR_ROWS));
   assert_eq!(place.lines(), Some(END_LINES));
}

#[test]
fn end_and_home_forget_the_ring() {
   assert_eq!(RingPlace::walked(Walk::Up).after(&[key("End")]).lines(), None);
   assert_eq!(RingPlace::walked(Walk::Down).after(&[key("Home")]).lines(), None);
}

#[test]
fn opens_and_return_leave_the_ring_where_it_was() {
   let alt_down = Press { key: "Down", ctrl: false, shift: false, alt: true };
   let place = RingPlace::walked(Walk::Up).after(&[alt_down; 20]).after(&[key("Enter")]);
   assert_eq!(place.lines(), Some(-END_LINES));
}
