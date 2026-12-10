//! The key hints on the status bar and the rows of the which-key boxes, like
//! which-key: a few main keys in NORMAL, the next keys of a waiting prefix
//! and what each does, and Escape in INSERT. Every row comes from [`LABELS`],
//! one to three words each (the rule is in FEEL.md), which the tests check
//! against the keymap's own [`step`](crate::keymap::step) and [`BINDINGS`]
//! table, so they cannot drift from the keys. No host calls, so it tests on
//! the host (`cargo test -p vimcord-host-tests`).

#[cfg(test)]
use crate::keymap::BINDINGS;
use crate::keymap::{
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
/// [`LABELS`]' top-level keys, which the tests check.
const NORMAL_HINTS: &[(&str, &str)] = &[
   ("i", "type"),
   ("j/k", "down/up"),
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

/// One row of a which-key box: the keys typed before it (`group`, empty at
/// the top level, `Space v` after Space v), the keys it shows (`keys`, a pair
/// as `Ctrl-i/o`, see [`typed_keys`]) and what they do in one to three words,
/// a pair's words in the keys' order (`forward/back`), or a group's `+name`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Label {
   pub group: &'static str,
   pub keys:  &'static str,
   pub does:  &'static str,
}

const fn label(group: &'static str, keys: &'static str, does: &'static str) -> Label {
   Label { group, keys, does }
}

/// Every row of the which-key boxes, in each box's order: the top level
/// (single keys and `+groups` only), then each group's keys after its prefix.
/// One row per action: keys that do one thing, or a pair of opposites, share
/// a row.
pub const LABELS: &[Label] = &[
   label("", "i/a", "type"),
   label("", "A/I", "type end/start"),
   label("", "o/O", "new line below/above"),
   label("", "j/k", "down/up"),
   label("", "G", "newest"),
   label("", "g", "+go"),
   label("", "H/M/L", "top/mid/bottom"),
   label("", "z", "+align"),
   label("", "Ctrl-e/y", "line down/up"),
   label("", "Ctrl-d/u", "half page down/up"),
   label("", "Ctrl-f/b", "page down/up"),
   label("", "d/u", "screen down/up"),
   label("", "r/R", "reply/no ping"),
   label("", "e", "edit last"),
   label("", "x", "delete"),
   label("", "y", "+copy"),
   label("", "+", "react"),
   label("", "p", "pin"),
   label("", "f", "forward to DM"),
   label("", "U", "mark unread"),
   label("", "Return", "open"),
   label("", "J/K", "channel next/prev"),
   label("", "]", "+next"),
   label("", "[", "+previous"),
   label("", "1-4", "panes"),
   label("", "Tab/S-Tab", "pane next/prev"),
   label("", "Ctrl-h/l", "pane left/right"),
   label("", "l", "open row"),
   label("", "Escape", "back out"),
   label("", "Ctrl-i/o", "forward/back"),
   label("", "Space", "+leader"),
   label("", "Ctrl-k", "quick switcher"),
   label("", "/", "search"),
   label("", "?", "all keys"),
   label("Space", "Space/f", "quick switcher"),
   label("Space", "s", "+search"),
   label("Space", "i/n", "inbox"),
   label("Space", "p", "pins"),
   label("Space", "m", "members"),
   label("Space", "a", "attach"),
   label("Space", "r", "mark read"),
   label("Space", "v", "+voice"),
   label("Space", ",", "settings"),
   label("Space", "`", "toggle DMs"),
   label("g", "g", "oldest"),
   label("g", "d", "replied message"),
   label("g", "i", "first unread"),
   label("g", "x", "open link"),
   label("g", "t/T", "server next/prev"),
   label("]", "u", "unread"),
   label("]", "m", "mention"),
   label("[", "u", "unread"),
   label("[", "m", "mention"),
   label("y", "y", "text"),
   label("y", "l", "link"),
   label("y", "i", "ID"),
   label("z", "z", "middle"),
   label("z", "t", "top"),
   label("z", "b", "bottom"),
   label("Space s", "s", "this server"),
   label("Space s", "g", "everywhere"),
   label("Space v", "m", "mute"),
   label("Space v", "d", "deafen"),
];

/// Each key a row's `keys` stands for, as typed after its group: `Ctrl-i/o`
/// is Ctrl-i and Ctrl-o, `Tab/S-Tab` is Tab and Shift-Tab, `1-4` is 1, 2, 3
/// and 4, and `/` is the slash key itself. The tests check each against the
/// keymap.
#[cfg(test)]
pub fn typed_keys(keys: &str) -> Vec<String> {
   if keys == "/" {
      return vec![keys.to_owned()];
   }
   if let Some((from, to)) = keys.split_once('-')
      && let (Ok(from), Ok(to)) = (from.parse::<u8>(), to.parse::<u8>())
   {
      return (from..=to).map(|digit| digit.to_string()).collect();
   }
   let mut parts = keys.split('/');
   let first = parts.next().unwrap_or(keys);
   let ctrl = first.starts_with("Ctrl-");
   std::iter::once(first.to_owned())
      .chain(parts.map(|part| match part.strip_prefix("S-") {
         Some(key) => format!("Shift-{key}"),
         None if ctrl => format!("Ctrl-{part}"),
         None => part.to_owned(),
      }))
      .collect()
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

/// The name of each group of sequences, by the keys that start it, as the
/// which-key box marks it (`+voice`). The tests check that [`LABELS`] marks
/// each group's starting key with this name.
const GROUPS: &[(&str, &str)] = &[
   ("g", "go"),
   ("y", "copy"),
   ("z", "align"),
   ("]", "next"),
   ("[", "previous"),
   ("Space", "leader"),
   ("Space v", "voice"),
   ("Space s", "search"),
];

/// The group name of the sequences that start with `keys`.
fn group_name(keys: &str) -> Option<&'static str> {
   GROUPS.iter().find(|(start, _)| *start == keys).map(|(_, name)| *name)
}

/// The keys that may follow `prefix` as status bar hints, the same rows as
/// its which-key box.
fn prefix_hints(prefix: Prefix) -> Vec<Hint> {
   let Some(label) = pending_label(Some(prefix)) else {
      return Vec::new();
   };
   rows_after(label)
      .into_iter()
      .map(|row| Hint {
         keys: row.key,
         does: row.does,
      })
      .collect()
}

/// One line of the which-key box: the keys and what they do, or `+name` for a
/// key that starts a group of sequences.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KeyRow {
   pub key:   String,
   pub does:  String,
   pub group: bool,
}

