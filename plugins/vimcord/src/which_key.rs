//! The which-key box near the window's bottom right, above the status bar,
//! like LazyVim's: while a prefix waits it lists each next key and what it
//! does, a group of longer sequences marked `+name`. Its rows come from
//! [`crate::hints::which_key`].

use std::cell::RefCell;

use sunbird_sdk::Slot;

use crate::{
   hints::{
      KeyRow,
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

/// The key blocks' color, NORMAL's blue.
const KEY_COLOR: u32 = 0x61_AF_EF;

/// A group's `+name`, in purple as LazyVim draws groups.
const GROUP_COLOR: u32 = 0xC6_78_DD;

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

fn row() -> Component {
   Component::Row(Stack {
      gap:   Space::None,
      align: Align::Center,
      wrap:  false,
   })
}

/// The box's column for `title` and `rows`, with every node in it.
fn build(title: String, rows: &[KeyRow]) -> Result<(Node, Vec<Node>), UiError> {
   let column = Node::create(
      WHICH_KEY_TAG,
      &Component::Column(Stack {
         gap:   Space::None,
         align: Align::Start,
         wrap:  false,
      }),
   )?;
   let mut nodes = Vec::new();
   let heading = Node::create(WHICH_KEY_TAG + 1, &text(title, TextStyle::Body, None))?;
   column.insert(&heading, None);
   nodes.push(heading);
   for one in rows {
      let line = Node::create(WHICH_KEY_TAG + 2, &row())?;
      let key = Node::create(
         WHICH_KEY_TAG + 3,
         &text(one.key.clone(), TextStyle::Label, Some(KEY_COLOR)),
      )?;
      let color = one.group.then_some(GROUP_COLOR);
      let does = Node::create(WHICH_KEY_TAG + 4, &text(one.does.clone(), TextStyle::Body, color))?;
      line.insert(&key, None);
      line.insert(&does, None);
      column.insert(&line, None);
      nodes.extend([line, key, does]);
   }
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
   let shown = build(title, &rows).and_then(|(column, mut nodes)| {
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
