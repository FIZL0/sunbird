//! R75's proofs. Each test states what a key should do and fails on vimcord
//! as it is (main at f60375ac, 2026-12-21): 11 of 11 fail. The presses are
//! the ones the host hands the plugin: one `Press` per key, and one more per
//! key repeat while a key is held (wit/ui.wit, add-shortcut). Not part of any
//! crate: this folder's README says how to run it. The finding numbers are
//! the audit report's.

use crate::{
   keymap::{
      Key,
      Mode,
      Pane,
      Picker,
      Prefix,
      Press,
      Step,
      Target,
      list_key,
      step_at,
      step_in,
      step_picker,
      target,
   },
   message::Act,
};

const fn plain(key: &'static str) -> Press {
   Press {
      key,
      ctrl: false,
      shift: false,
      alt: false,
   }
}

/// The steps of `keys` pressed one after the other from NORMAL in the
/// messages pane, as press.rs feeds them to `step_at`.
fn steps(keys: &[Key]) -> Vec<Step> {
   let mut out: Vec<Step> = Vec::new();
   // A key that does nothing: NORMAL, the messages pane, nothing pending.
   let mut state = step_in(Pane::Messages, Mode::Normal, None, false, false, Key::Unbound);
   for key in keys {
      state = step_at(
         state.pane,
         state.mode,
         state.pending,
         state.opened,
         state.finder,
         state.picker,
         *key,
      );
      out.push(state.clone());
   }
   out
}

/// K1. A key held a moment too long repeats. The repeat of a
/// sequence's last key runs as that key alone: Space p opens the pins, and
/// its repeat pins the message under the cursor.
#[test]
fn a_repeat_of_space_p_does_not_pin_the_message() {
   // Space, p, and one repeat of p (250 ms later on Omarchy).
   let after = steps(&[Key::Space, Key::P, Key::P]);
   assert_eq!(after[1].sends, vec![Press { ctrl: true, ..plain("P") }], "Space p opens the pins");
   assert_eq!(after[2].act, None, "the repeat of p acts on the message under the cursor");
}

/// K1, the other sequences whose last key means something alone.
#[test]
fn a_repeat_of_a_sequences_last_key_does_nothing() {
   for keys in [
      [Key::Space, Key::R, Key::R],
      [Key::G, Key::D, Key::D],
      [Key::Y, Key::I, Key::I],
      [Key::BracketRight, Key::U, Key::U],
      [Key::Space, Key::A, Key::A],
   ] {
      let after = steps(&keys);
      let repeat = &after[2];
      assert!(
         repeat.act.is_none() && repeat.sends.is_empty() && repeat.mode == Mode::Normal,
         "{keys:?}: the repeat gives act {:?}, sends {:?}, mode {:?}",
         repeat.act,
         repeat.sends,
         repeat.mode
      );
   }
}

/// K2. `r` asks the host for the reply and only then goes to INSERT
/// (message_keys.rs reply: a web request the first time, then a client
/// command). Until the answer comes the keymap is in NORMAL, so the first
/// letters of the reply run as keys: p pins.
#[test]
fn the_letters_typed_right_after_r_are_not_normal_keys() {
   let after = steps(&[Key::R, Key::P]);
   assert_eq!(after[0].act, Some(Act::Reply { ping: true }));
   assert_ne!(after[0].mode, Mode::Normal, "r leaves NORMAL on while the host answers");
   assert_eq!(after[1].act, None, "the p of the reply's text pins the message");
}

