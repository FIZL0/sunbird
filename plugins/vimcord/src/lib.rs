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
   STATUS_TAG,
   mode_color,
   mode_label,
   pending_label,
   step,
};
use sunbird::plugin::{
   log::{
      Level,
      write,
   },
   tweaks::{
      Held,
      take,
   },
   types::Place,
   ui::{
      Align,
      Component,
      Mounted,
      Node,
      Shortcut,
      Space,
      Stack,
      Text,
      TextStyle,
      add_shortcut,
      mount,
      send_key,
   },
};
use sunbird_sdk::{
   Slot,
   Tweak,
};

// Vim keys for Discord, after ~/repos/vimcord's keymap and modes. The plugin
// keeps the mode itself: it does not yet see where focus is, so `i` is how the
// person says they are about to type.

/// The status bar's nodes: its row, the mode block, and the pending keys,
/// which are in the row only while a prefix waits.
struct StatusBar {
   row:     Node,
   mode:    Node,
   pending: Node,
   _shown:  Mounted,
}

thread_local! {
   static MODE: Cell<Mode> = const { Cell::new(Mode::Normal) };
   static PENDING: Cell<Option<Prefix>> = const { Cell::new(None) };
   /// The shortcuts held for the current mode. Dropping one lets the key through.
   static HELD: RefCell<Vec<Mounted>> = const { RefCell::new(Vec::new()) };
   static STATUS: RefCell<Option<StatusBar>> = const { RefCell::new(None) };
   /// Page Up and Page Down jump while vimcord is on, so each j, k, u or d
   /// lands at once. Dropped with the plugin.
   static NO_GLIDE: RefCell<Option<Held>> = const { RefCell::new(None) };
}

/// Turns off the message list's page glide; without it the pages still
/// scroll, gliding.
fn stop_glide() {
   match take(Tweak::NoPageGlide.name()) {
      Ok(held) => NO_GLIDE.set(Some(held)),
      Err(err) => write(Level::Info, &format!("pages glide: {}", err.name())),
   }
}

/// The mode as a block filled with its color.
fn mode_block() -> Component {
   let mode = MODE.get();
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

/// Puts the status bar along the window's bottom, like lualine. Without it
/// vimcord still works, unseen.
fn show_status() {
   let row = Component::Row(Stack {
      gap:   Space::None,
      align: Align::Center,
      wrap:  false,
   });
   let shown = (|| {
      let row = Node::create(STATUS_TAG, &row)?;
      let mode = Node::create(STATUS_TAG + 1, &mode_block())?;
      let pending = Node::create(STATUS_TAG + 2, &pending_text(""))?;
      row.insert(&mode, None);
      let shown = mount(Slot::StatusBar.name(), &row)?;
      Ok::<_, sunbird::plugin::ui::UiError>(StatusBar {
         row,
         mode,
         pending,
         _shown: shown,
      })
   })();
   match shown {
      Ok(bar) => STATUS.set(Some(bar)),
      Err(err) => write(Level::Info, &format!("no status bar: {}", err.name())),
   }
}

/// Draws the status bar anew after a mode or prefix change.
fn redraw() {
   STATUS.with_borrow(|shown| {
      let Some(bar) = shown else {
         return;
      };
      let _ = bar.mode.update(&mode_block());
      match pending_label(PENDING.get()) {
         Some(label) => {
            let _ = bar.pending.update(&pending_text(label));
            bar.row.insert(&bar.pending, None);
         },
         None => bar.row.remove(&bar.pending),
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
   // The rest of the printable keys, held so they do not type; refused ones
   // only warn, as they still type.
   let unbound = keymap::unbound(mode).into_iter().filter_map(|(name, shift)| {
      let shortcut = Shortcut {
         key: name.to_owned(),
         ctrl: false,
         shift,
         alt: false,
      };
      add_shortcut(keymap::UNBOUND_TAG, &shortcut)
         .inspect_err(|err| {
            write(Level::Warn, &format!("cannot hold {name:?}: {}", err.name()));
         })
         .ok()
   });
   let held = held.into_iter().chain(unbound).collect::<Vec<_>>();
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
   description: "Vim keys for Discord: j/k or u/d to page, gg/G, J/K for channels, gt/gT for servers, Space Space for the quick switcher (Linux desktop)",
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
      stop_glide();
      Ok(())
   }

   async fn ui_event(tag: u32, event: Event, _place: Place) {
      if !matches!(event, Event::Press) {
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
