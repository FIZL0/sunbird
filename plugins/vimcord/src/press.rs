//! The mode and pending keys, the keys held for the mode, and what a press of
//! one does.

use std::cell::{
   Cell,
   RefCell,
};

use crate::{
   channel_open::{
      Open,
      Pacer,
      Sent,
   },
   dm_list_scroll::{
      self,
      LIST_X,
      LIST_Y,
      RingPlace,
   },
   dm_list_walk::{
      self,
      FirstRows,
      Next,
      RingWalk,
      Walk,
      WalkEnd,
      WheelStep,
   },
   help::{
      self,
      show_help,
   },
   key_repeat::{
      self,
      LastPress,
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
   left_row::LeftRows,
   message::Act,
   picker_watch::{
      self,
      Outside,
      PickerWatch,
   },
   status::redraw,
   sunbird::plugin::{
      host::{
         defer,
         now,
         sleep,
      },
      log::{
         Level,
         write,
      },
      ui::{
         DiscordList,
         Mounted,
         Shortcut,
         UiError,
         add_shortcut_with_repeats,
         current_place,
         current_place_names,
         focus_list,
         ring_row,
         ringed_row,
         scroll_at,
         send_key,
      },
   },
};

/// The deferred tag of a walk of the channel list's ring ([`dm_list_walk`]).
const WALK_TAG: u32 = 600;

/// The deferred tag of [`watch_picker`].
const PICKER_TAG: u32 = 650;

thread_local! {
   /// The walk of the channel list's ring under way, for `G` or `g` `g`.
   static WALK: Cell<Option<Walk>> = const { Cell::new(None) };
   /// The latest walk's number; an earlier one that wakes stops.
   static WALKS: Cell<u64> = const { Cell::new(0) };
   static MODE: Cell<Mode> = const { Cell::new(Mode::Normal) };
   static PANE: Cell<Pane> = const { Cell::new(Pane::Messages) };
   /// Whether the list pane's list took Discord's focus when it was picked,
   /// so its ring keys (Down, Up, Enter) reach the list, not the message box.
   static LIST_FOCUSED: Cell<bool> = const { Cell::new(false) };
   static PENDING: Cell<Option<Prefix>> = const { Cell::new(None) };
   /// In INSERT, whether vimcord opened what the person types into, so
   /// Escape goes on to Discord to close it.
   static OPENED: Cell<bool> = const { Cell::new(false) };
   /// How many keys were pressed, to tell whether one came since an act
   /// began ([`act_opened_nothing`]).
   static PRESSES: Cell<u64> = const { Cell::new(0) };
   /// In INSERT, whether what vimcord opened is the quick switcher or
   /// search, so Return is held to come back to NORMAL.
   static FINDER: Cell<bool> = const { Cell::new(false) };
   /// In INSERT, whether that is search, which Escape closes its own way
   /// ([`keymap::step_search`]).
   static SEARCH: Cell<bool> = const { Cell::new(false) };
   /// Whether Discord's reaction picker, which `+` opened, is open, and
   /// whether the keys type into its search box or move its selection.
   static PICKER: Cell<Option<Picker>> = const { Cell::new(None) };
   /// Keys Discord's focus had with no reaction picker open (task B184).
   static OUTSIDE: RefCell<Outside> = RefCell::new(Outside::default());
   /// The latest opened picker's number; the watch of an earlier one stops.
   static PICKERS: Cell<u64> = const { Cell::new(0) };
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
   /// The last channel open sent, which a held `j` or `k` waits on
   /// ([`crate::channel_open`]).
   static OPENS: Cell<Pacer> = const { Cell::new(Pacer::new()) };
   /// The last key pressed, and whether holding it repeats it.
   static LAST_PRESS: Cell<LastPress> = const { Cell::new(LastPress::new()) };
   /// Where vimcord's ring keys left the channels pane's ring (task B79).
   static RING_PLACE: Cell<RingPlace> = const { Cell::new(RingPlace::start()) };
   /// The rows the ring keys left in the channels pane, where the focus jump
   /// may land again (task B195).
   static LEFT_ROWS: RefCell<LeftRows> = const { RefCell::new(LeftRows::new()) };
   /// The key of each channel list's first row, for `g` `g` by the wheel
   /// (task B115).
   static FIRST_ROWS: RefCell<FirstRows> = RefCell::new(FirstRows::default());
}

/// Whether the channel open `open` goes now: once the channel the last open
/// left has changed, or that open gave up (task B86). Logs each open sent.
fn open_goes(open: Open) -> bool {
   let at = now();
   let here = current_place().channel;
   let mut pacer = OPENS.get();
   let since = pacer.since_last(at);
   let sent = pacer.press(at, here);
   OPENS.set(pacer);
   let Some(sent) = sent else {
      return false;
   };
   let why = match sent {
      Sent::Moved => "the channel changed",
      Sent::GaveUp => "the last open left the channel as it was",
   };
   let since = since.map_or_else(|| "the first".to_owned(), |ms| format!("{ms} ms after the last"));
   write(Level::Info, &format!("channel open sent: Alt+{}, {since} ({why})", open.key()));
   true
}

/// Puts Discord's focus back in `pane`'s list before ring keys go there:
/// an open channel (`j` in the channels pane) gives the message box the
/// focus. Discord rings the open channel then. Whether the list has it now.
fn refocus_list(pane: Pane) -> bool {
   let Some(list) = discord_list(pane) else {
      return false;
   };
   let mut focused = focus_pane_list(pane, list, false, false);
   // A second round that fails leaves the list as the first put it.
   for _ in 1..dm_list_walk::refocus_rounds(pane) {
      if focused.is_err() {
         break;
      }
      if let Err(err) = focus_pane_list(pane, list, false, false) {
         write(Level::Warn, &format!("cannot focus the {list:?} list a second time: {}", err.name()));
      }
   }
   if let Err(err) = &focused {
      write(Level::Warn, &format!("cannot focus the {list:?} list again: {}", err.name()));
   }
   LIST_FOCUSED.set(focused.is_ok());
   focused.is_ok()
}

/// Gives `list`, behind `pane`, Discord's focus, with a row ringed where the
/// list rings none itself ([`keymap::ring_row_after_focus`]): the channel
/// list gets Shift+Tab and Tab once the focus came in. The focus jump lands
/// on the DM list itself only when it comes from another list: when the
/// channel list holds Discord's focus already (Escape leaves it there), the
/// jump does nothing and the keys would take the focus off the ringed row.
/// So the focus goes to the servers list first. The keys are left out when
/// the jump landed on a row vimcord's keys left the ring on ([`LeftRows`]),
/// except `anew`, for a list wheeled away from that row. `list_held`:
/// vimcord knows the list holds the focus already.
fn focus_pane_list(pane: Pane, list: DiscordList, list_held: bool, anew: bool) -> Result<(), UiError> {
   let ring = keymap::ring_row_after_focus(pane, list_held);
   if ring.is_empty() {
      // The servers pane's own focus (1) stalls under load as the servers
      // list before the channel list does (task B122).
      if matches!(list, DiscordList::Servers) {
         return focus_servers_tries("servers pane");
      }
      return focus_list(list);
   }
   scroll_to_ring();
   let focus = ringed_row().ok();
   LEFT_ROWS.with_borrow_mut(|left| left.leaving(focus));
   focus_servers_first();
   focus_list(list)?;
   let (focus, in_server) = (ringed_row().ok(), current_place_names().guild.is_some());
   let on_row = LEFT_ROWS.with_borrow_mut(|left| left.landed(focus, in_server));
   if on_row && !anew {
      return Ok(());
   }
   for press in ring {
      let shortcut = Shortcut {
         key:   press.key.to_owned(),
         ctrl:  press.ctrl,
         shift: press.shift,
         alt:   press.alt,
      };
      if let Err(err) = send_key(&shortcut) {
         write(Level::Warn, &format!("cannot send {} to ring a row: {}", press.key, err.name()));
      }
   }
   Ok(())
}

/// Scrolls the channel list to the end vimcord's ring keys left its ring
/// at, so the row Discord's Tab enters the list on is drawn (task B79):
/// with it scrolled out of view the Tab skips the list and rings no row.
/// The scroll runs on Discord's next input, the focus jump's F6. Nothing
/// when where the ring is is not known, or when `scroll-at` fails (a build
/// whose wheel input it cannot build): the Tab goes as before.
fn scroll_to_ring() {
   let place = RING_PLACE.get();
   let (Some(lines), Some(end)) = (place.lines(), place.end()) else {
      return;
   };
   match scroll_at(LIST_X, LIST_Y, lines) {
      Ok(()) => write(Level::Info, &format!("scrolling the channel list to its {end:?} for its ring")),
      Err(err) => write(
         Level::Info,
         &format!("cannot scroll the channel list to its {end:?} for its ring: {}", err.name()),
      ),
   }
}

/// How many times [`focus_servers_first`] asks for the servers list. Under
/// load (100 and up on 16 cores) Discord's main thread stalls 1.3 to 3.2 s
/// at times, past `focus_list`'s 1.5 s wait, and the focus stays in the
/// channel list (task B121). Each try asks where the focus is now, so a
/// try after a late jump starts from where that jump left it.
const SERVERS_FIRST_TRIES: u32 = 3;

/// Gives the servers list Discord's focus before the channel list's jump,
/// trying again while it fails. A jump to the channel list from the
/// channel list does nothing, and the Tabs after it take the focus off the
/// ringed row: G and g g then move no ring.
fn focus_servers_first() {
   if let Err(err) = focus_servers_tries("servers list first") {
      write(Level::Warn, &format!("cannot focus the servers list first: {}", err.name()));
   }
}

/// Gives the servers list Discord's focus, up to [`SERVERS_FIRST_TRIES`]
/// times while it fails with `Failed`; `why` names the caller in the log.
fn focus_servers_tries(why: &str) -> Result<(), UiError> {
   let mut tried = 1;
   loop {
      let Err(err) = focus_list(DiscordList::Servers) else {
         if tried > 1 {
            write(Level::Info, &format!("{why}: focused the servers list on try {tried}"));
         }
         return Ok(());
      };
      // Failed is a jump that did not come in time, or no servers list on
      // screen, which the next try finds again within a frame or two; any
      // other error will not change.
      if tried == SERVERS_FIRST_TRIES || !matches!(err, UiError::Failed) {
         return Err(err);
      }
      write(Level::Info, &format!("{why}, try {tried}: {}; trying again", err.name()));
      tried += 1;
   }
}

/// Starts walking the channel list's ring `walk`'s way, replacing a walk under
/// way.
fn start_walk(walk: Walk) {
   // Known again once the walk reaches its end.
   RING_PLACE.set(RingPlace::unknown());
   WALK.set(Some(walk));
   let number = WALKS.get().wrapping_add(1);
   WALKS.set(number);
   // g g's walk, where it paces on the ring's row, takes as many steps as
   // the ring needs: the count is that of the fixed pace it falls back to.
   write(Level::Info, &format!("walking {}: {} steps", walk.key(), walk.pace().all_steps()));
   defer(WALK_TAG, number);
}

/// The deferred side of [`start_walk`], when `tag` is its tag; `number` is
/// the walk's. Sends Downs or Ups at the walk's [`Walk::pace`], until a key
/// or a newer walk stops it.
pub async fn walked(tag: u32, number: u64) {
   if tag != WALK_TAG {
      return;
   }
   let Some(walk) = WALK.get() else {
      return;
   };
   let started = now();
   if dm_list_walk::by_wheel(walk) && wheeled_to_top(walk, number, started).await {
      return;
   }
   let pace = walk.pace();
   // Every early stop logs why, so a walk that never logs its end can be
   // told from one Discord ran too slowly to end in time (task B93).
   // g g paces its batches on the ring's row where ringed-row reads it: the
   // next batch goes once the last one moved the ring (task B107).
   let mut ring_walk = pace.watch.and_then(|watch| ringed_row().ok().map(|ring| RingWalk::new(watch, ring)));
   // A walk paced on the ring has no fixed number of steps.
   let of = if ring_walk.is_some() { String::new() } else { format!(" of {}", pace.all_steps()) };
   let stopped = |step: u32, why: &str| {
      let took = now().saturating_sub(started);
      write(Level::Info, &format!("walk of {} stopped after {step}{of} steps in {took} ms: {why}", walk.key()));
   };
   let since = || u32::try_from(now().saturating_sub(started)).unwrap_or(u32::MAX);
   let mut step = 0;
   let end = 'walk: loop {
      if WALKS.get() != number {
         stopped(step, "a newer walk took its place");
         return;
      }
      if WALK.get().is_none() {
         stopped(step, "a key was pressed");
         return;
      }
      // The ring keys go only to a list that holds Discord's focus: an Up in
      // the message box would open the last message to edit.
      if PANE.get() != Pane::Channels || MODE.get() != Mode::Normal || !LIST_FOCUSED.get() {
         let why = if PANE.get() != Pane::Channels {
            "the pane changed"
         } else if MODE.get() != Mode::Normal {
            "the mode changed"
         } else {
            "the list lost Discord's focus"
         };
         stopped(step, why);
         WALK.set(None);
         return;
      }
      let shortcut = Shortcut {
         key:   walk.key().to_owned(),
         ctrl:  false,
         shift: false,
         alt:   false,
      };
      for _ in 0..pace.rows {
         if let Err(err) = send_key(&shortcut) {
            write(Level::Warn, &format!("cannot send {}: {}", shortcut.key, err.name()));
            stopped(step, "a key could not be sent");
            WALK.set(None);
            return;
         }
      }
      match ring_walk.as_mut() {
         None => {
            sleep(pace.wait_after(step)).await;
            if step + 1 >= pace.all_steps() {
               break WalkEnd::Steps;
            }
         },
         Some(ring_walk) => {
            ring_walk.sent(since());
            // A key or a newer walk between reads stops the walk at the top
            // of the next round.
            while WALKS.get() == number && WALK.get().is_some() {
               match ring_walk.next(ringed_row().ok(), since()) {
                  Next::Send => break,
                  Next::Wait(ms) => sleep(ms).await,
                  Next::End(end) => break 'walk end,
               }
            }
         },
      }
      step += 1;
   };
   if WALKS.get() == number && WALK.get().is_some() {
      // When a walk left alone ended: vimcord-check waits for this line
      // before it looks at the list (task B83).
      let took = now().saturating_sub(started);
      let steps = step + 1;
      let ring = ring_walk.map_or_else(String::new, |ring_walk| {
         format!(
            "; {}; {} of its batches moved the ring, the slowest in {} ms ({} reads failed)",
            end.words(),
            ring_walk.moves,
            ring_walk.slowest,
            ring_walk.misses
         )
      });
      write(Level::Info, &format!("walked {}: {steps} steps in {took} ms{ring}", walk.key()));
      WALK.set(None);
      // A walk whose time ran out may have stopped short of the end.
      if end != WalkEnd::Time {
         RING_PLACE.set(RingPlace::walked(walk));
      }
   }
}