/// The rows of [`LABELS`] after the keys `group`, in order; with an empty
/// `group`, the top level.
fn rows_after(group: &str) -> Vec<KeyRow> {
   LABELS
      .iter()
      .filter(|label| label.group == group)
      .map(|label| KeyRow {
         key:   label.keys.to_owned(),
         does:  label.does.to_owned(),
         group: label.does.starts_with('+'),
      })
      .collect()
}

/// The which-key box while `pending` waits: its title (the keys typed so far
/// and their group's name, `Space v  +voice`) and a row for each next key.
/// Nothing while no prefix waits, which hides the box.
pub fn which_key(pending: Option<Prefix>) -> Option<(String, Vec<KeyRow>)> {
   let prefix = pending?;
   let label = pending_label(Some(prefix))?;
   let title = match group_name(label) {
      Some(name) => format!("{label}  +{name}"),
      None => label.to_owned(),
   };
   Some((title, rows_after(label)))
}

/// One group in the box `?` opens: its title and a row for each key in it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KeyGroup {
   pub title: String,
   pub rows:  Vec<KeyRow>,
}

/// The title of the box's first group, the keys typed with nothing pending.
pub const NORMAL_TITLE: &str = "NORMAL";

/// The box `?` opens: the top level only, single keys and each prefix as its
/// `+name`. A prefix's own keys show in its box once it is typed.
pub fn all_keys() -> Vec<KeyGroup> {
   vec![KeyGroup {
      title: NORMAL_TITLE.to_owned(),
      rows:  rows_after(""),
   }]
}

