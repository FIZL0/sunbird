//! The mode and pending keys, the keys held for the mode, and what a press of
//! one does.

use std::cell::{
   Cell,
   RefCell,
};

use crate::{
   help::{
      self,
      show_help,
   },
   keymap::{
      self,
      Key,
      Mode,
      Pane,
      Picker,
      Prefix,
      step_at,
   },
   message::Act,
   status::redraw,
   sunbird::plugin::{
      log::{
         Level,
         write,
      },
      ui::{
         DiscordList,
         Mounted,
         Shortcut,
         add_shortcut,
         focus_list,
         send_key,
      },
   },
};

thread_local! {
   static MODE: Cell<Mode> = const { Cell::new(Mode::Normal) };
   static PANE: Cell<Pane> = const { Cell::new(Pane::Messages) };
   /// Whether the list pane's list took Discord's focus when it was picked,
   /// so its ring keys (Down, Up, Enter) reach the list, not the message box.
   static LIST_FOCUSED: Cell<bool> = const { Cell::new(false) };
   static PENDING: Cell<Option<Prefix>> = const { Cell::new(None) };
   /// In INSERT, whether vimcord opened what the person types into, so
   /// Escape goes on to Discord to close it.
   static OPENED: Cell<bool> = const { Cell::new(false) };
   /// In INSERT, whether what vimcord opened is the quick switcher or
   /// search, so Return is held to come back to NORMAL.
   static FINDER: Cell<bool> = const { Cell::new(false) };
   /// Whether Discord's reaction picker, which `+` opened, is open, and
   /// whether the keys type into its search box or move its selection.
   static PICKER: Cell<Option<Picker>> = const { Cell::new(None) };
   /// The shortcuts held for the current mode. Dropping one lets the key through.
   static HELD: RefCell<Vec<Mounted>> = const { RefCell::new(Vec::new()) };
   /// Escape, held while a prefix waits, so it reaches vimcord, which drops
   /// the prefix and hides the which-key box.
   static ESCAPE: RefCell<Option<Mounted>> = const { RefCell::new(None) };
   /// Backspace, held while a prefix waits, so it takes back the last key
   /// typed instead of reaching Discord.
   static BACKSPACE: RefCell<Option<Mounted>> = const { RefCell::new(None) };
   /// Enter, Tab and the arrows, held under [`keymap::UNBOUND_TAG`] while a
   /// prefix waits, so they cancel it as every other key does instead of
   /// reaching Discord.
   static CANCEL: RefCell<Vec<Mounted>> = const { RefCell::new(Vec::new()) };
}

/// Whether the channels pane is the one picked now.
pub fn in_channels_pane() -> bool {
   PANE.get() == Pane::Channels
}

/// After a channel open that waited went: Discord gave the message box its
/// focus, so the ring keys after it must put it back in the list first.
pub fn open_sent() {
   LIST_FOCUSED.set(false);
}

/// Puts Discord's focus back in `pane`'s list before ring keys go there:
/// an open channel (`j` in the channels pane) gives the message box the
/// focus. Discord rings the open channel then. Whether the list has it now.
fn refocus_list(pane: Pane) -> bool {
   let Some(list) = discord_list(pane) else {
      return false;
   };
   let focused = focus_list(list);
   if let Err(err) = &focused {
      write(Level::Warn, &format!("cannot focus the {list:?} list again: {}", err.name()));
   }
   LIST_FOCUSED.set(focused.is_ok());
   focused.is_ok()
}

/// The keys [`CANCEL`] holds, each with and without Shift. NORMAL holds Tab
/// itself, for the panes.
const CANCEL_KEYS: [&str; 5] = ["Enter", "Up", "Down", "Left", "Right"];

/// The keys the mode, the pane, the keys page and what vimcord opened hold
/// now.
fn held_now() -> &'static [Key] {
   Key::held_at(MODE.get(), PANE.get(), help::is_open(), FINDER.get(), PICKER.get())
}

/// Whether the keys held now take `name` with `shift` already, so holding
/// it again would send one press to two tags.
fn held_already(name: &str, shift: bool) -> bool {
   held_now().iter().any(|key| !key.ctrl() && key.shortcut() == (name, shift))
}