/// Why a walk under way, number `number`, must stop now, if it must: a key,
/// a newer walk, or the list no longer holding Discord's focus.
fn walk_stops(number: u64) -> Option<&'static str> {
   if WALKS.get() != number {
      Some("a newer walk took its place")
   } else if WALK.get().is_none() {
      Some("a key was pressed")
   } else if PANE.get() != Pane::Channels {
      Some("the pane changed")
   } else if MODE.get() != Mode::Normal {
      Some("the mode changed")
   } else if !LIST_FOCUSED.get() {
      Some("the list lost Discord's focus")
   } else {
      None
   }
}

/// The server whose channel list the channels pane shows, none for the DM
/// list: what [`FIRST_ROWS`] tells lists apart by.
fn this_list() -> Option<String> {
   current_place_names().guild
}

/// Milliseconds since `started`.
fn ms_since(started: u64) -> u32 {
   u32::try_from(now().saturating_sub(started)).unwrap_or(u32::MAX)
}

/// Sends plain `key` to Discord, or says why the walk under way, number
/// `number`, stops instead.
fn walk_key(number: u64, key: &str, shift: bool) -> Result<(), &'static str> {
   if let Some(why) = walk_stops(number) {
      return Err(why);
   }
   let shortcut = Shortcut {
      key: key.to_owned(),
      ctrl: false,
      shift,
      alt: false,
   };
   send_key(&shortcut).map_err(|err| {
      write(Level::Warn, &format!("cannot send {key}: {}", err.name()));
      "a key could not be sent"
   })
}

