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
   U,
   D,
   Escape,
   /// Any other printable key, held in NORMAL only so it does not type into
   /// the message box. Not in [`Key::ALL`]: its shortcuts are
   /// [`unbound`]'s, all under [`UNBOUND_TAG`].
   Unbound,
}

impl Key {
   /// Every key, its tag being its index here.
   pub const ALL: [Self; 13] = [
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
      Self::U,
      Self::D,
      Self::Escape,
   ];

   /// The keys held in `mode`. Escape is not held in NORMAL, so it still
   /// closes popups.
   pub fn held(mode: Mode) -> &'static [Self] {
      match mode {
         Mode::Normal => &Self::ALL[..12],
         Mode::Insert => &Self::ALL[12..],
      }
   }

   /// The key's tag for `add-shortcut`.
   pub fn tag(self) -> u32 {
      if self == Self::Unbound {
         return UNBOUND_TAG;
      }
      Self::ALL.iter().position(|key| *key == self).unwrap_or(0) as u32
   }

   pub fn from_tag(tag: u32) -> Option<Self> {
      if tag == UNBOUND_TAG {
         return Some(Self::Unbound);
      }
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
         Self::U => ("U", false),
         Self::D => ("D", false),
         Self::Escape => ("Escape", false),
         // Many keys, held through [`unbound`]; no one shortcut.
         Self::Unbound => ("", false),
      }
   }
}

/// Every printable key `add-shortcut` takes, by its place on a US QWERTY
/// keyboard: letters, digits and punctuation. Space is apart.
pub const PRINTABLE: &str = "ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789-=[];'`\\,./";

/// The tag of every key [`unbound`] lists, past the status bar's.
pub const UNBOUND_TAG: u32 = 200;

/// The keys held in `mode` that do nothing, as `add-shortcut`'s key name and
/// shift: in NORMAL every printable key, plain and with Shift, and Shift+Space,
/// that is not one of [`Key::held`]. A key not held would type into the
/// message box, which has focus by default. INSERT holds none. Escape, Enter,
/// Tab, arrows and Ctrl or Alt chords are never held.
pub fn unbound(mode: Mode) -> Vec<(&'static str, bool)> {
   if mode == Mode::Insert {
      return Vec::new();
   }
   let bound = Key::held(mode).iter().map(|key| key.shortcut()).collect::<Vec<_>>();
   (0..PRINTABLE.len())
      .map(|at| &PRINTABLE[at..=at])
      .chain(["Space"])
      .flat_map(|name| [(name, false), (name, true)])
      .filter(|key| !bound.contains(key))
      .collect()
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
      // As j and k: Phoenix has no half-page scroll, so a page each.
      (None, Key::U) => Step::normal(vec![plain("PageUp")]),
      (None, Key::D) => Step::normal(vec![plain("PageDown")]),
      (None, Key::ShiftG) => Step::normal(vec![plain("PageDown"); JUMP_PAGES]),
      (None, Key::ShiftJ) => Step::normal(vec![alt("Down")]),
      (None, Key::ShiftK) => Step::normal(vec![alt("Up")]),
      (None, Key::G) => Step::wait(Prefix::G),
      (None, Key::Space) => Step::wait(Prefix::Space),
      (None, Key::T | Key::ShiftT | Key::Escape | Key::Unbound) => Step::normal(Vec::new()),
   }
}

/// The mode's block on the status bar, like Vim's mode line.
pub const fn mode_label(mode: Mode) -> &'static str {
   match mode {
      Mode::Normal => "-- NORMAL --",
      Mode::Insert => "-- INSERT --",
   }
}

/// The mode block's fill, 0xRRGGBB: blue for NORMAL and green for INSERT, as
/// lualine's default theme has them.
pub const fn mode_color(mode: Mode) -> u32 {
   match mode {
      Mode::Normal => 0x61_AF_EF,
      Mode::Insert => 0x98_C3_79,
   }
}

/// The pending keys after the mode block, if any.
pub const fn pending_label(pending: Option<Prefix>) -> Option<&'static str> {
   match pending {
      None => None,
      Some(Prefix::G) => Some("g"),
      Some(Prefix::Space) => Some("Space"),
   }
}

