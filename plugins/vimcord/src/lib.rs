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
   host::{
      defer,
      sleep,
   },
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
      current_place_names,
      mount,
      open_page,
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

/// The status bar's nodes: its row, the mode block, the pending keys, which
/// are in the row only while a prefix waits, and on the right, past the
/// divider, the open channel and server.
struct StatusBar {
   row:     Node,
   mode:    Node,
   pending: Node,
   divider: Node,
   place:   Node,
   _shown:  Mounted,
}

/// How often the status bar looks for another open channel, which a click
/// can change without a key vimcord sees.
const PLACE_POLL_MS: u32 = 1000;

thread_local! {
   static MODE: Cell<Mode> = const { Cell::new(Mode::Normal) };
   static PENDING: Cell<Option<Prefix>> = const { Cell::new(None) };
   /// The shortcuts held for the current mode. Dropping one lets the key through.
   static HELD: RefCell<Vec<Mounted>> = const { RefCell::new(Vec::new()) };
   static STATUS: RefCell<Option<StatusBar>> = const { RefCell::new(None) };
   /// Page Up and Page Down jumping in place of a glide, while held.
   static NO_GLIDE: RefCell<Option<Held>> = const { RefCell::new(None) };
   /// What the status bar's right end shows now.
   static PLACE: RefCell<String> = const { RefCell::new(String::new()) };
   /// The bindings page while it is open.
   static HELP: RefCell<Option<Mounted>> = const { RefCell::new(None) };
}

/// The bindings page's root tag, which gets `dismissed`; its rows follow it.
const HELP_TAG: u32 = 300;

/// Opens a page listing every binding (`?`), or leaves the open one be.
fn show_help() {
   if HELP.with_borrow(Option::is_some) {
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
      for (at, (keys, does)) in (HELP_TAG + 2..).zip(keymap::BINDINGS) {
         let row = text(format!("{keys}    {does}"), TextStyle::Code);
         root.insert(&Node::create(at, &row)?, None);
      }
      open_page("vimcord keys", &root)
   })();
   match shown {
      Ok(page) => HELP.set(Some(page)),
      Err(err) => write(Level::Warn, &format!("cannot open the keys page: {}", err.name())),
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
      let divider = Node::create(STATUS_TAG + 3, &Component::Divider)?;
      let place = Node::create(STATUS_TAG + 4, &pending_text(""))?;
      row.insert(&mode, None);
      row.insert(&divider, None);
      row.insert(&place, None);
      let shown = mount(Slot::StatusBar.name(), &row)?;
      Ok::<_, sunbird::plugin::ui::UiError>(StatusBar {
         row,
         mode,
         pending,
         divider,
         place,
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
            bar.row.insert(&bar.pending, Some(&bar.divider));
         },
         None => bar.row.remove(&bar.pending),
      }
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
            ctrl: key.ctrl(),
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
   description: "Vim keys for Discord: j/k or u/d to page, gg/G, J/K for channels, gt/gT for servers, ]u/[u unread, Space Space for the quick switcher, ? for every key (Linux desktop)",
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
      // j/k/u/d/gg/G send Page Up and Page Down, which glide for about half a
      // second unless this is held. Without it vimcord still pages.
      match take(Tweak::NoPageGlide.name()) {
         Ok(held) => NO_GLIDE.set(Some(held)),
         Err(err) => write(Level::Info, &format!("pages glide on this build: {}", err.name())),
      }
      if STATUS.with_borrow(Option::is_some) {
         defer(STATUS_TAG + 4, 0);
      }
      Ok(())
   }

   async fn deferred(tag: u32, _id: u64) {
      if tag != STATUS_TAG + 4 {
         return;
      }
      loop {
         show_place();
         sleep(PLACE_POLL_MS).await;
      }
   }

   async fn ui_event(tag: u32, event: Event, _place: Place) {
      if matches!(event, Event::Dismissed) && tag == HELP_TAG {
         HELP.set(None);
         return;
      }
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
      if next.help {
         show_help();
      }
      for press in next.sends {
         let shortcut = Shortcut {
            key:   press.key.to_owned(),
            ctrl:  press.ctrl,
            shift: press.shift,
            alt:   press.alt,
         };
         if let Err(err) = send_key(&shortcut) {
            write(Level::Warn, &format!("cannot send {}: {}", press.key, err.name()));
         }
      }
   }
}