/// `g` `g` by the wheel (task B115): asks `scroll-at` to wheel the channel
/// list to its top, then rings the first row there, by its key where vimcord
/// knows it ([`ring_known_first`]), else by entering the list anew
/// ([`enter_first`], task B185). Batches of Ups made Discord panic when one
/// ended with the ring above the view. False, having sent nothing, when
/// `scroll-at` refuses: the walk of Ups goes as before.
async fn wheeled_to_top(walk: Walk, number: u64, started: u64) -> bool {
   if let Err(err) = scroll_at(LIST_X, LIST_Y, -dm_list_scroll::END_LINES) {
      write(
         Level::Info,
         &format!("cannot wheel the channel list to its top ({}): walking {} instead", err.name(), walk.key()),
      );
      return false;
   }
   match ring_first(number, started).await {
      Ok(first) => {
         // vimcord-check waits for this line before it looks at the list (B83).
         let words = if first {
            "the ring is on the first row".to_owned()
         } else {
            format!("the ring is on {:?}, not known to be the first row", ringed_row().ok())
         };
         write(Level::Info, &format!("walked {} by the wheel in {} ms: {words}", walk.key(), ms_since(started)));
         WALK.set(None);
         if first {
            RING_PLACE.set(RingPlace::walked(walk));
         }
      },
      Err(why) => {
         write(
            Level::Info,
            &format!("walk of {} by the wheel stopped in {} ms: {why}", walk.key(), ms_since(started)),
         );
         if WALKS.get() == number {
            WALK.set(None);
         }
      },
   }
   true
}

