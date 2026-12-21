//! A held key's repeats (task B135): the presses and repeats the host sends,
//! run through [`LastPress`] and `step_at` as press.rs does.

use crate::{
   key_repeat::{
      LastPress,
      from_tag,
      tag,
   },
   keymap::{
      Key,
      Mode,
      Pane,
      Picker,
      Press,
      Step,
      step_at,
      step_in,
      step_picker,
   },
   message::Act,
};

/// A key as the host sends it.
#[derive(Clone, Copy, Debug)]
enum Sent {
   Press(Key),
   Repeat(Key),
}

use Sent::{
   Press as Down,
   Repeat,
};

/// NORMAL in the messages pane with nothing pending.
fn normal() -> Step {
   step_in(Pane::Messages, Mode::Normal, None, false, false, Key::Unbound)
}

/// The step each of `keys` takes from `state`; `None` for a repeat that does
/// nothing.
fn steps_from(mut state: Step, keys: &[Sent]) -> Vec<Option<Step>> {
   let mut last = LastPress::new();
   keys
      .iter()
      .map(|sent| {
         let key = match *sent {
            Down(key) => key,
            Repeat(key) if tag(key).is_some() && last.repeats(key) => key,
            Repeat(_) => return None,
         };
         last = LastPress::of(state.mode, state.pending, state.picker, key);
         state = step_at(
            state.pane,
            state.mode,
            state.pending,
            state.opened,
            state.finder,
            state.picker,
            key,
         );
         Some(state.clone())
      })
      .collect()
}

fn steps(keys: &[Sent]) -> Vec<Option<Step>> {
   steps_from(normal(), keys)
}

/// Audit R75, K1: Space p opens the pins, and its repeat pinned the message
/// under the cursor.
#[test]
fn a_repeat_of_space_p_does_not_pin_the_message() {
   let after = steps(&[Down(Key::Space), Down(Key::P), Repeat(Key::P)]);
   let pins = Press {
      key:   "P",
      ctrl:  true,
      shift: false,
      alt:   false,
   };
   assert_eq!(after[1].as_ref().unwrap().sends, vec![pins], "Space p opens the pins");
   assert_eq!(after[2], None, "the repeat of p acts on the message under the cursor");
}

#[test]
fn a_repeat_of_a_sequences_last_key_does_nothing() {
   for (first, last) in [
      (Key::Space, Key::R),
      (Key::G, Key::D),
      (Key::Y, Key::I),
      (Key::BracketRight, Key::U),
      (Key::Space, Key::A),
   ] {
      let after = steps(&[Down(first), Down(last), Repeat(last), Repeat(last)]);
      assert_eq!(after[2..], [None, None], "{first:?} {last:?}");
   }
   // A held prefix does not finish itself: g is not g g.
   for key in [Key::G, Key::Space, Key::Y, Key::Z] {
      assert_eq!(steps(&[Down(key), Repeat(key)])[1], None, "{key:?}");
   }
}

#[test]
fn a_held_key_that_acts_runs_once_and_a_second_tap_runs_again() {
   for (key, act) in [(Key::P, Act::Pin), (Key::Enter, Act::Open), (Key::X, Act::Delete)] {
      let after = steps(&[Down(key), Repeat(key), Repeat(key), Down(key)]);
      assert_eq!(after[0].as_ref().unwrap().act, Some(act), "{key:?}");
      assert_eq!(after[1..3], [None, None], "{key:?}");
      assert_eq!(after[3].as_ref().unwrap().act, Some(act), "{key:?} tapped again");
   }
}

#[test]
fn only_motions_repeat() {
   let motions = [
      Key::J,
      Key::K,
      Key::ShiftJ,
      Key::ShiftK,
      Key::U,
      Key::D,
      Key::CtrlE,
      Key::CtrlY,
      Key::CtrlD,
      Key::CtrlU,
      Key::CtrlF,
      Key::CtrlB,
   ];
   for pane in Pane::ALL {
      let there = step_in(pane, Mode::Normal, None, false, false, Key::Unbound);
      for key in Key::ALL {
         let after = steps_from(there.clone(), &[Down(key), Repeat(key), Repeat(key)]);
         if motions.contains(&key) {
            assert!(after[0].is_some(), "{key:?} in {pane:?}");
            assert_eq!(after[1], after[0], "{key:?} in {pane:?}");
            assert_eq!(after[2], after[0], "{key:?} in {pane:?}");
         } else {
            assert_eq!(after[1..], [None, None], "{key:?} in {pane:?}");
         }
      }
   }
}

#[test]
fn h_j_k_l_repeat_while_they_move_the_reaction_picker() {
   let moving = step_picker(Picker::Typing, Key::Escape);
   for key in Key::ALL {
      let after = steps_from(moving.clone(), &[Down(key), Repeat(key)]);
      if matches!(key, Key::H | Key::J | Key::K | Key::L) {
         assert_eq!(after[1], after[0], "{key:?}");
      } else {
         assert_eq!(after[1], None, "{key:?}");
      }
   }
}

#[test]
fn each_repeat_tag_names_its_key_and_no_press() {
   for key in Key::ALL {
      assert_eq!(from_tag(key.tag()), None, "{key:?}'s press is no repeat");
      if let Some(repeats) = tag(key) {
         assert_eq!(from_tag(repeats), Some(key));
         assert_eq!(Key::from_tag(repeats), None, "{key:?}'s repeat is no press");
      }
   }
   for key in [Key::P, Key::Enter, Key::Backspace, Key::Unbound] {
      assert_eq!(tag(key), None, "{key:?}");
   }
}
