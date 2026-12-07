//! The key hints on the status bar, like which-key: a few main keys in
//! NORMAL, the next keys of a waiting prefix and what each does, and Escape in
//! INSERT. The prefix hints come from the keymap's own [`BINDINGS`] table, so
//! they cannot drift from the keys. No host calls, so it tests on the host
//! (`cargo test -p vimcord-host-tests`).

use crate::keymap::{
   BINDINGS,
   Mode,
   Prefix,
   pending_label,
};

/// One hint: the keys to type and what they do, in a word or two.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Hint {
   pub keys: String,
   pub does: String,
}

/// The main keys in NORMAL with nothing pending. Each key is one of
/// [`BINDINGS`]' keys or a prefix of them, which the tests check.
const NORMAL_HINTS: &[(&str, &str)] = &[
   ("i", "insert"),
   ("j/k", "move"),
   ("Space", "keys"),
   ("?", "all keys"),
];

/// The hint in INSERT: Escape comes back to NORMAL.
const INSERT_HINTS: &[(&str, &str)] = &[("Esc", "normal")];

/// What goes between two hints in [`hints_text`].
#[cfg(test)]
const SEPARATOR: &str = "  ·  ";

/// The most hints any mode and prefix has, which the status bar keeps a
/// segment each for.
pub const MAX_HINTS: usize = 12;

/// [`BINDINGS`] with each entry's alternatives on their own: `j / k` with
/// `scroll the messages down / up a page` becomes `j` scrolling down a page
/// and `k` scrolling up a page; `/ or Space s s` gives both keys the same
/// text.
pub fn single_bindings() -> Vec<(String, String)> {
   let mut out = Vec::new();
   for (keys, does) in BINDINGS {
      let alternatives = keys
         .split(" or ")
         .flat_map(|part| part.split(" / "))
         .map(str::trim)
         .collect::<Vec<_>>();
      let texts = split_does(does, alternatives.len());
      for (index, keys) in alternatives.iter().enumerate() {
         let does = texts.get(index).unwrap_or(&texts[0]);
         out.push(((*keys).to_owned(), does.clone()));
      }
   }
   out
}

/// `does` for each of `count` alternatives: `next / previous channel` for two
/// gives `next channel` and `previous channel`; text without ` / ` is the
/// same for each.
fn split_does(does: &str, count: usize) -> Vec<String> {
   let Some((left, right)) = does.split_once(" / ").filter(|_| count == 2) else {
      return vec![does.to_owned()];
   };
   let (head, first) = left.rsplit_once(' ').unwrap_or(("", left));
   let (second, tail) = right.split_once(' ').unwrap_or((right, ""));
   let join = |word: &str| {
      [head, word, tail]
         .iter()
         .filter(|part| !part.is_empty())
         .copied()
         .collect::<Vec<_>>()
         .join(" ")
   };
   vec![join(first), join(second)]
}