/// Rings the first row of the channel list the wheel takes to its top.
/// Whether the ring is known to be there, or why the walk stopped.
async fn ring_first(number: u64, started: u64) -> Result<bool, &'static str> {
   let list = this_list();
   let known = FIRST_ROWS.with_borrow(|rows| rows.get(list.as_deref()));
   if let Some(first) = known {
      if ring_known_first(number, started, first).await? {
         return Ok(true);
      }
      write(Level::Info, &format!("{first} is no longer the channel list's first row: entering the list anew"));
      FIRST_ROWS.with_borrow_mut(|rows| rows.forget(list.as_deref()));
   } else {
      // The wheel runs on Discord's next input.
      walk_key(number, "Home", false)?;
      sleep(dm_list_walk::UP_WHEEL_DRAWN_MS).await;
   }
   let Some(first) = enter_first(number).await? else {
      return Ok(false);
   };
   write(Level::Info, &format!("the first row of the channel list is {first}"));
   FIRST_ROWS.with_borrow_mut(|rows| rows.learn(list, first));
   Ok(true)
}

/// Takes [`dm_list_walk::UP_WHEEL_STEPS`], which ring row `first` by its key.
/// Whether the ring is there after them.
async fn ring_known_first(number: u64, started: u64, first: u64) -> Result<bool, &'static str> {
   for (at, step) in dm_list_walk::UP_WHEEL_STEPS {
      let wait = at.saturating_sub(ms_since(started));
      if wait > 0 {
         sleep(wait).await;
      }
      match step {
         WheelStep::Key(key) => walk_key(number, key, false)?,
         WheelStep::RingFirst => {
            if let Some(why) = walk_stops(number) {
               return Err(why);
            }
            if let Err(err) = ring_row(first) {
               write(Level::Warn, &format!("cannot ring the first row: {}", err.name()));
               return Ok(false);
            }
         },
      }
   }
   sleep(dm_list_walk::UP_WHEEL_READ_MS).await;
   // A key moved the ring on: where it is says nothing of the first row.
   walk_stops(number).map_or_else(|| Ok(ringed_row().ok() == Some(first)), Err)
}