/// Holds [`CANCEL_KEYS`] under [`keymap::UNBOUND_TAG`], but for those held
/// already (Return in a list pane); refused ones only warn, as they then
/// reach Discord.
fn hold_cancel() {
   let held = CANCEL_KEYS
      .iter()
      .flat_map(|name| [(*name, false), (*name, true)])
      .filter(|(name, shift)| !held_already(name, *shift))
      .filter_map(|(name, shift)| {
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
      })
      .collect();
   CANCEL.set(held);
}

/// Shows the which-key box for the prefix waiting now, or hides it, and holds
/// Escape, Backspace, Enter, Tab and the arrows while one waits. The keys page holds
/// Escape itself while open.
fn show_pending() {
   let pending = PENDING.get();
   let want = pending.is_some() && MODE.get() == Mode::Normal && !help::is_open();
   if !want {
      CANCEL.with_borrow_mut(Vec::clear);
   } else if CANCEL.with_borrow(Vec::is_empty) {
      hold_cancel();
   }
   for (key, slot) in [(Key::Escape, &ESCAPE), (Key::Backspace, &BACKSPACE)] {
      let (name, shift) = key.shortcut();
      if !want {
         slot.set(None);
      } else if slot.with_borrow(Option::is_none) && !held_already(name, shift) {
         let shortcut = Shortcut {
            key: name.to_owned(),
            ctrl: false,
            shift,
            alt: false,
         };
         match add_shortcut(key.tag(), &shortcut) {
            Ok(held) => slot.set(Some(held)),
            Err(err) => write(Level::Warn, &format!("cannot hold {name}: {}", err.name())),
         }
      }
   }
   // The box ? opened lists every key already: no prefix box beside it.
   crate::which_key::show_for(if help::is_open() { None } else { pending });
}

/// Discord's list behind a list pane.
const fn discord_list(pane: Pane) -> Option<DiscordList> {
   match pane {
      Pane::Servers => Some(DiscordList::Servers),
      Pane::Channels => Some(DiscordList::Channels),
      Pane::Members => Some(DiscordList::Members),
      Pane::Messages => None,
   }
}

/// The mode vimcord is in now.
pub fn mode() -> Mode {
   MODE.get()
}

/// Starts over in NORMAL with no pending keys.
pub fn start() {
   PENDING.set(None);
   PANE.set(Pane::Messages);
   LIST_FOCUSED.set(false);
   OPENED.set(false);
   FINDER.set(false);
   PICKER.set(None);
   hold(Mode::Normal);
}

/// Lets Escape through again once the keys page is closed some other way
/// (its close button, a click outside it).
pub fn keys_page_closed() {
   help::closed();
   hold(MODE.get());
}

/// Drops the keys held now and holds the ones `mode` takes. INSERT that cannot
/// hold Escape would have no way back, so it falls back to NORMAL.
fn hold(mode: Mode) {
   // The box ? opened lists NORMAL's keys: INSERT takes it down.
   if mode == Mode::Insert {
      help::close();
   }
   HELD.with_borrow_mut(Vec::clear);
   // Let go of Escape first, so the mode can hold it itself; the next
   // show_pending holds it, and Backspace, again while a prefix waits.
   ESCAPE.set(None);
   BACKSPACE.set(None);
   CANCEL.with_borrow_mut(Vec::clear);
   if mode == Mode::Insert {
      PANE.set(Pane::Messages);
   }
   let held = Key::held_at(mode, PANE.get(), help::is_open(), FINDER.get(), PICKER.get())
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
   crate::show_caret_for(mode);
   crate::cursor::show_for(mode);
}

/// Goes to INSERT after `+` opened Discord's reaction picker, typing into its
/// search box ([`Picker::Typing`]): Return reacts and comes back to NORMAL,
/// Escape switches to moving its selection with `h` `j` `k` `l`.
pub fn finder_after_act() {
   insert_after_act();
   let typing = MODE.get() == Mode::Insert;
   FINDER.set(typing);
   PICKER.set(typing.then_some(Picker::Typing));
   hold(Mode::Insert);
}

