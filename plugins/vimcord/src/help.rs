//! What `?` opens: the which-key box listing every NORMAL binding, each
//! prefixed one with its whole sequence (`gd`, `Space s g`), or the bindings
//! page where the host has no box.

use std::cell::RefCell;

use sunbird_sdk::Slot;

use crate::{
   hints::{
      KeyGroup,
      NORMAL_TITLE,
      all_keys,
      sequence,
   },
   keymap,
   which_key::{
      CLOSE_HINT,
      add_entry,
      add_hints,
      add_title,
      column,
   },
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
         open_page,
         scroll_which_key,
      },
   },
};

/// What `?` opened, while it is open.
enum Open {
   /// The which-key box, with the nodes in it, which it only holds weakly.
   Box {
      _nodes:   Vec<Node>,
      _mounted: Mounted,
   },
   /// The bindings page, where the host has no box.
   Page(#[allow(dead_code, reason = "held so the page stays up")] Mounted),
}

thread_local! {
   static HELP: RefCell<Option<Open>> = const { RefCell::new(None) };
}

/// The bindings page's root tag, which gets `dismissed`; its intro and code block follow it.
pub const HELP_TAG: u32 = 300;

/// The tags of the box `?` opens, past the status bar's, the keys page's and
/// the prefix box's.
const ALL_KEYS_TAG: u32 = 500;

/// The hints in the box's bottom border: Escape and `?` both close it, and
/// Ctrl-d and Ctrl-u scroll its column, which is taller than the box shows.
const HELP_HINTS: [(&str, &str); 3] = [CLOSE_HINT, ("?", "close"), ("<c-d>/<c-u>", "scroll")];

/// How far Ctrl-d scrolls the box: half the lines it shows, as in LazyVim.
const HALF_PAGE: f64 = 0.5;

fn text(value: String, style: TextStyle, color: Option<u32>) -> Component {
   Component::Text(Text { value, style, color })
}

/// The box's column for `groups`: titled NORMAL, every binding an entry of
/// its grid, with every node in it.
fn build_box(groups: &[KeyGroup]) -> Result<(Node, Vec<Node>), UiError> {
   let root = column(ALL_KEYS_TAG)?;
   let mut nodes = Vec::new();
   add_title(&root, ALL_KEYS_TAG, NORMAL_TITLE.to_owned(), &mut nodes)?;
   for group in groups {
      for row in &group.rows {
         add_entry(&root, ALL_KEYS_TAG, sequence(&group.title, &row.key), row, &mut nodes)?;
      }
   }
   add_hints(&root, ALL_KEYS_TAG, &HELP_HINTS, &mut nodes)?;
   Ok((root, nodes))
}

/// The which-key box with every binding, or why the host refused it.
fn open_box() -> Result<Open, UiError> {
   let (root, mut nodes) = build_box(&all_keys())?;
   let mounted = mount(Slot::WhichKey.name(), &root)?;
   nodes.push(root);
   Ok(Open::Box {
      _nodes:   nodes,
      _mounted: mounted,
   })
}

/// The page listing every binding in one code block.
fn open_keys_page() -> Result<Open, UiError> {
   let root = Node::create(HELP_TAG, &Component::Column(Stack {
      gap:   Space::Sm,
      align: Align::Stretch,
      wrap:  false,
   }))?;
   let intro = "In NORMAL. Every other printable key does nothing; Escape, Enter, Tab, the arrows \
                and Ctrl or Alt chords other than Ctrl-o and Ctrl-i reach Discord.";
   root.insert(&Node::create(HELP_TAG + 1, &text(intro.to_owned(), TextStyle::Body, None))?, None);
   // One code block, the keys in a column, so every binding fits at once.
   let block = text(keymap::bindings_text(), TextStyle::Code, None);
   root.insert(&Node::create(HELP_TAG + 2, &block)?, None);
   open_page("vimcord keys", &root).map(Open::Page)
}

/// Opens the which-key box with every binding (`?`), or the bindings page
/// where the host has no box, or leaves the open one be.
pub fn show_help() {
   if is_open() {
      return;
   }
   let opened = open_box().or_else(|err| {
      write(Level::Info, &format!("no which-key box for ?, opening the keys page: {}", err.name()));
      open_keys_page()
   });
   match opened {
      Ok(open) => HELP.set(Some(open)),
      Err(err) => write(Level::Warn, &format!("cannot open the keys page: {}", err.name())),
   }
}

/// Forgets the bindings page once it is dismissed.
pub fn closed() {
   HELP.set(None);
}

/// Whether the box or page `?` opened is open.
pub fn is_open() -> bool {
   HELP.with_borrow(Option::is_some)
}

/// Whether `?` opened the which-key box, not the bindings page.
pub fn box_open() -> bool {
   HELP.with_borrow(|open| matches!(open, Some(Open::Box { .. })))
}

/// Scrolls the box `?` opened half its lines down (Ctrl-d) or up (Ctrl-u).
pub fn scroll(down: bool) {
   let pages = if down { HALF_PAGE } else { -HALF_PAGE };
   if let Err(err) = scroll_which_key(pages) {
      write(Level::Warn, &format!("cannot scroll the which-key box: {}", err.name()));
   }
}

/// Closes the box or page (Escape or `?` while it is open): dropping it takes
/// it down.
pub fn close() {
   let open = HELP.take();
   drop(open);
}