/// Rings the first row of the channel list, wheeled to its top, with no key
/// known (task B185). The row Discord had ringed is out of view, and the
/// focus jump fails from there, so a Shift+Tab takes the focus to something
/// on screen first. The jump and its Shift+Tab and Tab then enter the list
/// on its first row, or, in a list short enough to show whole, on the row
/// ringed last. The Ups from there pass only rows in view, which never made
/// Discord panic. The first row's key, when a Down and
/// two Ups prove it.
async fn enter_first(number: u64) -> Result<Option<u64>, &'static str> {
   walk_key(number, "Tab", true)?;
   // Until the jump is done, a key that stops the walk puts the focus back.
   LIST_FOCUSED.set(false);
   sleep(dm_list_walk::UP_LEAVE_MS).await;
   if WALKS.get() != number || WALK.get().is_none() {
      return Err("a key was pressed");
   }
   if let Err(err) = focus_pane_list(Pane::Channels, DiscordList::Channels, false, true) {
      write(Level::Warn, &format!("cannot focus the channel list at its top: {}", err.name()));
      return Err("the list could not be focused");
   }
   LIST_FOCUSED.set(true);
   sleep(dm_list_walk::UP_WHEEL_READ_MS).await;
   for _ in 0..dm_list_walk::UP_STEP_ROWS {
      walk_key(number, "Up", false)?;
   }
   sleep(dm_list_walk::UP_WHEEL_READ_MS).await;
   let top = ringed_row().ok();
   walk_key(number, "Down", false)?;
   let below = ring_left(number, top).await?;
   walk_key(number, "Up", false)?;
   let back = ring_left(number, below).await?;
   walk_key(number, "Up", false)?;
   sleep(dm_list_walk::UP_WHEEL_READ_MS).await;
   if let Some(why) = walk_stops(number) {
      return Err(why);
   }
   Ok(dm_list_walk::first_row(top, below, back, ringed_row().ok()))
}