/// Goes to INSERT after a message key opened something to type into (a reply,
/// an edit), so Escape goes on to Discord to close it.
pub fn insert_after_act() {
   if MODE.get() == Mode::Insert {
      return;
   }
   PENDING.set(None);
   OPENED.set(true);
   FINDER.set(false);
   PICKER.set(None);
   hold(Mode::Insert);
   redraw(MODE.get(), PANE.get(), None);
   show_pending();
}

/// Takes one press of a held key: changes mode, redraws and sends Discord's
/// keys. What it asks to do to the message under the cursor comes back, for
/// the caller to run.
pub fn press(key: Key) -> Option<Act> {
   let mode = MODE.get();
   // Escape is held only while what ? opened (the which-key box with every
   // binding, or the keys page) is open: it, or ? again, closes it and goes
   // no further.
   if matches!(key, Key::Escape | Key::Question) && mode == Mode::Normal && help::is_open() {
      help::close();
      PENDING.set(None);
      hold(mode);
      redraw(mode, PANE.get(), None);
      show_pending();
      return None;
   }
   // While the which-key box ? opened is up, Ctrl-d and Ctrl-u scroll it
   // rather than the chat behind it.
   if matches!(key, Key::CtrlD | Key::CtrlU) && mode == Mode::Normal && help::box_open() {
      help::scroll(matches!(key, Key::CtrlD));
      return None;
   }
   let pane = PANE.get();
   // A list pane's ring keys reach its list only while it holds Discord's
   // focus; elsewhere (the message box) they would edit or send.
   let mut ring_keys_go = !pane.is_list() || LIST_FOCUSED.get();
   let picker = PICKER.get();
   let next = step_at(pane, mode, PENDING.get(), OPENED.get(), FINDER.get(), picker, key);
   if !ring_keys_go && next.sends.iter().any(keymap::list_key) {
      ring_keys_go = refocus_list(pane);
   }
   PENDING.set(next.pending);
   OPENED.set(next.opened);
   FINDER.set(next.finder);
   PICKER.set(next.picker);
   PANE.set(next.pane);
   // A list pane holds Escape, the messages pane does not; moving in the
   // reaction picker holds it, NORMAL after it does not.
   if next.mode != mode || next.pane.is_list() != pane.is_list() || next.picker != picker {
      hold(next.mode);
   }
   redraw(MODE.get(), PANE.get(), PENDING.get());
   if next.help && !help::is_open() {
      show_help();
      // Hold Escape while the page is open.
      hold(MODE.get());
   }
   show_pending();
   if !next.pane.is_list() || next.mode != Mode::Normal {
      LIST_FOCUSED.set(false);
   }
   if next.focus
      && let Some(list) = discord_list(next.pane)
   {
      let focused = focus_list(list);
      if let Err(err) = &focused {
         write(Level::Warn, &format!("cannot focus the {list:?} list: {}", err.name()));
      }
      LIST_FOCUSED.set(focused.is_ok());
   }
   if let Some(step) = next.cursor {
      crate::cursor::go(step);
   }
   if !next.sends.iter().any(crate::open_pace::opens) {
      crate::open_pace::forget();
   }
   for press in next.sends {
      // A held j or k in the channels pane: an open right after the last
      // waits, as Discord would draw neither (task B65a).
      if pane == Pane::Channels && !crate::open_pace::may_go(&press) {
         continue;
      }
      if !ring_keys_go && keymap::list_key(&press) {
         write(Level::Warn, &format!("not sending {}: the list has no focus", press.key));
         continue;
      }
      let shortcut = Shortcut {
         key:   press.key.to_owned(),
         ctrl:  press.ctrl,
         shift: press.shift,
         alt:   press.alt,
      };
      if let Err(err) = send_key(&shortcut) {
         write(Level::Warn, &format!("cannot send {}: {}", press.key, err.name()));
      }
      // Discord's own shortcuts (j in the channels pane opens the next
      // channel) give the message box its focus, so the ring keys after
      // them would edit or send there.
      if !keymap::list_key(&press) {
         LIST_FOCUSED.set(false);
      }
   }
   next.act
}
