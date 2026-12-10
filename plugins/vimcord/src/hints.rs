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
   // No space left before the `;` that followed an aside (`type (INSERT); …`).
   out.split_whitespace().collect::<Vec<_>>().join(" ").replace(" ;", ";")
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

/// One key that may follow a prefix: the key, what it does (for a key that
/// starts a longer sequence, what those sequences do, joined by ` / `), and
/// that sequence's group name, if it starts one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NextKey {
   pub key:   String,
   pub does:  String,
   pub group: Option<&'static str>,
}

/// The name of each group of sequences, by the keys that start it, as the
/// which-key box marks it (`+voice`). A group missing here shows what its
/// sequences do instead, which a test forbids.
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

/// The keys that may follow `prefix` and what each does, in [`BINDINGS`]'
/// order.
pub fn next_keys(prefix: Prefix) -> Vec<NextKey> {
   let Some(label) = pending_label(Some(prefix)) else {
      return Vec::new();
   };
   keys_after(label)
}

/// The keys that may follow the keys `label` and what each does, in
/// [`BINDINGS`]' order; with an empty `label`, the keys typed first.
fn keys_after(label: &str) -> Vec<NextKey> {
   let start = if label.is_empty() { String::new() } else { format!("{label} ") };
   let longer_keys = |next: &str| {
      if label.is_empty() { next.to_owned() } else { format!("{label} {next}") }
   };
   let mut keys_out: Vec<NextKey> = Vec::new();
   for (keys, does) in single_bindings() {
      let Some(rest) = keys.strip_prefix(&start) else {
         continue;
      };
      let (next, longer) = match rest.split_once(' ') {
         Some((next, _)) => (next.to_owned(), true),
         None => (rest.to_owned(), false),
      };
      let does = short(&does);
      match keys_out.iter_mut().find(|known| known.key == next) {
         Some(known) if !known.does.split(" / ").any(|one| one == does) => {
            known.does = format!("{} / {does}", known.does);
         },
         Some(_) => {},
         None => {
            let group = if longer { group_name(&longer_keys(&next)) } else { None };
            keys_out.push(NextKey { key: next, does, group });
         },
      }
   }
   keys_out
}

/// The keys that may follow `prefix` as status bar hints. A key that starts a
/// longer sequence (`v` after `Space`) does what the sequences it starts do,
/// joined by ` / `.
fn prefix_hints(prefix: Prefix) -> Vec<Hint> {
   next_keys(prefix)
      .into_iter()
      .map(|next| Hint {
         keys: next.key,
         does: next.does,
      })
      .collect()
}

/// One line of the which-key box: a key and what it does, or `+name` for a
/// key that starts a group of sequences.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KeyRow {
   pub key:   String,
   pub does:  String,
   pub group: bool,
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
   let rows = next_keys(prefix).into_iter().map(key_row).collect();
   Some((title, rows))
}

/// The box's row for `next`: what it does, or `+name` for a group.
fn key_row(next: NextKey) -> KeyRow {
   match next.group {
      Some(name) => KeyRow {
         key:   next.key,
         does:  format!("+{name}"),
         group: true,
      },
      None => KeyRow {
         key:   next.key,
         does:  next.does,
         group: false,
      },
   }
}

/// One group in the box `?` opens: its title and a row for each key in it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KeyGroup {
   pub title: String,
   pub rows:  Vec<KeyRow>,
}

/// The title of the box's first group, the keys typed with nothing pending.
pub const NORMAL_TITLE: &str = "NORMAL";

/// What `?` does in the box it opens.
const QUESTION_DOES: &str = "show / hide these keys";

/// The prefixes the box `?` opens lists after the keys typed first, in its
/// order: Space, g, the brackets, y and z, then the groups after Space.
const ALL_PREFIXES: [Prefix; 8] = [
   Prefix::Space,
   Prefix::G,
   Prefix::Next,
   Prefix::Prev,
   Prefix::Y,
   Prefix::Z,
   Prefix::SpaceS,
   Prefix::SpaceV,
];