/// The ring's row once it is no longer `from`, or as it is after
/// [`dm_list_walk::UP_STILL_MS`].
async fn ring_left(number: u64, from: Option<u64>) -> Result<Option<u64>, &'static str> {
   let mut waited = 0;
   loop {
      sleep(dm_list_walk::UP_POLL_MS).await;
      waited += dm_list_walk::UP_POLL_MS;
      if let Some(why) = walk_stops(number) {
         return Err(why);
      }
      let ring = ringed_row().ok();
      if ring != from || waited >= dm_list_walk::UP_STILL_MS {
         return Ok(ring);
      }
   }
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
         add_shortcut_with_repeats(keymap::UNBOUND_TAG, None, &shortcut)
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
         match add_shortcut_with_repeats(key.tag(), None, &shortcut) {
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

/// Whether the host lets plugins hold plain keys, tried with one that is let
/// go at once. macOS and Windows refuse them, and `send-key` with them: a Ctrl
/// key held there could not be sent on to Discord, so vimcord then holds
/// nothing and says so, once (task B186).
pub fn host_has_keys() -> bool {
   let (name, shift) = Key::J.shortcut();
   let plain = Shortcut {
      key: name.to_owned(),
      ctrl: false,
      shift,
      alt: false,
   };
   match add_shortcut_with_repeats(keymap::UNBOUND_TAG, None, &plain) {
      Ok(_let_go) => true,
      Err(err) => {
         write(
            Level::Warn,
            &format!("vimcord's keys are off: it needs Linux desktop ({})", err.name()),
         );
         false
      },
   }
}

/// Starts over in NORMAL with no pending keys.
pub fn start() {
   PENDING.set(None);
   PANE.set(Pane::Messages);
   LIST_FOCUSED.set(false);
   OPENED.set(false);
   FINDER.set(false);
   SEARCH.set(false);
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
         add_shortcut_with_repeats(key.tag(), key_repeat::tag(*key), &shortcut)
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
      add_shortcut_with_repeats(keymap::UNBOUND_TAG, None, &shortcut)
         .inspect_err(|err| {
            write(Level::Warn, &format!("cannot hold {name:?}: {}", err.name()));
         })
         .ok()
   });
   let held = held.into_iter().chain(unbound).collect::<Vec<_>>();
   if mode == Mode::Insert && held.is_empty() {
      forget_opened();
      hold(Mode::Normal);
      return;
   }
   HELD.set(held);
   MODE.set(mode);
   crate::show_caret_for(mode);
   crate::cursor::show_for(mode);
}

