mod keymap;

use std::cell::{
   Cell,
   RefCell,
};

use exports::sunbird::plugin::ui_handler::Event;
use keymap::{
   Key,
   Mode,
   Prefix,
   status,
   step,
   toggled,
};
use sunbird::plugin::{
   log::{
      Level,
      write,
   },
   types::Place,
   ui::{
      Button,
      ButtonStyle,
      Component,
      Mounted,
      Node,
      Shortcut,
      add_shortcut,
      mount,
      send_key,
   },
};
use sunbird_sdk::Slot;

// Vim keys for Discord, after ~/repos/vimcord's keymap and modes. The plugin
// keeps the mode itself: it does not yet see where focus is, so `i` is how the
// person says they are about to type.

thread_local! {
   static MODE: Cell<Mode> = const { Cell::new(Mode::Normal) };
   static PENDING: Cell<Option<Prefix>> = const { Cell::new(None) };
   /// The shortcuts held for the current mode. Dropping one lets the key through.
   static HELD: RefCell<Vec<Mounted>> = const { RefCell::new(Vec::new()) };
   /// The status line beside the message box, and its mount.
   static STATUS: RefCell<Option<(Node, Mounted)>> = const { RefCell::new(None) };
}

/// The status line's tag, past every key's.
const STATUS_TAG: u32 = 100;

/// The status line as a text button, in the accent color while in INSERT.
fn status_line() -> Component {
   let mode = MODE.get();
   Component::Button(Button {
      label:    status(mode, PENDING.get()),
      icon:     None,
      style:    ButtonStyle::Ghost,
      active:   mode == Mode::Insert,
      disabled: false,
   })
}

/// Puts the status line in the `composer-actions` slot, beside the message
/// box's own buttons. Without it vimcord still works, unseen.
fn show_status() {
   let shown = Node::create(STATUS_TAG, &status_line())
      .and_then(|node| Ok((mount(Slot::ComposerActions.name(), &node)?, node)));
   match shown {
      Ok((mounted, node)) => STATUS.set(Some((node, mounted))),
      Err(err) => write(Level::Info, &format!("no status line: {}", err.name())),
   }
}

/// Draws the status line anew after a mode or prefix change.
fn redraw() {
   STATUS.with_borrow(|shown| {
      if let Some((node, _)) = shown {
         let _ = node.update(&status_line());
      }
   });
}

/// Drops the keys held now and holds the ones `mode` takes. INSERT that cannot
/// hold Escape would have no way back, so it falls back to NORMAL.
fn hold(mode: Mode) {
   HELD.with_borrow_mut(Vec::clear);
   let held = Key::held(mode)
      .iter()
      .filter_map(|key| {
         let (name, shift) = key.shortcut();
         let shortcut = Shortcut {
            key: name.to_owned(),
            ctrl: false,
            shift,
            alt: false,
         };
         add_shortcut(key.tag(), &shortcut)
            .inspect_err(|err| {
               write(Level::Warn, &format!("cannot hold {key:?}: {}", err.name()));
            })
            .ok()
      })
      .collect::<Vec<_>>();
   if mode == Mode::Insert && held.is_empty() {
      hold(Mode::Normal);
      return;
   }
   HELD.set(held);
   MODE.set(mode);
}

struct Vimcord;

#[sunbird_sdk::plugin(
   grants: [],
   description: "Vim keys for Discord: j/k to scroll, gg/G, J/K for channels, gt/gT for servers, Space Space for the quick switcher (Linux desktop)",
   version: "0.1.0",
   author: "RyanAHayden",
   enabled: false,
   unlisted: true,
)]
impl Plugin for Vimcord {
   async fn init() -> Result<(), String> {
      PENDING.set(None);
      hold(Mode::Normal);
      show_status();
      Ok(())
   }

   async fn ui_event(tag: u32, event: Event, _place: Place) {
      if !matches!(event, Event::Press) {
         return;
      }
      if tag == STATUS_TAG {
         PENDING.set(None);
         hold(toggled(MODE.get()));
         redraw();
         return;
      }
      let Some(key) = Key::from_tag(tag) else {
         return;
      };
      let mode = MODE.get();
      let next = step(mode, PENDING.get(), key);
      PENDING.set(next.pending);
      if next.mode != mode {
         hold(next.mode);
      }
      redraw();
      for press in next.sends {
         let shortcut = Shortcut {
            key:   press.key.to_owned(),
            ctrl:  press.ctrl,
            shift: false,
            alt:   press.alt,
         };
         if let Err(err) = send_key(&shortcut) {
            write(Level::Warn, &format!("cannot send {}: {}", press.key, err.name()));
         }
      }
   }
}
