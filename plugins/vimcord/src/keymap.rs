//! Vimcord's keymap as a pure function: what a held key does in a mode, with
//! a prefix pending. No host calls, so it tests on the host. The plugins
//! workspace builds std for wasm, which `cargo test` on the host can't, so the
//! tests run from the repo root through `plugins/vimcord/host-tests`
//! (`cargo test -p vimcord-host-tests`), part of the gate.

/// Who has the keyboard.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
   /// Vimcord holds its keys and turns them into Discord's own shortcuts.
   Normal,
   /// The person types: only Escape is held, to come back to NORMAL.
   Insert,
}

/// A key vimcord holds, by its place on a US QWERTY keyboard.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Key {
   I,
   J,
   K,
   G,
   ShiftG,
   ShiftJ,
   ShiftK,
   T,
   ShiftT,
   Space,
   Escape,
}

impl Key {
   /// Every key, its tag being its index here.
   pub const ALL: [Self; 11] = [
      Self::I,
      Self::J,
      Self::K,
      Self::G,
      Self::ShiftG,
      Self::ShiftJ,
      Self::ShiftK,
      Self::T,
      Self::ShiftT,
      Self::Space,
      Self::Escape,
   ];

   /// The keys held in `mode`. Escape is not held in NORMAL, so it still
   /// closes popups.
   pub fn held(mode: Mode) -> &'static [Self] {
      match mode {
         Mode::Normal => &Self::ALL[..10],
         Mode::Insert => &Self::ALL[10..],
      }
   }

   /// The key's tag for `add-shortcut`.
   pub fn tag(self) -> u32 {
      Self::ALL.iter().position(|key| *key == self).unwrap_or(0) as u32
   }

   pub fn from_tag(tag: u32) -> Option<Self> {
      Self::ALL.get(tag as usize).copied()
   }

   /// The key name and shift as `add-shortcut` takes them.
   pub const fn shortcut(self) -> (&'static str, bool) {
      match self {
         Self::I => ("I", false),
         Self::J => ("J", false),
         Self::K => ("K", false),
         Self::G => ("G", false),
         Self::ShiftG => ("G", true),
         Self::ShiftJ => ("J", true),
         Self::ShiftK => ("K", true),
         Self::T => ("T", false),
         Self::ShiftT => ("T", true),
         Self::Space => ("Space", false),
         Self::Escape => ("Escape", false),
      }
   }
}

/// The first key of a two-key sequence.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Prefix {
   G,
   Space,
}

/// A key press vimcord sends to Discord.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Press {
   pub key:  &'static str,
   pub ctrl: bool,
   pub alt:  bool,
}

const fn plain(key: &'static str) -> Press {
   Press {
      key,
      ctrl: false,
      alt: false,
   }
}

const fn alt(key: &'static str) -> Press {
   Press {
      key,
      ctrl: false,
      alt: true,
   }
}

const fn ctrl_alt(key: &'static str) -> Press {
   Press {
      key,
      ctrl: true,
      alt: true,
   }
}

/// What a key leaves behind: the mode, the prefix still pending, and the
/// presses to send, in order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Step {
   pub mode:    Mode,
   pub pending: Option<Prefix>,
   pub sends:   Vec<Press>,
}

impl Step {
   fn normal(sends: Vec<Press>) -> Self {
      Self {
         mode: Mode::Normal,
         pending: None,
         sends,
      }
   }

   fn wait(prefix: Prefix) -> Self {
      Self {
         mode:    Mode::Normal,
         pending: Some(prefix),
         sends:   Vec::new(),
      }
   }
}

/// How many pages `gg` and `G` scroll. Phoenix has no key for the top or the
/// bottom of the message list that leaves the message box alone (Home, End,
/// Ctrl+Home and Ctrl+End move its cursor), so they page instead.
pub const JUMP_PAGES: usize = 10;