/// Every NORMAL binding for the box `?` opens, grouped by prefix: first the
/// keys typed with nothing pending (a prefix among them shows its `+name`),
/// then a group for each prefix, titled like the box after that prefix.
pub fn all_keys() -> Vec<KeyGroup> {
   let rows = keys_after("")
      .into_iter()
      .map(key_row)
      .map(|row| {
         // [`BINDINGS`] says `this page`, for the page shown where the box
         // cannot be; `?` again closes the box.
         if row.key == "?" { KeyRow { does: QUESTION_DOES.to_owned(), ..row } } else { row }
      })
      .collect();
   let first = KeyGroup {
      title: NORMAL_TITLE.to_owned(),
      rows,
   };
   let prefixed = ALL_PREFIXES.into_iter().filter_map(|prefix| {
      which_key(Some(prefix)).map(|(title, rows)| KeyGroup { title, rows })
   });
   std::iter::once(first).chain(prefixed).collect()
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

/// [`all_keys`] in columns: groups share a column while their titles and rows
/// fit in `max_lines` lines; a longer group stands alone (the box goes on
/// beside a column that is too long). The box lays its own grid now, so only
/// the tests read every binding through it.
#[cfg(test)]
pub fn all_keys_columns(max_lines: usize) -> Vec<Vec<KeyGroup>> {
   let mut columns: Vec<Vec<KeyGroup>> = Vec::new();
   let mut used = 0;
   for group in all_keys() {
      let lines = group.rows.len() + 1;
      match columns.last_mut() {
         Some(column) if used + lines <= max_lines => {
            column.push(group);
            used += lines;
         },
         _ => {
            columns.push(vec![group]);
            used = lines;
         },
      }
   }
   columns
}

/// [`all_keys_columns`] as lines, a column's groups one after another and
/// `|` between columns, `Space  +leader` for a title and `v → +voice` for a
/// row, for the tests.
#[cfg(test)]
pub fn all_keys_text(max_lines: usize) -> Vec<String> {
   let mut out = Vec::new();
   for (index, column) in all_keys_columns(max_lines).iter().enumerate() {
      if index > 0 {
         out.push("|".to_owned());
      }
      for group in column {
         out.push(group.title.clone());
         out.extend(group.rows.iter().map(|row| format!("{} → {}", row.key, row.does)));
      }
   }
   out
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
         "g oldest message / first row in a list  ·  d go to the message it replies to  ·  i first unread message  ·  \
          x open the message's first link  ·  t next server  ·  T previous server"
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
         "Space quick switcher  ·  f quick switcher  ·  s search / search everywhere  ·  i inbox  \
          ·  n inbox  ·  p pins  ·  m \
          show / hide members  ·  a attach a file  ·  r mark the server read  ·  v mute / \
          deafen  ·  , Discord settings  ·  ` between the last server and your DMs"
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
      assert_eq!(
         hints_text(Mode::Normal, Some(Prefix::SpaceS)),
         "s search  ·  g search everywhere"
      );
      assert_eq!(
         hints_text(Mode::Normal, Some(Prefix::Z)),
         "z scroll the cursor's message to the middle  ·  t scroll the cursor's message to the \
          top  ·  b scroll the cursor's message to the bottom"
      );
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
   fn which_key_after_space_lists_its_keys_and_groups() {
      let (title, _) = which_key(Some(Prefix::Space)).expect("a box after Space");
      assert_eq!(title, "Space  +leader");
      assert_eq!(which_key_text(Some(Prefix::Space)), [
         "Space → quick switcher",
         "f → quick switcher",
         "s → +search",
         "i → inbox",
         "n → inbox",
         "p → pins",
         "m → show / hide members",
         "a → attach a file",
         "r → mark the server read",
         "v → +voice",
         ", → Discord settings",
         "` → between the last server and your DMs",
      ]);
   }

   #[test]
   fn which_key_after_z_lists_where_it_scrolls_the_message() {
      assert_eq!(which_key(Some(Prefix::Z)).expect("a box after z").0, "z  +align");
      assert_eq!(which_key_text(Some(Prefix::Z)), [
         "z → scroll the cursor's message to the middle",
         "t → scroll the cursor's message to the top",
         "b → scroll the cursor's message to the bottom",
      ]);
   }

   #[test]
   fn which_key_after_g_lists_its_keys() {
      let (title, _) = which_key(Some(Prefix::G)).expect("a box after g");
      assert_eq!(title, "g  +go");
      assert_eq!(which_key_text(Some(Prefix::G)), [
         "g → oldest message / first row in a list",
         "d → go to the message it replies to",
         "i → first unread message",
         "x → open the message's first link",
         "t → next server",
         "T → previous server",
      ]);
   }

   #[test]
   fn which_key_after_space_v_brackets_and_space_s() {
      assert_eq!(which_key(Some(Prefix::SpaceV)).expect("a box").0, "Space v  +voice");
      assert_eq!(which_key_text(Some(Prefix::SpaceV)), ["m → mute", "d → deafen"]);
      assert_eq!(which_key_text(Some(Prefix::SpaceS)), ["s → search", "g → search everywhere"]);
      assert_eq!(which_key_text(Some(Prefix::Next)), [
         "u → next unread channel",
         "m → next channel with a mention",
      ]);
      assert_eq!(which_key_text(Some(Prefix::Prev)), [
         "u → previous unread channel",
         "m → previous channel with a mention",
      ]);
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
   fn every_grouped_key_in_all_keys_shows_its_whole_sequence() {
      assert_eq!(sequence(NORMAL_TITLE, "j"), "j");
      assert_eq!(sequence("g  +go", "d"), "gd");
      assert_eq!(sequence("]  +next", "u"), "]u");
      assert_eq!(sequence("Space  +leader", "m"), "Space m");
      assert_eq!(sequence("Space s  +search", "g"), "Space s g");
      assert_eq!(sequence("z  +align", "t"), "zt");
      let keys = all_keys()
         .iter()
         .flat_map(|group| group.rows.iter().map(|row| sequence(&group.title, &row.key)))
         .collect::<Vec<_>>();
      for whole in ["gg", "gd", "]u", "[m", "yl", "zb", "Space s g", "Space v m", "?"] {
         assert!(keys.iter().any(|key| key == whole), "{whole} in {keys:?}");
      }
   }

   #[test]
   fn which_key_rows_match_the_status_bar_hints() {
      for prefix in PREFIXES {
         let (_, rows) = which_key(Some(prefix)).expect("a box");
         let hinted = hints(Mode::Normal, Some(prefix));
         assert_eq!(
            rows.iter().map(|row| &row.key).collect::<Vec<_>>(),
            hinted.iter().map(|hint| &hint.keys).collect::<Vec<_>>(),
            "{prefix:?}"
         );
      }
   }

   #[test]
   fn every_prefix_and_group_has_a_name() {
      for prefix in PREFIXES {
         let label = pending_label(Some(prefix)).expect("a label");
         assert!(group_name(label).is_some(), "{prefix:?} has no group name");
         for next in next_keys(prefix) {
            let after = step(Mode::Normal, Some(prefix), false, key_named(&next.key).expect("key"));
            if let Some(longer) = after.pending {
               assert!(next.group.is_some(), "{prefix:?} {next:?} starts {longer:?}");
            }
         }
      }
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
      assert_eq!(find("Space Space"), Some("quick switcher (then type)"));
      assert_eq!(find("Ctrl-k"), Some("quick switcher (then type)"));
   }

   #[test]
   fn question_mark_box_lists_every_binding_grouped_by_prefix_in_columns() {
      assert_eq!(all_keys_text(12), [
         "NORMAL",
         "i → type; Escape comes back",
         "a → type as i does",
         "A → type at the end of the message box",
         "I → type at the start of the message box",
         "o → type on a new line below",
         "O → type on a new line above",
         "j → cursor down a message",
         "k → cursor up a message",
         "G → newest message / last row in a list",
         "g → +go",
         "H → cursor to the top message on screen",
         "M → cursor to the middle message on screen",
         "L → cursor to the bottom message on screen",
         "z → +align",
         "Ctrl-e → scroll down a line",
         "Ctrl-y → scroll up a line",
         "Ctrl-d → scroll down half a page / 8 rows down in a list",
         "Ctrl-u → scroll up half a page / 8 rows up in a list",
         "Ctrl-f → scroll down a page",
         "Ctrl-b → scroll up a page",
         "d → scroll the messages down a page",
         "u → scroll the messages up a page",
         "r → reply with ping",
         "R → reply without ping",
         "e → edit your newest message",
         "x → delete the message",
         "y → +copy",
         "+ → react",
         "p → pin or unpin the message",
         "f → forward the message to a DM",
         "U → mark unread from the message",
         "Return → open the message's image or video, else its first link",
         "J → next channel",
         "K → previous channel",
         "] → +next",
         "[ → +previous",
         "1 → servers pane",
         "2 → channels pane",
         "3 → messages pane",
         "4 → members pane",
         "Tab → next pane",
         "Shift-Tab → previous pane",
         "Ctrl-h → pane to the left",
         "Ctrl-l → pane to the right",
         "l → open the ringed row",
         "Escape → back out: keys typed, list pane, reply, then mark the channel read",
         "Ctrl-i → forward",
         "Ctrl-o → back",
         "Space → +leader",
         "Ctrl-k → quick switcher",
         "/ → search",
         "? → show / hide these keys",
         "|",
         "Space  +leader",
         "Space → quick switcher",
         "f → quick switcher",
         "s → +search",
         "i → inbox",
         "n → inbox",
         "p → pins",
         "m → show / hide members",
         "a → attach a file",
         "r → mark the server read",
         "v → +voice",
         ", → Discord settings",
         "` → between the last server and your DMs",
         "|",
         "g  +go",
         "g → oldest message / first row in a list",
         "d → go to the message it replies to",
         "i → first unread message",
         "x → open the message's first link",
         "t → next server",
         "T → previous server",
         "]  +next",
         "u → next unread channel",
         "m → next channel with a mention",
         "|",
         "[  +previous",
         "u → previous unread channel",
         "m → previous channel with a mention",
         "y  +copy",
         "y → copy the message's text",
         "l → copy the message's link",
         "i → copy the message's ID",
         "z  +align",
         "z → scroll the cursor's message to the middle",
         "t → scroll the cursor's message to the top",
         "b → scroll the cursor's message to the bottom",
         "|",
         "Space s  +search",
         "s → search",
         "g → search everywhere",
         "Space v  +voice",
         "m → mute",
         "d → deafen",
      ]);
   }

   #[test]
   fn question_mark_box_has_a_row_for_every_binding() {
      let groups = all_keys();
      // Each row as the keys typed: the group's prefix, then the row's key.
      let mut typed = Vec::new();
      for group in &groups {
         let prefix = if group.title == NORMAL_TITLE {
            String::new()
         } else {
            let label = group.title.split("  +").next().expect("a label");
            format!("{label} ")
         };
         for row in group.rows.iter().filter(|row| !row.group) {
            typed.push(format!("{prefix}{}", row.key));
         }
      }
      for (keys, _) in single_bindings() {
         assert!(typed.contains(&keys), "{keys} is not in the ? box");
      }
      // A key with two rows (G in the messages pane and in a list) has one
      // row in the box, which says both.
      let mut keys = single_bindings().into_iter().map(|(keys, _)| keys).collect::<Vec<_>>();
      keys.sort();
      keys.dedup();
      assert_eq!(typed.len(), keys.len(), "{typed:?}");
      // Every group a row starts has a group of its own.
      for group in &groups {
         for row in group.rows.iter().filter(|row| row.group) {
            let name = &row.does;
            assert!(
               groups.iter().any(|other| other.title.ends_with(&format!("  {name}"))),
               "{name} has no group in the ? box"
            );
         }
      }
   }

   #[test]
   fn question_mark_box_columns_fit_or_hold_one_group() {
      for column in all_keys_columns(12) {
         let lines = column.iter().map(|group| group.rows.len() + 1).sum::<usize>();
         assert!(lines <= 12 || column.len() == 1, "{column:?}");
      }
      let flat = all_keys_columns(12).into_iter().flatten().collect::<Vec<_>>();
      assert_eq!(flat, all_keys());
   }
}