/// The status bar's tags, past every key's.
pub const STATUS_TAG: u32 = 100;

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
   fn u_and_d_page_the_messages() {
      assert_eq!(run(&[Key::U]), Step::normal(vec![plain("PageUp")]));
      assert_eq!(run(&[Key::D]), Step::normal(vec![plain("PageDown")]));
      assert_eq!(Key::U.shortcut(), ("U", false));
      assert_eq!(Key::D.shortcut(), ("D", false));
      assert!(Key::held(Mode::Normal).contains(&Key::U));
      assert!(Key::held(Mode::Normal).contains(&Key::D));
      assert!(!unbound(Mode::Normal).contains(&("U", false)));
      assert!(!unbound(Mode::Normal).contains(&("D", false)));
      // Shifted, they are still held and do nothing.
      assert!(unbound(Mode::Normal).contains(&("D", true)));
      // A pending prefix eats them, as any other key.
      assert_eq!(run(&[Key::G, Key::D]), Step::normal(Vec::new()));
      // INSERT types them.
      assert!(!Key::held(Mode::Insert).contains(&Key::D));
      assert_eq!(run(&[Key::I, Key::D]).sends, Vec::new());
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
   fn status_bar_shows_the_mode_and_the_pending_keys() {
      assert_eq!(mode_label(Mode::Normal), "-- NORMAL --");
      assert_eq!(mode_label(Mode::Insert), "-- INSERT --");
      assert_ne!(mode_color(Mode::Normal), mode_color(Mode::Insert));
      assert_eq!(pending_label(None), None);
      assert_eq!(pending_label(Some(Prefix::Space)), Some("Space"));
      let after_g = run(&[Key::G]);
      assert_eq!(pending_label(after_g.pending), Some("g"));
      let after_gg = run(&[Key::G, Key::G]);
      assert_eq!(pending_label(after_gg.pending), None);
   }

   #[test]
   fn status_bar_tags_are_no_keys() {
      assert_eq!(Key::from_tag(STATUS_TAG), None);
      assert_eq!(Key::from_tag(STATUS_TAG + 2), None);
   }

   #[test]
   fn normal_holds_every_printable_key_and_unbound_ones_do_nothing() {
      let unbound = unbound(Mode::Normal);
      let held = Key::held(Mode::Normal)
         .iter()
         .map(|key| key.shortcut())
         .chain(unbound.iter().copied())
         .collect::<Vec<_>>();
      for at in 0..PRINTABLE.len() {
         let name = &PRINTABLE[at..=at];
         for shift in [false, true] {
            assert!(held.contains(&(name, shift)), "{name:?} shift {shift} not held");
         }
      }
      for key in ["X", "Y", "Z", "1", "2", "3", ";"] {
         assert!(unbound.contains(&(key, false)), "{key:?}");
      }
      assert!(unbound.contains(&("X", true)));
      assert!(unbound.contains(&("1", true)));
      assert!(unbound.contains(&("Space", true)));
      // bound keys stay under their own tags, held once
      assert!(!unbound.contains(&("J", false)));
      assert!(!unbound.contains(&("G", true)));
      assert!(!unbound.contains(&("Space", false)));
      // Escape, Enter, Tab and arrows pass through
      for name in ["Escape", "Enter", "Return", "Tab", "Up", "Down", "Left", "Right"] {
         assert!(!held.iter().any(|(held, _)| *held == name), "{name:?}");
      }
      assert_eq!(Key::from_tag(UNBOUND_TAG), Some(Key::Unbound));
      assert_eq!(Key::Unbound.tag(), UNBOUND_TAG);
      assert_eq!(run(&[Key::Unbound]), Step::normal(Vec::new()));
      assert_eq!(run(&[Key::G, Key::Unbound]), Step::normal(Vec::new()));
      assert_eq!(run(&[Key::Unbound, Key::J]).sends, vec![plain("PageDown")]);
   }

   #[test]
   fn insert_holds_no_unbound_key() {
      assert!(unbound(Mode::Insert).is_empty());
   }

   #[test]
   fn held_keys_match_the_mode() {
      assert!(!Key::held(Mode::Normal).contains(&Key::Escape));
      assert_eq!(Key::held(Mode::Normal).len(), 12);
      assert_eq!(Key::held(Mode::Insert), &[Key::Escape]);
      for key in Key::ALL {
         assert_eq!(Key::from_tag(key.tag()), Some(key));
      }
   }
}