/// What a key press asks to do to the message under the cursor, for
/// message_keys.rs to run.
pub struct Asked {
   pub act:      Act,
   /// The message the cursor was on at the press. INSERT takes the cursor
   /// down, so it is read before the mode changes.
   pub at:       Option<u64>,
   /// The press's number ([`PRESSES`]).
   press:        u64,
   /// The pane the key was pressed in, and whether its list held Discord's
   /// focus.
   pane:         Pane,
   list_focused: bool,
}

/// Comes back from the INSERT `asked` went to at its key, once it failed to
/// open anything to type into. Nothing when another key came since (Escape,
/// then perhaps `i`): the mode is that key's then.
pub fn act_opened_nothing(asked: &Asked) {
   if MODE.get() != Mode::Insert || PRESSES.get() != asked.press {
      return;
   }
   forget_opened();
   PANE.set(asked.pane);
   LIST_FOCUSED.set(asked.list_focused);
   hold(Mode::Normal);
   redraw(MODE.get(), PANE.get(), None);
   show_pending();
}

/// Notes what has Discord's focus now, with no reaction picker open.
pub fn note_focus() {
   if let Ok(key) = ringed_row() {
      OUTSIDE.with_borrow_mut(|outside| outside.note(key));
   }
}

/// Starts watching the reaction picker that just opened ([`watch_picker`]).
pub fn picker_opened() {
   let number = PICKERS.get().wrapping_add(1);
   PICKERS.set(number);
   defer(PICKER_TAG, number);
}

/// The deferred side of [`picker_opened`], when `tag` is its tag; `number` is
/// the picker's. Comes back to NORMAL once the picker closed with no key: a
/// click on an emoji or outside it (task B184, [`picker_watch`]).
pub async fn watch_picker(tag: u32, number: u64) {
   if tag != PICKER_TAG {
      return;
   }
   let mut watch = PickerWatch::default();
   while PICKERS.get() == number && PICKER.get().is_some() {
      let focus = ringed_row().ok();
      if OUTSIDE.with_borrow(|outside| watch.closed(outside, focus)) {
         write(Level::Info, "the reaction picker closed without a key: NORMAL");
         forget_opened();
         hold(Mode::Normal);
         redraw(MODE.get(), PANE.get(), None);
         show_pending();
         return;
      }
      sleep(picker_watch::POLL_MS).await;
   }
}

/// Nothing vimcord opened is open any more.
fn forget_opened() {
   OPENED.set(false);
   FINDER.set(false);
   SEARCH.set(false);
   PICKER.set(None);
}

/// Takes one key repeat of a key still down: [`press`] again for a motion,
/// nothing for any other key.
pub fn repeat(key: Key) -> Option<Asked> {
   if LAST_PRESS.get().repeats(key) { act(key, true) } else { None }
}