/// What `key` does in `mode` with `pending`. A key that does not finish a
/// pending sequence clears it and does nothing else, as in vimcord.
///
/// The message box has focus by default, so NORMAL sends no key that acts on
/// text there: Up opens the last message to edit it, Down, Home and End move
/// the cursor. Page Up and Page Down are Phoenix's `SCROLL_UP` and
/// `SCROLL_DOWN`, a page of the message list wherever focus is.
pub fn step(mode: Mode, pending: Option<Prefix>, key: Key) -> Step {
   if mode == Mode::Insert {
      return match key {
         Key::Escape => Step::normal(vec![plain("Escape")]),
         _ => Step {
            mode:    Mode::Insert,
            pending: None,
            sends:   Vec::new(),
         },
      };
   }
   match (pending, key) {
      (Some(Prefix::G), Key::G) => Step::normal(vec![plain("PageUp"); JUMP_PAGES]),
      (Some(Prefix::G), Key::T) => Step::normal(vec![ctrl_alt("Down")]),
      (Some(Prefix::G), Key::ShiftT) => Step::normal(vec![ctrl_alt("Up")]),
      (Some(Prefix::Space), Key::Space) => Step {
         mode:    Mode::Insert,
         pending: None,
         sends:   vec![Press {
            key:  "K",
            ctrl: true,
            alt:  false,
         }],
      },
      (Some(_), _) => Step::normal(Vec::new()),
      (None, Key::I) => Step {
         mode:    Mode::Insert,
         pending: None,
         sends:   Vec::new(),
      },
      (None, Key::J) => Step::normal(vec![plain("PageDown")]),
      (None, Key::K) => Step::normal(vec![plain("PageUp")]),
      (None, Key::ShiftG) => Step::normal(vec![plain("PageDown"); JUMP_PAGES]),
      (None, Key::ShiftJ) => Step::normal(vec![alt("Down")]),
      (None, Key::ShiftK) => Step::normal(vec![alt("Up")]),
      (None, Key::G) => Step::wait(Prefix::G),
      (None, Key::Space) => Step::wait(Prefix::Space),
      (None, Key::T | Key::ShiftT | Key::Escape) => Step::normal(Vec::new()),
   }
}

/// The status line's text, like Vim's mode line with the pending keys after
/// it: `-- NORMAL --`, `-- NORMAL --  g`, `-- INSERT --`.
pub fn status(mode: Mode, pending: Option<Prefix>) -> String {
   let mode = match mode {
      Mode::Normal => "-- NORMAL --",
      Mode::Insert => "-- INSERT --",
   };
   match pending {
      None => mode.to_owned(),
      Some(Prefix::G) => format!("{mode}  g"),
      Some(Prefix::Space) => format!("{mode}  Space"),
   }
}

/// The status line's tag, past every key's.
pub const STATUS_TAG: u32 = 100;

/// What a press on the status line leaves: the other mode, nothing pending.
pub const fn toggled(mode: Mode) -> Mode {
   match mode {
      Mode::Normal => Mode::Insert,
      Mode::Insert => Mode::Normal,
   }
}

#[cfg(test)]
mod tests {
   use super::*;

   /// Runs `keys` from NORMAL with nothing pending.
   fn run(keys: &[Key]) -> Step {
      let mut state = Step::normal(Vec::new());
      for key in keys {
         state = step(state.mode, state.pending, *key);
      }
      state
   }

   /// Keys that act on the text when the message box has focus: Up edits
   /// the last message, the others move the cursor.
   fn edits_text(press: &Press) -> bool {
      matches!(press.key, "Up" | "Down" | "Home" | "End") && !press.alt
   }

   #[test]
   fn gg_pages_up() {
      assert_eq!(run(&[Key::G]), Step::wait(Prefix::G));
      assert_eq!(
         run(&[Key::G, Key::G]),
         Step::normal(vec![plain("PageUp"); JUMP_PAGES])
      );
   }

   #[test]
   fn big_g_pages_down() {
      assert_eq!(
         run(&[Key::ShiftG]),
         Step::normal(vec![plain("PageDown"); JUMP_PAGES])
      );
   }

