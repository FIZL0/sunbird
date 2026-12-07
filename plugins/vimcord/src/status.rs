//! The status bar along the window's bottom: the mode, the pending keys and
//! the open channel.

use std::cell::RefCell;

use sunbird_sdk::Slot;

use crate::{
   hints::hints_text,
   keymap::{
      Mode,
      Prefix,
      STATUS_TAG,
      mode_color,
      mode_label,
      pending_label,
   },
   sunbird::plugin::{
      host::{
         defer,
         sleep,
      },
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
         current_place_names,
         mount,
      },
   },
};

/// The status bar's nodes: its row, the mode block, the pending keys, which
/// are in the row only while a prefix waits, the key hints, and on the right,
/// past the divider, the open channel and server.
struct StatusBar {
   row:     Node,
   mode:    Node,
   pending: Node,
   hints:   Node,
   /// Kept so the divider's handle lives as long as the bar.
   _divider: Node,
   place:   Node,
   _shown:  Mounted,
}

/// How often the status bar looks for another open channel, which a click
/// can change without a key vimcord sees.
const PLACE_POLL_MS: u32 = 1000;

/// The deferred tag of the place poll.
const PLACE_TAG: u32 = STATUS_TAG + 4;

/// The key hints' tag.
const HINTS_TAG: u32 = STATUS_TAG + 5;

thread_local! {
   static STATUS: RefCell<Option<StatusBar>> = const { RefCell::new(None) };
   /// What the status bar's right end shows now.
   static PLACE: RefCell<String> = const { RefCell::new(String::new()) };
}

/// The mode as a block filled with its color.
fn mode_block(mode: Mode) -> Component {
   Component::Text(Text {
      value: mode_label(mode).to_owned(),
      style: TextStyle::Label,
      color: Some(mode_color(mode)),
   })
}

fn pending_text(label: &str) -> Component {
   Component::Text(Text {
      value: label.to_owned(),
      style: TextStyle::Body,
      color: None,
   })
}

/// The key hints for `mode` with `pending`, in muted text. They come last on
/// the left, so a narrow window cuts them before the open channel's name.
fn hints_component(mode: Mode, pending: Option<Prefix>) -> Component {
   Component::Text(Text {
      value: hints_text(mode, pending),
      style: TextStyle::Muted,
      color: None,
   })
}

/// Puts the status bar along the window's bottom, like lualine, and starts the
/// place poll. Without it vimcord still works, unseen.
pub fn show_status(mode: Mode) {
   let row = Component::Row(Stack {
      gap:   Space::None,
      align: Align::Center,
      wrap:  false,
   });
   let hints_now = hints_component(mode, None);
   let shown = (|| {
      let row = Node::create(STATUS_TAG, &row)?;
      let mode = Node::create(STATUS_TAG + 1, &mode_block(mode))?;
      let pending = Node::create(STATUS_TAG + 2, &pending_text(""))?;
      let hints = Node::create(HINTS_TAG, &hints_now)?;
      let divider = Node::create(STATUS_TAG + 3, &Component::Divider)?;
      let place = Node::create(PLACE_TAG, &pending_text(""))?;
      row.insert(&mode, None);
      row.insert(&hints, None);
      row.insert(&divider, None);
      row.insert(&place, None);
      let shown = mount(Slot::StatusBar.name(), &row)?;
      Ok::<_, UiError>(StatusBar {
         row,
         mode,
         pending,
         hints,
         _divider: divider,
         place,
         _shown: shown,
      })
   })();
   match shown {
      Ok(bar) => STATUS.set(Some(bar)),
      Err(err) => write(Level::Info, &format!("no status bar: {}", err.name())),
   }
   if STATUS.with_borrow(Option::is_some) {
      defer(PLACE_TAG, 0);
   }
}

/// Draws the status bar anew after a mode or prefix change.
pub fn redraw(mode: Mode, pending: Option<Prefix>) {
   STATUS.with_borrow(|shown| {
      let Some(bar) = shown else {
         return;
      };
      let _ = bar.mode.update(&mode_block(mode));
      match pending_label(pending) {
         Some(label) => {
            let _ = bar.pending.update(&pending_text(label));
            bar.row.insert(&bar.pending, Some(&bar.hints));
         },
         None => bar.row.remove(&bar.pending),
      }
      let _ = bar.hints.update(&hints_component(mode, pending));
   });
}

/// The open channel as the status bar names it: `#channel  server`, or a
/// DM's people, or nothing where the host cannot tell.
fn place_label() -> String {
   let names = current_place_names();
   match (names.channel, names.guild) {
      (Some(channel), Some(guild)) => format!("#{channel}  {guild}"),
      (Some(channel), None) => channel,
      (None, Some(guild)) => guild,
      (None, None) => String::new(),
   }
}

/// Puts the open channel's name on the status bar's right when it changed.
fn show_place() {
   let label = place_label();
   if PLACE.with_borrow(|shown| *shown == label) {
      return;
   }
   STATUS.with_borrow(|shown| {
      if let Some(bar) = shown {
         let _ = bar.place.update(&pending_text(&label));
      }
   });
   PLACE.set(label);
}

/// Keeps the open channel's name current, when `tag` is the place poll's.
pub async fn poll_place(tag: u32) {
   if tag != PLACE_TAG {
      return;
   }
   loop {
      show_place();
      sleep(PLACE_POLL_MS).await;
   }
}