/// Takes one press of a held key: changes mode, redraws and sends Discord's
/// keys. What it asks to do to the message under the cursor comes back, for
/// the caller to run.
pub fn press(key: Key) -> Option<Asked> {
   act(key, false)
}

/// [`press`], or a key `repeat` of a key still down, which only a held j or
/// k tells apart ([`crate::hold_speed`]).
fn act(key: Key, repeat: bool) -> Option<Asked> {
   // Any key stops a walk of the channel list's ring: Return then opens the row
   // it is on.
   WALK.set(None);
   PRESSES.set(PRESSES.get().wrapping_add(1));
   let mode = MODE.get();
   LAST_PRESS.set(LastPress::of(mode, PENDING.get(), PICKER.get(), key));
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
   let list_held = pane.is_list() && LIST_FOCUSED.get();
   if list_held && pane == Pane::Channels {
      let focus = ringed_row().ok();
      LEFT_ROWS.with_borrow_mut(|left| left.note(focus));
   }
   let picker = PICKER.get();
   let finder = FINDER.get();
   let next = (mode == Mode::Insert && SEARCH.get())
      .then(|| keymap::step_search(key, current_place().channel.is_some()))
      .flatten()
      .unwrap_or_else(|| step_at(pane, mode, PENDING.get(), OPENED.get(), finder, picker, key));
   let asked = next.act.map(|act| {
      Asked {
         act,
         at: crate::cursor::at(),
         press: PRESSES.get(),
         pane,
         list_focused: LIST_FOCUSED.get(),
      }
   });
   if !ring_keys_go && next.sends.iter().any(keymap::list_key) {
      ring_keys_go = refocus_list(pane);
   }
   PENDING.set(next.pending);
   OPENED.set(next.opened);
   FINDER.set(next.finder);
   SEARCH.set(next.search);
   PICKER.set(next.picker);
   PANE.set(next.pane);
   // A list pane holds Escape, the messages pane does not; moving in the
   // reaction picker holds it, NORMAL after it does not; NORMAL right after a
   // finder's Return holds it, the key after lets it go (task B123).
   if next.mode != mode
      || next.pane.is_list() != pane.is_list()
      || next.picker != picker
      || (next.mode == Mode::Normal && next.finder != finder)
   {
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
      note_focus();
      let focused = focus_pane_list(next.pane, list, list_held && next.pane == pane, false);
      if let Err(err) = &focused {
         write(Level::Warn, &format!("cannot focus the {list:?} list: {}", err.name()));
      }
      LIST_FOCUSED.set(focused.is_ok());
   }
   if let Some(step) = next.cursor {
      crate::cursor::go(step, repeat);
   }
   // A held j or k in the channels pane opens a channel on a key repeat once
   // the last open changed the channel: nothing waits, so nothing opens after
   // the key is let go (tasks B73, B86; see channel_open.rs).
   let (sends, walk) = if next.pane == Pane::Channels && next.sends.iter().any(keymap::list_key) {
      dm_list_walk::take_ends(next.pane, next.sends)
   } else {
      (next.sends, None)
   };
   // Another server's channel list rings a row of its own: where vimcord's
   // keys left the ring is not known there.
   if (next.pane == Pane::Servers && pane != Pane::Servers)
      || (next.finder && !finder && next.picker.is_none())
      || sends.iter().any(dm_list_scroll::leaves_list)
   {
      RING_PLACE.set(RingPlace::unknown());
   } else if next.pane == Pane::Channels && ring_keys_go {
      RING_PLACE.set(RING_PLACE.get().after(&sends));
   }
   if let Some(walk) = walk {
      if ring_keys_go {
         start_walk(walk);
      } else {
         write(Level::Warn, &format!("not walking {}: the list has no focus", walk.key()));
      }
   }
   for press in sends {
      if !ring_keys_go && keymap::list_key(&press) {
         write(Level::Warn, &format!("not sending {}: the list has no focus", press.key));
         continue;
      }
      if next.pane == Pane::Channels
         && let Some(open) = Open::of(&press)
         && !open_goes(open)
      {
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
   asked
}
