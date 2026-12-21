//! Tests of the message keys that end in INSERT (`r`, `R`, `e`, `+`): the
//! mode changes at the key, not once the host has answered (task B136, audit
//! R75's K2).

use crate::{
   keymap::{
      Key,
      Mode,
      Pane,
      Picker,
      Press,
      Step,
      step_at,
      step_in,
   },
   message::Act,
};

/// The steps of `keys` pressed one after the other from NORMAL in `pane`, as
/// press.rs feeds them to `step_at`.
fn steps(pane: Pane, keys: &[Key]) -> Vec<Step> {
   // A key that does nothing: NORMAL with nothing pending.
   let mut state = step_in(pane, Mode::Normal, None, false, false, Key::Unbound);
   keys
      .iter()
      .map(|key| {
         state = step_at(
            state.pane,
            state.mode,
            state.pending,
            state.opened,
            state.finder,
            state.picker,
            *key,
         );
         state.clone()
      })
      .collect()
}

/// Audit R75, K2: the first letters of the reply ran as keys while the host
/// answered: p pinned.
#[test]
fn the_letters_typed_right_after_r_are_not_normal_keys() {
   let after = steps(Pane::Messages, &[Key::R, Key::P]);
   assert_eq!(after[0].act, Some(Act::Reply { ping: true }));
   assert_ne!(after[0].mode, Mode::Normal, "r leaves NORMAL on while the host answers");
   assert_eq!(after[1].act, None, "the p of the reply's text pins the message");
}

#[test]
fn every_act_with_something_to_type_into_enters_insert_at_the_key() {
   for (key, act, picker) in [
      (Key::R, Act::Reply { ping: true }, None),
      (Key::ShiftR, Act::Reply { ping: false }, None),
      (Key::E, Act::Edit, None),
      (Key::Plus, Act::React, Some(Picker::Typing)),
   ] {
      for pane in Pane::ALL {
         let after = steps(pane, &[key, Key::P, Key::ShiftJ, Key::X, Key::F]);
         assert_eq!(after[0].act, Some(act), "{key:?} in {pane:?}");
         assert!(after[0].opened, "{key:?}: Escape must close what it opened");
         assert!(after[0].sends.is_empty(), "{key:?}");
         for step in &after {
            assert_eq!(step.mode, Mode::Insert, "{key:?} in {pane:?}");
            assert_eq!(step.picker, picker, "{key:?} in {pane:?}");
         }
         for step in &after[1..] {
            assert!(step.act.is_none() && step.sends.is_empty(), "{key:?} in {pane:?}: {step:?}");
         }
      }
   }
}

/// Escape still goes on to Discord to drop the reply or the edit.
#[test]
fn escape_after_r_or_e_drops_what_it_opened() {
   for key in [Key::R, Key::ShiftR, Key::E] {
      let after = steps(Pane::Messages, &[key, Key::Escape]);
      let escape = Press {
         key:   "Escape",
         ctrl:  false,
         shift: false,
         alt:   false,
      };
      assert_eq!(after[1].sends, vec![escape], "{key:?}");
      assert_eq!(after[1].mode, Mode::Normal, "{key:?}");
      assert_eq!(after[1].act, None, "{key:?}");
   }
}

/// The acts that only change something leave the keys to NORMAL.
#[test]
fn the_other_acts_stay_in_normal() {
   for key in [Key::X, Key::P, Key::F, Key::ShiftU, Key::Enter] {
      let after = steps(Pane::Messages, &[key]);
      assert!(after[0].act.is_some() && after[0].mode == Mode::Normal, "{key:?}");
   }
}