   #[test]
   fn normal_never_edits_the_message_box() {
      for first in Key::held(Mode::Normal) {
         for second in Key::held(Mode::Normal) {
            let step = run(&[*first, *second]);
            assert!(
               !step.sends.iter().any(edits_text),
               "{first:?} {second:?} sends {:?}",
               step.sends
            );
         }
      }
   }

   #[test]
   fn gt_and_big_gt_switch_servers() {
      assert_eq!(run(&[Key::G, Key::T]), Step::normal(vec![ctrl_alt("Down")]));
      assert_eq!(run(&[Key::G, Key::ShiftT]), Step::normal(vec![ctrl_alt("Up")]));
   }

   #[test]
   fn j_k_and_shifted_move() {
      assert_eq!(run(&[Key::J]).sends, vec![plain("PageDown")]);
      assert_eq!(run(&[Key::K]).sends, vec![plain("PageUp")]);
      assert_eq!(run(&[Key::ShiftJ]).sends, vec![alt("Down")]);
      assert_eq!(run(&[Key::ShiftK]).sends, vec![alt("Up")]);
   }

   #[test]
   fn space_space_opens_the_quick_switcher_in_insert() {
      assert_eq!(run(&[Key::Space]), Step::wait(Prefix::Space));
      let step = run(&[Key::Space, Key::Space]);
      assert_eq!(step.mode, Mode::Insert);
      assert_eq!(step.pending, None);
      assert_eq!(step.sends, vec![Press {
         key:  "K",
         ctrl: true,
         alt:  false,
      }]);
   }

   #[test]
   fn i_then_escape_comes_back_and_forwards_escape() {
      let insert = run(&[Key::I]);
      assert_eq!(insert.mode, Mode::Insert);
      assert!(insert.sends.is_empty());
      assert_eq!(run(&[Key::I, Key::Escape]), Step::normal(vec![plain("Escape")]));
   }

   #[test]
   fn an_unknown_key_clears_the_prefix() {
      assert_eq!(run(&[Key::G, Key::J]), Step::normal(Vec::new()));
      assert_eq!(run(&[Key::Space, Key::G]), Step::normal(Vec::new()));
      assert_eq!(run(&[Key::G, Key::Space]), Step::normal(Vec::new()));
      // and the next key works as usual again
      assert_eq!(run(&[Key::G, Key::J, Key::J]).sends, vec![plain("PageDown")]);
   }

   #[test]
   fn t_alone_does_nothing() {
      assert_eq!(run(&[Key::T]), Step::normal(Vec::new()));
   }

   #[test]
   fn status_shows_the_mode_and_the_pending_keys() {
      assert_eq!(status(Mode::Normal, None), "-- NORMAL --");
      assert_eq!(status(Mode::Insert, None), "-- INSERT --");
      assert_eq!(status(Mode::Normal, Some(Prefix::G)), "-- NORMAL --  g");
      assert_eq!(status(Mode::Normal, Some(Prefix::Space)), "-- NORMAL --  Space");
      let after_g = run(&[Key::G]);
      assert_eq!(status(after_g.mode, after_g.pending), "-- NORMAL --  g");
      let after_gg = run(&[Key::G, Key::G]);
      assert_eq!(status(after_gg.mode, after_gg.pending), "-- NORMAL --");
   }

   #[test]
   fn a_press_on_the_status_line_toggles_the_mode() {
      assert_eq!(toggled(Mode::Normal), Mode::Insert);
      assert_eq!(toggled(Mode::Insert), Mode::Normal);
      assert_eq!(Key::from_tag(STATUS_TAG), None);
   }

   #[test]
   fn held_keys_match_the_mode() {
      assert!(!Key::held(Mode::Normal).contains(&Key::Escape));
      assert_eq!(Key::held(Mode::Normal).len(), 10);
      assert_eq!(Key::held(Mode::Insert), &[Key::Escape]);
      for key in Key::ALL {
         assert_eq!(Key::from_tag(key.tag()), Some(key));
      }
   }
}
