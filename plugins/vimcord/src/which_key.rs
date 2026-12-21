//! The which-key box in the window's bottom right corner, above the status
//! bar, like the helix preset of LazyVim's: while a prefix waits it lists
//! each next key and what it does, a group of longer sequences marked
//! `+name`, under a title naming the keys typed so far (` g +go `) and over a
//! hint of how to close it. Its rows come from [`crate::hints::which_key`].

use std::cell::RefCell;

use sunbird_sdk::Slot;

use crate::{
   hints::{
      KeyRow,
      box_title,
      which_key,
   },
   keymap::Prefix,
   sunbird::plugin::{
      log::{
         Level,
         write,
      },
      ui::{
         Align,
         Component,
         Mounted,
         Node,
         Space,
         Stack,
         Text,
         TextStyle,
         UiError,
         mount,
      },
   },
};

/// The box's tags, past the status bar's and the keys page's.
const WHICH_KEY_TAG: u32 = 400;

/// A key's color, cyan as LazyVim's which-key draws keys.
pub const KEY_COLOR: u32 = 0x56_B6_C2;

/// A group's `+name`, in purple, apart from the keys and what they do.
pub const GROUP_COLOR: u32 = 0xC6_78_DD;

/// The hint for Escape, which closes either box.
pub const CLOSE_HINT: (&str, &str) = ("<esc>", "close");

/// The hints in the box's bottom border, each key then what it does:
/// Backspace takes back the last key typed (after one key, it closes too).
const PREFIX_HINTS: [(&str, &str); 2] = [CLOSE_HINT, ("<bs>", "back")];

/// The box while it shows, with the nodes in it, for the prefix it shows.
struct Shown {
   prefix:   Prefix,
   _nodes:   Vec<Node>,
   _mounted: Mounted,
}

thread_local! {
   static SHOWN: RefCell<Option<Shown>> = const { RefCell::new(None) };
   /// Whether the host refused the box, said once in the log.
   static REFUSED: RefCell<bool> = const { RefCell::new(false) };
}

fn text(value: String, style: TextStyle, color: Option<u32>) -> Component {
   Component::Text(Text { value, style, color })
}

/// A box's empty column, `tag` for its nodes from `tag` to `tag + 5`.
pub fn column(tag: u32) -> Result<Node, UiError> {
   Node::create(tag, &Component::Column(Stack {
      gap:   Space::None,
      align: Align::Start,
      wrap:  false,
   }))
}

/// Adds the title (a heading, which the box sets into its top border).
pub fn add_title(
   column: &Node,
   tag: u32,
   title: String,
   nodes: &mut Vec<Node>,
) -> Result<(), UiError> {
   let heading = Node::create(tag + 1, &text(title, TextStyle::Heading, None))?;
   column.insert(&heading, None);
   nodes.push(heading);
   Ok(())
}

/// Adds one entry of the grid: `key` (a label, the box's key) in
/// [`KEY_COLOR`], then what it does, a group's `+name` in [`GROUP_COLOR`].
pub fn add_entry(
   column: &Node,
   tag: u32,
   key: String,
   row: &KeyRow,
   nodes: &mut Vec<Node>,
) -> Result<(), UiError> {
   let line = Node::create(tag + 2, &Component::Row(Stack {
      gap:   Space::None,
      align: Align::Center,
      wrap:  false,
   }))?;
   let key = Node::create(tag + 3, &text(key, TextStyle::Label, Some(KEY_COLOR)))?;
   let color = row.group.then_some(GROUP_COLOR);
   let does = Node::create(tag + 4, &text(row.does.clone(), TextStyle::Body, color))?;
   line.insert(&key, None);
   line.insert(&does, None);
   column.insert(&line, None);
   nodes.extend([line, key, does]);
   Ok(())
}

/// Adds the hints (muted texts, which the box sets into its bottom border).
pub fn add_hints(
   column: &Node,
   tag: u32,
   hints: &[(&str, &str)],
   nodes: &mut Vec<Node>,
) -> Result<(), UiError> {
   for (key, does) in hints {
      for (value, color) in [(*key, Some(KEY_COLOR)), (*does, None)] {
         let hint = Node::create(tag + 5, &text(value.to_owned(), TextStyle::Muted, color))?;
         column.insert(&hint, None);
         nodes.push(hint);
      }
   }
   Ok(())
}

/// The box's column for `title` and `rows`, with every node in it.
fn build(title: &str, rows: &[KeyRow]) -> Result<(Node, Vec<Node>), UiError> {
   let column = column(WHICH_KEY_TAG)?;
   let mut nodes = Vec::new();
   add_title(&column, WHICH_KEY_TAG, box_title(title), &mut nodes)?;
   for row in rows {
      add_entry(&column, WHICH_KEY_TAG, row.key.clone(), row, &mut nodes)?;
   }
   add_hints(&column, WHICH_KEY_TAG, &PREFIX_HINTS, &mut nodes)?;
   Ok((column, nodes))
}

/// Shows the box for `pending`, or hides it while nothing waits. Where the
/// host has no box, the status bar's hints still show the next keys.
pub fn show_for(pending: Option<Prefix>) {
   if SHOWN.with_borrow(|shown| shown.as_ref().map(|shown| shown.prefix) == pending) {
      return;
   }
   SHOWN.set(None);
   let Some((title, rows)) = which_key(pending) else {
      return;
   };
   let Some(prefix) = pending else {
      return;
   };
   let shown = build(&title, &rows).and_then(|(column, mut nodes)| {
      let mounted = mount(Slot::WhichKey.name(), &column)?;
      nodes.push(column);
      Ok(Shown {
         prefix,
         _nodes: nodes,
         _mounted: mounted,
      })
   });
   match shown {
      Ok(shown) => SHOWN.set(Some(shown)),
      Err(err) => {
         if !REFUSED.replace(true) {
            write(Level::Info, &format!("no which-key box: {}", err.name()));
         }
      },
   }
}
