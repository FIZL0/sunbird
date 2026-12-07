//! The status bar along the window's bottom: the mode, the pending keys and
//! the open channel.

use std::cell::RefCell;

use sunbird_sdk::Slot;

use crate::{
   hints::{
      Hint,
      MAX_HINTS,
      hints,
   },
   keymap::{
      Mode,
      Pane,
      Prefix,
      STATUS_TAG,
      mode_color,
      mode_label,
      pane_label,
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

/// The status bar's nodes: its row, the mode block, the pane NORMAL's keys go
/// to, the pending keys, which are in the row only while a prefix waits, a
/// segment for each key hint shown now (the rest are out of the row), and on
/// the right, past the divider, the open channel and server.
struct StatusBar {
   row:     Node,
   mode:    Node,
   pane:    Node,
   pending: Node,
   hints:   Vec<Node>,
   divider: Node,
   place:   Node,
   _shown:  Mounted,
}

/// How often the status bar looks for another open channel, which a click
/// can change without a key vimcord sees.
const PLACE_POLL_MS: u32 = 1000;

/// The deferred tag of the place poll.
const PLACE_TAG: u32 = STATUS_TAG + 4;

/// The first key hint's tag; the others follow it, [`MAX_HINTS`] in all.
const HINTS_TAG: u32 = STATUS_TAG + 5;

/// The pane segment's tag, past the hints'.
const PANE_TAG: u32 = HINTS_TAG + MAX_HINTS as u32;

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

/// One key hint, in muted text.
fn hint_text(hint: &Hint) -> Component {
   Component::Text(Text {
      value: hint.label(),
      style: TextStyle::Muted,
      color: None,
   })
}

/// Puts the hints for `mode` with `pending` in the row, one segment each,
/// after the mode and the pending keys. They come last on the left, so on a
/// narrow window the bar drops them, last first, before the open channel's
/// name gives way.
fn show_hints(bar: &StatusBar, mode: Mode, pending: Option<Prefix>) {
   let shown = hints(mode, pending);
   for (index, node) in bar.hints.iter().enumerate() {
      match shown.get(index) {
         Some(hint) => {
            let _ = node.update(&hint_text(hint));
            bar.row.insert(node, Some(&bar.divider));
         },
         None => bar.row.remove(node),
      }
   }
}

/// Puts the status bar along the window's bottom, like lualine, and starts the
/// place poll. Without it vimcord still works, unseen.
pub fn show_status(mode: Mode) {
   let row = Component::Row(Stack {
      gap:   Space::None,
      align: Align::Center,
      wrap:  false,
   });
   let mode_now = mode;
   let shown = (|| {
      let row = Node::create(STATUS_TAG, &row)?;
      let mode = Node::create(STATUS_TAG + 1, &mode_block(mode_now))?;
      let pane = Node::create(PANE_TAG, &pending_text(pane_label(Pane::Messages)))?;
      let pending = Node::create(STATUS_TAG + 2, &pending_text(""))?;
      let hints = (HINTS_TAG..)
         .take(MAX_HINTS)
         .map(|tag| Node::create(tag, &pending_text("")))
         .collect::<Result<Vec<_>, _>>()?;
      let divider = Node::create(STATUS_TAG + 3, &Component::Divider)?;
      let place = Node::create(PLACE_TAG, &pending_text(""))?;
      row.insert(&mode, None);
      row.insert(&pane, None);
      row.insert(&divider, None);
      row.insert(&place, None);
      for (node, hint) in hints.iter().zip(self::hints(mode_now, None)) {
         let _ = node.update(&hint_text(&hint));
         row.insert(node, Some(&divider));
      }
      let shown = mount(Slot::StatusBar.name(), &row)?;
      Ok::<_, UiError>(StatusBar {
         row,
         mode,
         pane,
         pending,
         hints,
         divider,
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

/// Draws the status bar anew after a mode, pane or prefix change.
pub fn redraw(mode: Mode, pane: Pane, pending: Option<Prefix>) {
   STATUS.with_borrow(|shown| {
      let Some(bar) = shown else {
         return;
      };
      let _ = bar.mode.update(&mode_block(mode));
      let _ = bar.pane.update(&pending_text(pane_label(pane)));
      match pending_label(pending) {
         Some(label) => {
            let _ = bar.pending.update(&pending_text(label));
            bar.row.insert(&bar.pending, Some(&bar.divider));
         },
         None => bar.row.remove(&bar.pending),
      }
      show_hints(bar, mode, pending);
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
