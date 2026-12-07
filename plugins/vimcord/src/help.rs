//! The bindings page, which `?` opens.

use std::cell::RefCell;

use crate::{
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
         open_page,
      },
   },
};

thread_local! {
   /// The bindings page while it is open.
   static HELP: RefCell<Option<Mounted>> = const { RefCell::new(None) };
}

/// The bindings page's root tag, which gets `dismissed`; its intro and code block follow it.
pub const HELP_TAG: u32 = 300;

/// Opens a page listing every binding (`?`), or leaves the open one be.
pub fn show_help() {
   if is_open() {
      return;
   }
   let text = |value: String, style| {
      Component::Text(Text {
         value,
         style,
         color: None,
      })
   };
   let shown = (|| {
      let root = Node::create(HELP_TAG, &Component::Column(Stack {
         gap:   Space::Sm,
         align: Align::Stretch,
         wrap:  false,
      }))?;
      let intro = "In NORMAL. Every other printable key does nothing; Escape, Enter, Tab, the arrows \
                   and Ctrl or Alt chords other than Ctrl-o and Ctrl-i reach Discord.";
      root.insert(&Node::create(HELP_TAG + 1, &text(intro.to_owned(), TextStyle::Body))?, None);
      // One code block, the keys in a column, so every binding fits at once.
      let block = text(keymap::bindings_text(), TextStyle::Code);
      root.insert(&Node::create(HELP_TAG + 2, &block)?, None);
      open_page("vimcord keys", &root)
   })();
   match shown {
      Ok(page) => HELP.set(Some(page)),
      Err(err) => write(Level::Warn, &format!("cannot open the keys page: {}", err.name())),
   }
}

/// Forgets the bindings page once it is dismissed.
pub fn closed() {
   HELP.set(None);
}

/// Whether the bindings page is open.
pub fn is_open() -> bool {
   HELP.with_borrow(Option::is_some)
}

/// Closes the bindings page (Escape while it is open): dropping it takes it down.
pub fn close() {
   let page = HELP.take();
   drop(page);
}