/// `does` short enough for the status bar: without its `(…)` asides.
fn short(does: &str) -> String {
   let mut out = String::new();
   let mut depth = 0_usize;
   for c in does.chars() {
      match c {
         '(' => depth += 1,
         ')' => depth = depth.saturating_sub(1),
         _ if depth == 0 => out.push(c),
         _ => {},
      }
   }
   out.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn fixed(hints: &[(&str, &str)]) -> Vec<Hint> {
   hints
      .iter()
      .map(|(keys, does)| Hint {
         keys: (*keys).to_owned(),
         does: (*does).to_owned(),
      })
      .collect()
}

/// The keys that may follow `prefix` and what each does, in [`BINDINGS`]'
/// order. A key that starts a longer sequence (`v` after `Space`) does what
/// the sequences it starts do, joined by ` / `.
fn prefix_hints(prefix: Prefix) -> Vec<Hint> {
   let Some(label) = pending_label(Some(prefix)) else {
      return Vec::new();
   };
   let start = format!("{label} ");
   let mut hints: Vec<Hint> = Vec::new();
   for (keys, does) in single_bindings() {
      let Some(rest) = keys.strip_prefix(&start) else {
         continue;
      };
      let next = rest.split(' ').next().unwrap_or(rest).to_owned();
      let does = short(&does);
      match hints.iter_mut().find(|hint| hint.keys == next) {
         Some(hint) if !hint.does.split(" / ").any(|one| one == does) => {
            hint.does = format!("{} / {does}", hint.does);
         },
         Some(_) => {},
         None => hints.push(Hint { keys: next, does }),
      }
   }
   hints
}

/// The hints for `mode` with `pending`.
pub fn hints(mode: Mode, pending: Option<Prefix>) -> Vec<Hint> {
   match (mode, pending) {
      (Mode::Insert, _) => fixed(INSERT_HINTS),
      (Mode::Normal, None) => fixed(NORMAL_HINTS),
      (Mode::Normal, Some(prefix)) => prefix_hints(prefix),
   }
}

impl Hint {
   /// The hint as its status bar segment shows it: `t next server`.
   pub fn label(&self) -> String {
      format!("{} {}", self.keys, self.does)
   }
}

/// [`hints`] in one line, `i insert  ·  j/k move  ·  …`, as the status bar
/// shows them side by side.
#[cfg(test)]
pub fn hints_text(mode: Mode, pending: Option<Prefix>) -> String {
   hints(mode, pending)
      .iter()
      .map(Hint::label)
      .collect::<Vec<_>>()
      .join(SEPARATOR)
}

#[cfg(test)]
mod tests {
   use super::*;
   use crate::keymap::{
      Key,
      step,
   };

   /// The key a hint names, as typed after its prefix.
   fn key_named(name: &str) -> Option<Key> {
      Some(match name {
         "i" => Key::I,
         "j" => Key::J,
         "k" => Key::K,
         "g" => Key::G,
         "G" => Key::ShiftG,
         "J" => Key::ShiftJ,
         "K" => Key::ShiftK,
         "t" => Key::T,
         "T" => Key::ShiftT,
         "Space" => Key::Space,
         "u" => Key::U,
         "d" => Key::D,
         "]" => Key::BracketRight,
         "[" => Key::BracketLeft,
         "m" => Key::M,
         "r" => Key::R,
         "p" => Key::P,
         "a" => Key::A,
         "s" => Key::S,
         "v" => Key::V,
         "x" => Key::X,
         "," => Key::Comma,
         "`" => Key::Backtick,
         "/" => Key::Slash,
         "?" => Key::Question,
         "Ctrl-o" => Key::CtrlO,
         "Ctrl-i" => Key::CtrlI,
         "Ctrl-e" => Key::CtrlE,
         "Ctrl-y" => Key::CtrlY,
         "Ctrl-d" => Key::CtrlD,
         "Ctrl-u" => Key::CtrlU,
         "Ctrl-f" => Key::CtrlF,
         "Ctrl-b" => Key::CtrlB,
         "e" => Key::E,
         "f" => Key::F,
         "y" => Key::Y,
         "l" => Key::L,
         "R" => Key::ShiftR,
         "U" => Key::ShiftU,
         "+" => Key::Plus,
         _ => return None,
      })
   }

   /// Whether `key` after `pending` in NORMAL does anything at all.
   fn acts(pending: Option<Prefix>, key: Key) -> bool {
      let after = step(Mode::Normal, pending, false, key);
      !after.sends.is_empty()
         || after.cursor.is_some()
         || after.pending.is_some()
         || after.help
         || after.act.is_some()
         || after.mode != Mode::Normal
   }

   const PREFIXES: [Prefix; 7] = [
      Prefix::G,
      Prefix::Space,
      Prefix::Next,
      Prefix::Prev,
      Prefix::SpaceV,
      Prefix::SpaceS,
      Prefix::Y,
   ];

   #[test]
   fn normal_shows_the_main_keys() {
      assert_eq!(
         hints_text(Mode::Normal, None),
         "i insert  ·  j/k move  ·  Space keys  ·  ? all keys"
      );
   }

   #[test]
   fn insert_shows_escape() {
      assert_eq!(hints_text(Mode::Insert, None), "Esc normal");
      assert_eq!(hints_text(Mode::Insert, Some(Prefix::G)), "Esc normal");
   }

   #[test]
   fn g_shows_its_next_keys() {
      assert_eq!(
         hints_text(Mode::Normal, Some(Prefix::G)),
         "g oldest message  ·  d go to the message it replies to  ·  t next server  ·  T \
          previous server"
      );
   }

   #[test]
   fn y_shows_what_it_copies() {
      assert_eq!(
         hints_text(Mode::Normal, Some(Prefix::Y)),
         "y copy the message's text  ·  l copy the message's link  ·  i copy the message's ID"
      );
   }

   #[test]
   fn space_shows_its_next_keys() {
      assert_eq!(
         hints_text(Mode::Normal, Some(Prefix::Space)),
         "Space quick switcher  ·  s search  ·  i inbox  ·  p pins  ·  a attach a file  ·  r mark \
          the server read  ·  v mute / deafen  ·  , Discord settings  ·  ` between the last \
          server and your DMs"
      );
   }

   #[test]
   fn brackets_and_space_v_show_their_next_keys() {
      assert_eq!(
         hints_text(Mode::Normal, Some(Prefix::Next)),
         "u next unread channel  ·  m next channel with a mention"
      );
      assert_eq!(
         hints_text(Mode::Normal, Some(Prefix::Prev)),
         "u previous unread channel  ·  m previous channel with a mention"
      );
      assert_eq!(hints_text(Mode::Normal, Some(Prefix::SpaceV)), "m mute  ·  d deafen");
      assert_eq!(hints_text(Mode::Normal, Some(Prefix::SpaceS)), "s search");
   }

   #[test]
   fn every_prefix_hint_names_a_key_that_acts() {
      for prefix in PREFIXES {
         for hint in hints(Mode::Normal, Some(prefix)) {
            let key = key_named(&hint.keys).unwrap_or_else(|| panic!("{prefix:?} {hint:?}"));
            assert!(acts(Some(prefix), key), "{prefix:?} {hint:?} does nothing");
         }
      }
   }

   #[test]
   fn every_key_that_acts_after_a_prefix_has_a_hint() {
      for prefix in PREFIXES {
         let hinted = hints(Mode::Normal, Some(prefix));
         for key in Key::ALL {
            if key == Key::Escape || !acts(Some(prefix), key) {
               continue;
            }
            assert!(
               hinted.iter().any(|hint| key_named(&hint.keys) == Some(key)),
               "{prefix:?} {key:?} has no hint"
            );
         }
      }
   }

   #[test]
   fn normal_hints_name_keys_that_act() {
      for hint in hints(Mode::Normal, None) {
         for name in hint.keys.split('/') {
            let key = key_named(name).unwrap_or_else(|| panic!("{hint:?}"));
            assert!(acts(None, key), "{hint:?} does nothing");
         }
      }
      let after = step(Mode::Normal, None, false, Key::I);
      assert_eq!(after.mode, Mode::Insert);
   }

   #[test]
   fn no_mode_or_prefix_has_more_hints_than_the_bar_has_segments() {
      for pending in PREFIXES.map(Some).into_iter().chain([None]) {
         for mode in [Mode::Normal, Mode::Insert] {
            assert!(hints(mode, pending).len() <= MAX_HINTS, "{mode:?} {pending:?}");
         }
      }
   }

   #[test]
   fn insert_hint_is_the_key_back_to_normal() {
      let after = step(Mode::Insert, None, false, Key::Escape);
      assert_eq!(after.mode, Mode::Normal);
   }

   #[test]
   fn single_bindings_split_alternatives_and_their_text() {
      let single = single_bindings();
      let find = |keys: &str| {
         single
            .iter()
            .find(|(bound, _)| bound == keys)
            .map(|(_, does)| does.as_str())
      };
      assert_eq!(find("k"), Some("cursor up a message"));
      assert_eq!(find("u"), Some("scroll the messages up a page"));
      assert_eq!(find("G"), Some("newest message"));
      assert_eq!(find("g g"), Some("oldest message"));
      assert_eq!(find("Ctrl-d"), Some("scroll down half a page"));
      assert_eq!(find("Space v d"), Some("deafen"));
      assert_eq!(find("/"), Some("search (then type)"));
      assert_eq!(find("Space s s"), Some("search (then type)"));
   }
}