/// The which-key box's title for a [`which_key`] title: `g +go`, one space
/// between the keys and the group's name as LazyVim writes it.
pub fn box_title(title: &str) -> String {
   title.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// The whole sequence for `key` in the [`all_keys`] group titled `title`: the
/// key alone in the first group, else after the group's keys, run together
/// after one key (`gd`, `]u`) and a space apart after a word (`Space m`,
/// `Space s g`).
pub fn sequence(title: &str, key: &str) -> String {
   if title == NORMAL_TITLE {
      return key.to_owned();
   }
   let keys = title.split_once("  +").map_or(title, |(keys, _)| keys);
   if keys.chars().count() == 1 { format!("{keys}{key}") } else { format!("{keys} {key}") }
}

/// [`which_key`]'s rows, one line each, `v → +voice`, for the tests.
#[cfg(test)]
pub fn which_key_text(pending: Option<Prefix>) -> Vec<String> {
   which_key(pending)
      .map(|(_, rows)| rows.iter().map(|row| format!("{} → {}", row.key, row.does)).collect())
      .unwrap_or_default()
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
   /// The hint as its status bar segment shows it: `t/T server next/prev`.
   pub fn label(&self) -> String {
      format!("{} {}", self.keys, self.does)
   }
}

/// [`hints`] in one line, `i type  ·  j/k down/up  ·  …`, as the status bar
/// shows them side by side.
#[cfg(test)]
pub fn hints_text(mode: Mode, pending: Option<Prefix>) -> String {
   hints(mode, pending)
      .iter()
      .map(Hint::label)
      .collect::<Vec<_>>()
      .join(SEPARATOR)
}

/// [`BINDINGS`] with each entry's alternatives on their own: `j / k` is `j`
/// and `k`, `/ or Space s s` is `/` and `Space s s`, `Space Space, Space f or
/// Ctrl-k` is all three, each as typed.
#[cfg(test)]
pub fn single_bindings() -> Vec<String> {
   BINDINGS
      .iter()
      .flat_map(|(keys, _)| crate::keymap::binding_keys(keys))
      .map(str::to_owned)
      .collect()
}

#[cfg(test)]
mod tests {
   use super::*;
   use crate::keymap::{
      Key,
      Pane,
      step,
      step_in,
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
         "Ctrl-k" => Key::CtrlK,
         "e" => Key::E,
         "f" => Key::F,
         "y" => Key::Y,
         "l" => Key::L,
         "R" => Key::ShiftR,
         "U" => Key::ShiftU,
         "+" => Key::Plus,
         "H" => Key::ShiftH,
         "M" => Key::ShiftM,
         "L" => Key::ShiftL,
         "z" => Key::Z,
         "o" => Key::O,
         "n" => Key::N,
         "b" => Key::B,
         "Ctrl-h" => Key::CtrlH,
         "Ctrl-l" => Key::CtrlL,
         "A" => Key::ShiftA,
         "I" => Key::ShiftI,
         "O" => Key::ShiftO,
         "1" => Key::One,
         "2" => Key::Two,
         "3" => Key::Three,
         "4" => Key::Four,
         "Tab" => Key::Tab,
         "Shift-Tab" => Key::ShiftTab,
         "Escape" => Key::Escape,
         "Return" => Key::Enter,
         _ => return None,
      })
   }

   /// Whether `key` after `pending` in NORMAL does anything at all, in the
   /// messages pane or the servers pane (where `3` picks a pane).
   fn acts(pending: Option<Prefix>, key: Key) -> bool {
      [Pane::Messages, Pane::Servers].into_iter().any(|pane| {
         let after = step_in(pane, Mode::Normal, pending, false, false, key);
         !after.sends.is_empty()
            || after.cursor.is_some()
            || after.pending.is_some()
            || after.help
            || after.act.is_some()
            || after.mode != Mode::Normal
            || after.pane != pane
      })
   }

   const PREFIXES: [Prefix; 8] = [
      Prefix::Z,
      Prefix::G,
      Prefix::Space,
      Prefix::Next,
      Prefix::Prev,
      Prefix::SpaceV,
      Prefix::SpaceS,
      Prefix::Y,
   ];

   /// The keys typed before a group's rows: none at the top level.
   fn pending_for(group: &str) -> Option<Prefix> {
      if group.is_empty() {
         return None;
      }
      let prefix = PREFIXES
         .into_iter()
         .find(|prefix| pending_label(Some(*prefix)) == Some(group));
      Some(prefix.unwrap_or_else(|| panic!("no prefix for the group {group:?}")))
   }

   /// Each key a group's rows show, as typed after the group.
   fn typed_in(group: &str) -> Vec<String> {
      LABELS
         .iter()
         .filter(|label| label.group == group)
         .flat_map(|label| typed_keys(label.keys))
         .collect()
   }

   /// Every group of [`LABELS`], the top level first.
   fn groups() -> Vec<&'static str> {
      let mut out: Vec<&str> = Vec::new();
      for label in LABELS {
         if !out.contains(&label.group) {
            out.push(label.group);
         }
      }
      out
   }

   #[test]
   fn typed_keys_spell_out_pairs_ranges_and_the_slash() {
      assert_eq!(typed_keys("Ctrl-i/o"), ["Ctrl-i", "Ctrl-o"]);
      assert_eq!(typed_keys("Tab/S-Tab"), ["Tab", "Shift-Tab"]);
      assert_eq!(typed_keys("H/M/L"), ["H", "M", "L"]);
      assert_eq!(typed_keys("1-4"), ["1", "2", "3", "4"]);
      assert_eq!(typed_keys("/"), ["/"]);
      assert_eq!(typed_keys("Space/f"), ["Space", "f"]);
      assert_eq!(typed_keys("Return"), ["Return"]);
   }

   #[test]
   fn every_label_is_one_to_three_words_without_its_group_name_or_an_ellipsis() {
      for label in LABELS {
         let words = label.does.split_whitespace().count();
         assert!((1..=3).contains(&words), "{label:?} has {words} words");
         assert!(!label.does.contains('…') && !label.does.contains("..."), "{label:?}");
         if let Some(name) = group_name(label.group) {
            assert!(
               !label.does.to_lowercase().contains(name),
               "{label:?} repeats its group's name {name}"
            );
         }
      }
      for (keys, does) in NORMAL_HINTS.iter().chain(INSERT_HINTS) {
         assert!((1..=3).contains(&does.split_whitespace().count()), "{keys} {does}");
      }
   }

   #[test]
   fn pairs_share_one_row_with_their_words_in_the_keys_order() {
      let shown = which_key_text_for("");
      for row in [
         "Ctrl-i/o → forward/back",
         "j/k → down/up",
         "Ctrl-e/y → line down/up",
         "Ctrl-d/u → half page down/up",
         "Ctrl-f/b → page down/up",
         "J/K → channel next/prev",
         "Tab/S-Tab → pane next/prev",
         "Ctrl-h/l → pane left/right",
         "r/R → reply/no ping",
         "i/a → type",
         "H/M/L → top/mid/bottom",
         "1-4 → panes",
      ] {
         assert!(shown.iter().any(|line| line == row), "{row} not in {shown:?}");
      }
      // A row's words split by `/` as its keys do, or one word stands for
      // all of them (`i/a → type`).
      for label in LABELS {
         let keys = typed_keys(label.keys).len();
         let slashed = label.does.split_whitespace().filter(|word| word.contains('/'));
         for word in slashed {
            assert_eq!(word.split('/').count(), keys, "{label:?}");
         }
      }
   }

   /// A group's rows as `keys → does`, the top level for an empty `group`.
   fn which_key_text_for(group: &str) -> Vec<String> {
      rows_after(group)
         .iter()
         .map(|row| format!("{} → {}", row.key, row.does))
         .collect()
   }

   #[test]
   fn each_box_has_one_row_per_action_and_one_row_per_key() {
      for group in groups() {
         let rows = rows_after(group);
         for (index, row) in rows.iter().enumerate() {
            assert!(
               rows[..index].iter().all(|other| other.does != row.does),
               "{group:?} lists {:?} twice",
               row.does
            );
         }
         let mut typed = typed_in(group);
         let count = typed.len();
         typed.sort();
         typed.dedup();
         assert_eq!(typed.len(), count, "{group:?} lists a key twice");
      }
   }

   #[test]
   fn the_top_level_lists_only_single_keys_and_groups() {
      for label in LABELS.iter().filter(|label| label.group.is_empty()) {
         for key in typed_keys(label.keys) {
            assert!(!key.contains(' '), "{label:?} is a sequence");
            let after = step(Mode::Normal, None, false, key_named(&key).expect("a key"));
            assert_eq!(after.pending.is_some(), label.does.starts_with('+'), "{label:?}");
         }
      }
      let all = all_keys();
      assert_eq!(all.len(), 1);
      assert_eq!(all[0].rows, rows_after(""));
      assert!(all[0].rows.iter().all(|row| !row.key.contains(' ')));
   }

   #[test]
   fn every_label_names_keys_that_act_and_groups_by_their_name() {
      for label in LABELS {
         let pending = pending_for(label.group);
         for key in typed_keys(label.keys) {
            let named = key_named(&key).unwrap_or_else(|| panic!("{label:?} {key}"));
            assert!(acts(pending, named), "{label:?} {key} does nothing");
            let after = step(Mode::Normal, pending, false, named);
            if let Some(longer) = after.pending {
               let label_now = pending_label(Some(longer)).expect("a label");
               let name = group_name(label_now).expect("a group name");
               assert_eq!(label.does, format!("+{name}"), "{label:?}");
            }
         }
      }
   }

   #[test]
   fn every_key_that_acts_has_a_row() {
      for group in groups() {
         let pending = pending_for(group);
         let typed = typed_in(group);
         for key in Key::ALL {
            if (key == Key::Escape && pending.is_some()) || !acts(pending, key) {
               continue;
            }
            assert!(
               typed.iter().any(|name| key_named(name) == Some(key)),
               "{group:?} {key:?} has no row"
            );
         }
      }
   }

   #[test]
   fn every_binding_has_a_row() {
      for keys in single_bindings() {
         let (group, key) = keys.rsplit_once(' ').unwrap_or(("", &keys));
         // `g g` is in the g box, `Space Space` in the Space box.
         assert!(typed_in(group).iter().any(|typed| typed == key), "{keys} has no row");
      }
   }

   #[test]
   fn normal_shows_the_main_keys() {
      assert_eq!(
         hints_text(Mode::Normal, None),
         "i type  ·  j/k down/up  ·  Space keys  ·  ? all keys"
      );
      for (keys, _) in NORMAL_HINTS {
         for key in typed_keys(keys) {
            assert!(typed_in("").contains(&key), "{key}");
         }
      }
   }

   #[test]
   fn insert_shows_escape() {
      assert_eq!(hints_text(Mode::Insert, None), "Esc normal");
      assert_eq!(hints_text(Mode::Insert, Some(Prefix::G)), "Esc normal");
      let after = step(Mode::Insert, None, false, Key::Escape);
      assert_eq!(after.mode, Mode::Normal);
   }

   #[test]
   fn status_bar_hints_after_a_prefix_are_its_box_rows() {
      assert_eq!(
         hints_text(Mode::Normal, Some(Prefix::G)),
         "g oldest  ·  d replied message  ·  i first unread  ·  x open link  ·  t/T server next/prev"
      );
      assert_eq!(hints_text(Mode::Normal, Some(Prefix::Z)), "z middle  ·  t top  ·  b bottom");
      for prefix in PREFIXES {
         let (_, rows) = which_key(Some(prefix)).expect("a box");
         let hinted = hints(Mode::Normal, Some(prefix));
         assert_eq!(
            rows.iter().map(|row| format!("{} {}", row.key, row.does)).collect::<Vec<_>>(),
            hinted.iter().map(Hint::label).collect::<Vec<_>>(),
            "{prefix:?}"
         );
      }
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
   fn which_key_after_space_lists_its_keys_and_groups() {
      let (title, _) = which_key(Some(Prefix::Space)).expect("a box after Space");
      assert_eq!(title, "Space  +leader");
      assert_eq!(which_key_text(Some(Prefix::Space)), [
         "Space/f → quick switcher",
         "s → +search",
         "i/n → inbox",
         "p → pins",
         "m → members",
         "a → attach",
         "r → mark read",
         "v → +voice",
         ", → settings",
         "` → toggle DMs",
      ]);
   }

   #[test]
   fn which_key_after_z_g_y_and_the_brackets() {
      assert_eq!(which_key(Some(Prefix::Z)).expect("a box after z").0, "z  +align");
      assert_eq!(which_key_text(Some(Prefix::Z)), ["z → middle", "t → top", "b → bottom"]);
      assert_eq!(which_key(Some(Prefix::G)).expect("a box after g").0, "g  +go");
      assert_eq!(which_key_text(Some(Prefix::G)), [
         "g → oldest",
         "d → replied message",
         "i → first unread",
         "x → open link",
         "t/T → server next/prev",
      ]);
      assert_eq!(which_key_text(Some(Prefix::Y)), ["y → text", "l → link", "i → ID"]);
      assert_eq!(which_key_text(Some(Prefix::Next)), ["u → unread", "m → mention"]);
      assert_eq!(which_key_text(Some(Prefix::Prev)), ["u → unread", "m → mention"]);
   }

   #[test]
   fn which_key_after_space_v_and_space_s() {
      assert_eq!(which_key(Some(Prefix::SpaceV)).expect("a box").0, "Space v  +voice");
      assert_eq!(which_key_text(Some(Prefix::SpaceV)), ["m → mute", "d → deafen"]);
      assert_eq!(which_key_text(Some(Prefix::SpaceS)), ["s → this server", "g → everywhere"]);
   }

   #[test]
   fn which_key_is_hidden_with_nothing_pending() {
      assert_eq!(which_key(None), None);
   }

   #[test]
   fn box_titles_take_one_space_as_lazyvim_writes_them() {
      assert_eq!(box_title("g  +go"), "g +go");
      assert_eq!(box_title("Space v  +voice"), "Space v +voice");
      assert_eq!(box_title("z"), "z");
   }

   #[test]
   fn sequence_runs_one_key_prefixes_together() {
      assert_eq!(sequence(NORMAL_TITLE, "j"), "j");
      assert_eq!(sequence("g  +go", "d"), "gd");
      assert_eq!(sequence("Space  +leader", "m"), "Space m");
      assert_eq!(sequence("Space s  +search", "g"), "Space s g");
   }

   #[test]
   fn every_prefix_has_a_name() {
      for prefix in PREFIXES {
         let label = pending_label(Some(prefix)).expect("a label");
         assert!(group_name(label).is_some(), "{prefix:?} has no group name");
         assert!(!rows_after(label).is_empty(), "{prefix:?} has no rows");
      }
   }

   #[test]
   fn question_mark_box_lists_the_top_level() {
      assert_eq!(which_key_text_for(""), [
         "i/a → type",
         "A/I → type end/start",
         "o/O → new line below/above",
         "j/k → down/up",
         "G → newest",
         "g → +go",
         "H/M/L → top/mid/bottom",
         "z → +align",
         "Ctrl-e/y → line down/up",
         "Ctrl-d/u → half page down/up",
         "Ctrl-f/b → page down/up",
         "d/u → screen down/up",
         "r/R → reply/no ping",
         "e → edit last",
         "x → delete",
         "y → +copy",
         "+ → react",
         "p → pin",
         "f → forward to DM",
         "U → mark unread",
         "Return → open",
         "J/K → channel next/prev",
         "] → +next",
         "[ → +previous",
         "1-4 → panes",
         "Tab/S-Tab → pane next/prev",
         "Ctrl-h/l → pane left/right",
         "l → open row",
         "Escape → back out",
         "Ctrl-i/o → forward/back",
         "Space → +leader",
         "Ctrl-k → quick switcher",
         "/ → search",
         "? → all keys",
      ]);
   }
}