/// K3. Escape out of a list pane sends nothing and asks for no focus,
/// so Discord's focus stays in the list (press.rs focus_pane_list's comment,
/// README 'Not yet'). Return with no message cursor then goes to Discord as
/// Enter, which opens the ringed row: on a voice channel it joins.
#[test]
fn return_after_escape_from_the_channels_pane_does_not_reach_the_list() {
   let after = steps(&[Key::Two, Key::ShiftG, Key::Escape, Key::Enter]);
   let left = &after[2];
   assert_eq!(left.pane, Pane::Messages);
   let gave_focus_back = left.focus || !left.sends.is_empty();
   let Some(act) = after[3].act else {
      panic!("Return gives no act");
   };
   let Target::Discord(press) = target(act, None) else {
      panic!("Return with no cursor does not go on to Discord");
   };
   assert!(
      gave_focus_back || !list_key(&press),
      "Return sends {press:?} while the channel list still holds Discord's focus"
   );
}

/// K3, the caret keys. In a list pane they send nothing, because
/// their keys would go to the list; one Escape later they send them.
#[test]
fn o_after_escape_from_a_list_pane_sends_no_ring_key() {
   for key in [Key::O, Key::ShiftO, Key::ShiftA, Key::ShiftI] {
      let after = steps(&[Key::Two, Key::Escape, key]);
      let gave_focus_back = after[1].focus || !after[1].sends.is_empty();
      let to_list = after[2]
         .sends
         .iter()
         .filter(|press| matches!(press.key, "Home" | "End" | "Up" | "Enter"))
         .collect::<Vec<_>>();
      assert!(gave_focus_back || to_list.is_empty(), "{key:?} sends {to_list:?} to the list");
   }
}

/// K4. README, Not yet: once the reaction picker closed some other
/// way, 'the next Escape still goes to Discord and comes back to NORMAL'.
#[test]
fn escape_in_the_reaction_picker_does_what_the_readme_says() {
   let after = step_picker(Picker::Typing, Key::Escape);
   assert_eq!(after.sends, vec![plain("Escape")]);
   assert_eq!(after.picker, None);
}

/// K4. After a click picked the emoji the picker is closed, and
/// vimcord does not know. Escape shows NORMAL, and k then sends Up to the
/// message box, which opens the last message to edit.
#[test]
fn k_after_the_picker_closed_does_not_send_up() {
   let moving = step_picker(Picker::Typing, Key::Escape);
   assert_eq!(moving.mode, Mode::Normal);
   let k = step_at(Pane::Messages, moving.mode, None, moving.opened, moving.finder, moving.picker, Key::K);
   assert_eq!(k.sends, Vec::new(), "NORMAL sends a key that edits the message box");
}

/// K10. FEEL.md, Panes: '2, then j. The ring moves down one channel and
/// nothing opens.'
#[test]
fn feel_j_in_the_channels_pane_moves_the_ring_only() {
   let after = steps(&[Key::Two, Key::J]);
   assert_eq!(after[1].sends, vec![plain("Down")]);
}

/// K10. FEEL.md, Panes: 'In the channels pane, press Ctrl+d: the message
/// list scrolls'.
#[test]
fn feel_ctrl_d_in_the_channels_pane_scrolls_the_messages() {
   let after = steps(&[Key::Two, Key::CtrlD]);
   assert!(after[1].cursor.is_some() && after[1].sends.is_empty(), "sends {:?}", after[1].sends);
}

/// K10. FEEL.md, Which-key box: 'press Space, then Enter. The box stays:
/// Enter is not vimcord's ... and Space keeps waiting.'
#[test]
fn feel_enter_leaves_space_waiting() {
   assert!(Key::ALL.contains(&Key::Enter));
   let after = steps(&[Key::Space, Key::Enter]);
   assert_eq!(after[1].pending, Some(Prefix::Space));
}

/// K10. keymap.rs step_in's own comment and open.rs: 'g x' opens the
/// ringed row, or the message's link.
#[test]
fn g_x_opens_something() {
   let in_list = step_in(Pane::Channels, Mode::Normal, Some(Prefix::G), false, false, Key::X);
   let in_messages = step_in(Pane::Messages, Mode::Normal, Some(Prefix::G), false, false, Key::X);
   assert!(!in_list.sends.is_empty() || in_messages.act.is_some());
}
