//! What `?` opens: the which-key box listing every NORMAL binding, grouped by
//! prefix in columns, or the bindings page where the host has no box.

use std::cell::RefCell;

use sunbird_sdk::Slot;

use crate::{
   hints::{
      KeyGroup,
      all_keys_columns,
   },
   keymap,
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

/// The lines the box draws in a column before it goes on beside it.
const COLUMN_LINES: usize = 12;

/// The key blocks' color, NORMAL's blue, as in the prefix box.
const KEY_COLOR: u32 = 0x61_AF_EF;

/// A group's `+name`, in purple, as in the prefix box.
const GROUP_COLOR: u32 = 0xC6_78_DD;

fn text(value: String, style: TextStyle, color: Option<u32>) -> Component {
   Component::Text(Text { value, style, color })
}

/// The box's column for `columns`, a divider between two, with every node in it.
fn build_box(columns: &[Vec<KeyGroup>]) -> Result<(Node, Vec<Node>), UiError> {
   let root = Node::create(
      ALL_KEYS_TAG,
      &Component::Column(Stack {
         gap:   Space::None,
         align: Align::Start,
         wrap:  false,
      }),
   )?;
   let mut nodes = Vec::new();
   for (index, column) in columns.iter().enumerate() {
      if index > 0 {
         let divider = Node::create(ALL_KEYS_TAG + 1, &Component::Divider)?;
         root.insert(&divider, None);
         nodes.push(divider);
      }
      for group in column {
         let title = Node::create(
            ALL_KEYS_TAG + 2,
            &text(group.title.clone(), TextStyle::Body, None),
         )?;
         root.insert(&title, None);
         nodes.push(title);
         for one in &group.rows {
            let line = Node::create(
               ALL_KEYS_TAG + 3,
               &Component::Row(Stack {
                  gap:   Space::None,
                  align: Align::Center,
                  wrap:  false,
               }),
            )?;
            let key = Node::create(
               ALL_KEYS_TAG + 4,
               &text(one.key.clone(), TextStyle::Label, Some(KEY_COLOR)),
            )?;
            let color = one.group.then_some(GROUP_COLOR);
            let does =
               Node::create(ALL_KEYS_TAG + 5, &text(one.does.clone(), TextStyle::Body, color))?;
            line.insert(&key, None);
            line.insert(&does, None);
            root.insert(&line, None);
            nodes.extend([line, key, does]);
         }
      }
   }
   Ok((root, nodes))
}

/// The which-key box with every binding, or why the host refused it.
fn open_box() -> Result<Open, UiError> {
   let (root, mut nodes) = build_box(&all_keys_columns(COLUMN_LINES))?;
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

/// Closes the box or page (Escape or `?` while it is open): dropping it takes
/// it down.
pub fn close() {
   let open = HELP.take();
   drop(open);
}
