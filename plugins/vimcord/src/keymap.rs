//! Vimcord's keymap as a pure function: what a held key does in a mode, with
//! a prefix pending. No host calls, so it tests on the host. The plugins
//! workspace builds std for wasm, which `cargo test` on the host can't, so the
//! tests run from the repo root through `plugins/vimcord/host-tests`
//! (`cargo test -p vimcord-host-tests`), part of the gate.

use crate::message::Act;

/// Who has the keyboard.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
   /// Vimcord holds its keys and turns them into Discord's own shortcuts.
   Normal,
   /// The person types: only Escape is held, to come back to NORMAL.
   Insert,
}

/// A key vimcord holds, by its place on a US QWERTY keyboard.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Key {
   I,
   J,
   K,
   G,
   ShiftG,
   ShiftJ,
   ShiftK,
   T,
   ShiftT,
   Space,
   U,
   D,
   BracketRight,
   BracketLeft,
   M,
   R,
   P,
   A,
   S,
   V,
   X,
   Comma,
   Backtick,
   Slash,
   /// Shift+/.
   Question,
   CtrlO,
   CtrlI,
   CtrlE,
   CtrlY,
   CtrlD,
   CtrlU,
   CtrlF,
   CtrlB,
   /// Discord's own quick switcher key, held in NORMAL so vimcord enters
   /// INSERT with it, as after Space Space.
   CtrlK,
   E,
   F,
   Y,
   L,
   ShiftR,
   ShiftU,
   /// Shift+=.
   Plus,
   /// The digit keys that pick a pane: servers, channels, messages, members.
   One,
   Two,
   Three,
   Four,
   /// The next pane, wrapping; Shift+Tab the previous one.
   Tab,
   ShiftTab,
   /// `H`, `M` and `L`: the cursor to the top, middle or bottom row on
   /// screen.
   ShiftH,
   ShiftM,
   ShiftL,
   /// `z`: waits for `z`, `t` or `b`, which scroll the cursor's message to
   /// the middle, top or bottom.
   Z,
   /// Opens a new line below the caret's line in the message box and
   /// enters INSERT; `O` above it.
   O,
   N,
   /// Held for `z` `b`; alone it does nothing.
   B,
   /// The pane to the left or right, stopping at the ends.
   CtrlH,
   CtrlL,
   /// `A` and `I`: INSERT with the caret at the end or the start of the
   /// message box's text.
   ShiftA,
   ShiftI,
   ShiftO,
   /// `h`: held for Discord's reaction picker, where it moves the emoji
   /// selection left ([`Picker::Moving`]); elsewhere it does nothing.
   H,
   Escape,
   /// Backspace, held only while a prefix waits, where it takes back the
   /// last key typed. Not in [`Key::ALL`]: its tag is [`BACKSPACE_TAG`].
   Backspace,
   /// Return, held in NORMAL, where in the messages pane it opens the
   /// message's image or video, else its first link (with no message cursor
   /// it goes on to Discord, [`target`]), and in a list pane the
   /// ringed row; and in INSERT that came from the quick switcher or search,
   /// where it picks a result and comes back to NORMAL.
   Enter,
   /// Any other printable key, held in NORMAL only so it does not type into
   /// the message box. Not in [`Key::ALL`]: its shortcuts are
   /// [`unbound`]'s, all under [`UNBOUND_TAG`].
   Unbound,
}

impl Key {
   /// Every key, its tag being its index here.
   pub const ALL: [Self; 62] = [
      Self::I,
      Self::J,
      Self::K,
      Self::G,
      Self::ShiftG,
      Self::ShiftJ,
      Self::ShiftK,
      Self::T,
      Self::ShiftT,
      Self::Space,
      Self::U,
      Self::D,
      Self::BracketRight,
      Self::BracketLeft,
      Self::M,
      Self::R,
      Self::P,
      Self::A,
      Self::S,
      Self::V,
      Self::X,
      Self::Comma,
      Self::Backtick,
      Self::Slash,
      Self::Question,
      Self::CtrlO,
      Self::CtrlI,
      Self::CtrlE,
      Self::CtrlY,
      Self::CtrlD,
      Self::CtrlU,
      Self::CtrlF,
      Self::CtrlB,
      Self::CtrlK,
      Self::E,
      Self::F,
      Self::Y,
      Self::L,
      Self::ShiftR,
      Self::ShiftU,
      Self::Plus,
      Self::One,
      Self::Two,
      Self::Three,
      Self::Four,
      Self::Tab,
      Self::ShiftTab,
      Self::ShiftH,
      Self::ShiftM,
      Self::ShiftL,
      Self::Z,
      Self::O,
      Self::N,
      Self::B,
      Self::CtrlH,
      Self::CtrlL,
      Self::ShiftA,
      Self::ShiftI,
      Self::ShiftO,
      Self::H,
      Self::Enter,
      Self::Escape,
   ];

   /// Where Enter is in [`Key::ALL`]: the last key NORMAL holds, before
   /// Escape, so INSERT from a finder holds the two of them.
   const ENTER_AT: usize = Self::ALL.len() - 2;

   /// Where Escape is in [`Key::ALL`]: last, after every key NORMAL holds.
   const ESCAPE_AT: usize = Self::ALL.len() - 1;

   /// The keys held in `mode`. Escape is not held in NORMAL, so it still
   /// closes popups.
   pub fn held(mode: Mode) -> &'static [Self] {
      match mode {
         Mode::Normal => &Self::ALL[..Self::ESCAPE_AT],
         Mode::Insert => &Self::ALL[Self::ESCAPE_AT..=Self::ESCAPE_AT],
      }
   }

   /// The keys held in `mode`, with the keys page open or not, and in INSERT
   /// whether it came from the quick switcher or search (`finder`). There
   /// INSERT holds Return too, which picks a result and comes back to NORMAL;
   /// after `i` it is not held, so Return types or sends as usual.
   ///
   /// In NORMAL, `finder` says the last key was a finder's Return, which
   /// leaves the quick switcher open, its search still typed, when it opened
   /// nothing: NORMAL then holds Escape too, so the next Escape closes it
   /// ([`step_in`] sends two; a passed-on one only emptied the search,
   /// task B123).
   pub fn held_for(mode: Mode, keys_page: bool, finder: bool) -> &'static [Self] {
      match mode {
         Mode::Insert if finder => &Self::ALL[Self::ENTER_AT..],
         Mode::Normal if finder => &Self::ALL,
         _ => Self::held_with_keys_page(mode, keys_page),
      }
   }

   /// The keys held in `mode` while the keys page is open or not. With the
   /// page open, NORMAL holds Escape too, so the next Escape closes the page:
   /// Discord can take a passed-on Escape for whatever it last focused (seen
   /// after vimcord-check's whole run, task B17) and leave the page open.
   pub fn held_with_keys_page(mode: Mode, keys_page: bool) -> &'static [Self] {
      match mode {
         Mode::Normal if keys_page => &Self::ALL[..=Self::ESCAPE_AT],
         _ => Self::held(mode),
      }
   }

   /// As [`Key::held_for`], in `pane`. A list pane in NORMAL holds Escape
   /// too, which goes back to the messages pane.
   pub fn held_in(mode: Mode, pane: Pane, keys_page: bool, finder: bool) -> &'static [Self] {
      match mode {
         Mode::Normal if pane.is_list() => &Self::ALL,
         _ => Self::held_for(mode, keys_page, finder),
      }
   }

   /// As [`Key::held_in`], with Discord's reaction picker open or not.
   /// Moving in it holds every key, Escape too, which closes it; typing in
   /// it holds Return and Escape, as INSERT from a finder does.
   pub fn held_at(
      mode: Mode,
      pane: Pane,
      keys_page: bool,
      finder: bool,
      picker: Option<Picker>,
   ) -> &'static [Self] {
      match picker {
         Some(Picker::Moving) => &Self::ALL,
         Some(Picker::Typing) | None => Self::held_in(mode, pane, keys_page, finder),
      }
   }

   /// Whether the key is held with Ctrl.
   pub const fn ctrl(self) -> bool {
      matches!(
         self,
         Self::CtrlO
            | Self::CtrlI
            | Self::CtrlE
            | Self::CtrlY
            | Self::CtrlD
            | Self::CtrlU
            | Self::CtrlF
            | Self::CtrlB
            | Self::CtrlK
            | Self::CtrlH
            | Self::CtrlL
      )
   }

   /// The key's tag for `add-shortcut`.
   pub fn tag(self) -> u32 {
      match self {
         Self::Unbound => return UNBOUND_TAG,
         Self::Backspace => return BACKSPACE_TAG,
         _ => {},
      }
      Self::ALL.iter().position(|key| *key == self).unwrap_or(0) as u32
   }

   pub fn from_tag(tag: u32) -> Option<Self> {
      match tag {
         UNBOUND_TAG => return Some(Self::Unbound),
         BACKSPACE_TAG => return Some(Self::Backspace),
         _ => {},
      }
      Self::ALL.get(tag as usize).copied()
   }

   /// The key name and shift as `add-shortcut` takes them.
   pub const fn shortcut(self) -> (&'static str, bool) {
      match self {
         Self::I => ("I", false),
         Self::J => ("J", false),
         Self::K => ("K", false),
         Self::G => ("G", false),
         Self::ShiftG => ("G", true),
         Self::ShiftJ => ("J", true),
         Self::ShiftK => ("K", true),
         Self::T => ("T", false),
         Self::ShiftT => ("T", true),
         Self::Space => ("Space", false),
         Self::U => ("U", false),
         Self::D => ("D", false),
         Self::BracketRight => ("]", false),
         Self::BracketLeft => ("[", false),
         Self::M => ("M", false),
         Self::R => ("R", false),
         Self::P => ("P", false),
         Self::A => ("A", false),
         Self::S => ("S", false),
         Self::V => ("V", false),
         Self::X => ("X", false),
         Self::Comma => (",", false),
         Self::Backtick => ("`", false),
         Self::Slash => ("/", false),
         Self::Question => ("/", true),
         Self::CtrlO => ("O", false),
         Self::CtrlI => ("I", false),
         Self::CtrlE => ("E", false),
         Self::CtrlY => ("Y", false),
         Self::CtrlD => ("D", false),
         Self::CtrlU => ("U", false),
         Self::CtrlF => ("F", false),
         Self::CtrlB => ("B", false),
         Self::CtrlK => ("K", false),
         Self::E => ("E", false),
         Self::F => ("F", false),
         Self::Y => ("Y", false),
         Self::L => ("L", false),
         Self::ShiftR => ("R", true),
         Self::ShiftU => ("U", true),
         Self::Plus => ("=", true),
         Self::One => ("1", false),
         Self::Two => ("2", false),
         Self::Three => ("3", false),
         Self::Four => ("4", false),
         Self::Tab => ("Tab", false),
         Self::ShiftTab => ("Tab", true),
         Self::ShiftH => ("H", true),
         Self::ShiftM => ("M", true),
         Self::ShiftL => ("L", true),
         Self::Z => ("Z", false),
         Self::O => ("O", false),
         Self::N => ("N", false),
         Self::B => ("B", false),
         Self::CtrlH => ("H", false),
         Self::CtrlL => ("L", false),
         Self::ShiftA => ("A", true),
         Self::ShiftI => ("I", true),
         Self::ShiftO => ("O", true),
         Self::H => ("H", false),
         Self::Escape => ("Escape", false),
         Self::Enter => ("Enter", false),
         Self::Backspace => ("Backspace", false),
         // Many keys, held through [`unbound`]; no one shortcut.
         Self::Unbound => ("", false),
      }
   }
}

/// Every printable key `add-shortcut` takes, by its place on a US QWERTY
/// keyboard: letters, digits and punctuation. Space is apart.
pub const PRINTABLE: &str = "ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789-=[];'`\\,./";

/// The tag of every key [`unbound`] lists, past the status bar's.
pub const UNBOUND_TAG: u32 = 200;

/// [`Key::Backspace`]'s tag, beside [`UNBOUND_TAG`].
pub const BACKSPACE_TAG: u32 = UNBOUND_TAG + 1;

/// The keys held in `mode` that do nothing, as `add-shortcut`'s key name and
/// shift: in NORMAL every printable key, plain and with Shift, and Shift+Space,
/// that is not one of [`Key::held`]. A key not held would type into the
/// message box, which has focus by default. INSERT holds none. Escape, Enter,
/// arrows and Ctrl or Alt chords are never held here (Tab is a key of its
/// own).
pub fn unbound(mode: Mode) -> Vec<(&'static str, bool)> {
   if mode == Mode::Insert {
      return Vec::new();
   }
   let bound = Key::held(mode)
      .iter()
      .filter(|key| !key.ctrl())
      .map(|key| key.shortcut())
      .collect::<Vec<_>>();
   (0..PRINTABLE.len())
      .map(|at| &PRINTABLE[at..=at])
      .chain(["Space"])
      .flat_map(|name| [(name, false), (name, true)])
      .filter(|key| !bound.contains(key))
      .collect()
}

/// Where NORMAL's keys go, as in lazygit: `1` to `4` pick one, Tab and
/// Shift+Tab step through them. A list pane puts Discord's own keyboard focus
/// in its list (`ui.focus-list`), where `j`/`k` move Discord's ring and Return
/// opens the ringed row.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pane {
   Servers,
   Channels,
   Messages,
   Members,
}

impl Pane {
   /// The panes in their keys' order, `1` to `4`.
   pub const ALL: [Self; 4] = [Self::Servers, Self::Channels, Self::Messages, Self::Members];

   fn at(self) -> usize {
      Self::ALL.iter().position(|pane| *pane == self).unwrap_or(2)
   }

   /// The pane Tab goes to, after the last the first.
   pub fn next(self) -> Self {
      Self::ALL[(self.at() + 1) % Self::ALL.len()]
   }

   /// The pane Shift+Tab goes to, before the first the last.
   pub fn prev(self) -> Self {
      Self::ALL[(self.at() + Self::ALL.len() - 1) % Self::ALL.len()]
   }

   /// The pane Ctrl-h goes to: the one to its left, the first staying put.
   pub fn left(self) -> Self {
      Self::ALL[self.at().saturating_sub(1)]
   }

   /// The pane Ctrl-l goes to: the one to its right, the last staying put.
   pub fn right(self) -> Self {
      Self::ALL[(self.at() + 1).min(Self::ALL.len() - 1)]
   }

   /// Whether it is a list (servers, channels, members), where Escape and
   /// Return go back to the messages pane.
   pub fn is_list(self) -> bool {
      self != Self::Messages
   }
}

/// Whether `press` is one a list pane sends to move Discord's ring or open
/// its row (Down, Up, Enter). In the message box they would move the cursor,
/// edit the last message or send the draft, so they go only once the list
/// holds Discord's focus.
pub fn list_key(press: &Press) -> bool {
   matches!(press.key, "Down" | "Up" | "Home" | "End" | "Enter")
      && !press.ctrl
      && !press.shift
      && !press.alt
}

/// What to send once Discord's focus has come into `pane`'s list from
/// another list (`list_held`: the list held it already), so a row is
/// ringed. In the DM list the focus lands on the list itself, not on a row,
/// so Down, End and Home moved nothing there and Return opened nothing (task
/// B75). Shift+Tab, then Tab rings the row Discord last ringed in the list
/// (Friends at first): in the DM list Shift+Tab goes to its search button,
/// in a server's channel list to the row before the ringed one, and Tab
/// comes back into the list. A Tab alone moved a server's ringed row on to
/// its invite button. The servers and members lists ring a row themselves.
pub fn ring_row_after_focus(pane: Pane, list_held: bool) -> Vec<Press> {
   if pane == Pane::Channels && !list_held {
      vec![press("Tab", false, true, false), plain("Tab")]
   } else {
      Vec::new()
   }
}

/// How many rows Ctrl-d and Ctrl-u move the ring in a list pane: about half
/// the channel list on a laptop's screen.
pub const LIST_HALF_ROWS: usize = 8;

/// The pane as the status bar names it, with the key that picks it.
pub const fn pane_label(pane: Pane) -> &'static str {
   match pane {
      Pane::Servers => "1 servers",
      Pane::Channels => "2 channels",
      Pane::Messages => "3 messages",
      Pane::Members => "4 members",
   }
}

/// The keys of a sequence typed so far, waiting for the next.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Prefix {
   G,
   Space,
   /// `]`: the next of something.
   Next,
   /// `[`: the previous of something.
   Prev,
   /// `Space v`: voice.
   SpaceV,
   /// `Space s`: search.
   SpaceS,
   /// `y`: copy something of the message under the cursor.
   Y,
   /// `z`: scroll the cursor's message to a place on screen.
   Z,
}

impl Prefix {
   /// The keys typed before this prefix's last one, which Backspace goes
   /// back to: `Space` for `Space v` and `Space s`, nothing for one key.
   pub const fn parent(self) -> Option<Self> {
      match self {
         Self::SpaceV | Self::SpaceS => Some(Self::Space),
         Self::G | Self::Space | Self::Next | Self::Prev | Self::Y | Self::Z => None,
      }
   }
}

/// A key press vimcord sends to Discord.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Press {
   pub key:   &'static str,
   pub ctrl:  bool,
   pub shift: bool,
   pub alt:   bool,
}

const fn press(key: &'static str, ctrl: bool, shift: bool, alt: bool) -> Press {
   Press {
      key,
      ctrl,
      shift,
      alt,
   }
}

const fn plain(key: &'static str) -> Press {
   press(key, false, false, false)
}

const fn alt(key: &'static str) -> Press {
   press(key, false, false, true)
}

const fn ctrl(key: &'static str) -> Press {
   press(key, true, false, false)
}

const fn ctrl_alt(key: &'static str) -> Press {
   press(key, true, false, true)
}

/// How far a scroll key moves the message list.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Amount {
   /// Ctrl-e and Ctrl-y.
   Line,
   /// Ctrl-d and Ctrl-u: half the list's height.
   Half,
   /// `d` and `u`, Ctrl-f and Ctrl-b: as far as Page Down.
   Page,
}

impl Amount {
   /// The amount in Page Down's steps, which are 0.9 of the list's height.
   pub const fn pages(self) -> f64 {
      match self {
         Self::Line => 0.05,
         Self::Half => 0.5 / 0.9,
         Self::Page => 1.0,
      }
   }
}

/// What a key does to the message cursor, the highlight on one message.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Move {
   /// To the next newer message on screen.
   Down,
   /// To the next older message on screen.
   Up,
   /// To the newest message.
   Newest,
   /// To the oldest message loaded.
   Oldest,
   /// Scrolls the list, down or up; the cursor stays on screen.
   Scroll { amount: Amount, down: bool },
   /// To the top, middle or bottom row on screen (`H`, `M`, `L`).
   Screen(Spot),
   /// Scrolls the cursor's message to the top, middle or bottom of the
   /// screen (`zt`, `zz`, `zb`); the cursor stays on it.
   Align(Spot),
}

/// A place on screen, for `H`/`M`/`L` and `zt`/`zz`/`zb`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Spot {
   Top,
   Middle,
   Bottom,
}

/// The row `H`, `M` or `L` takes among `rows` rows on screen: the first, the
/// middle one (the upper of two) or the last.
pub const fn screen_row(rows: usize, spot: Spot) -> usize {
   let last = rows.saturating_sub(1);
   match spot {
      Spot::Top => 0,
      Spot::Middle => last / 2,
      Spot::Bottom => last,
   }
}

/// How many of Page Down's steps `zt`, `zz` or `zb` scroll to bring row
/// `row` of `rows` on screen to `spot`, down when positive, where Phoenix
/// cannot align the row itself (`align-message`). It takes the rows to be
/// of one height: a tall row (a picture) throws it off. Page Down's step is
/// 0.9 of the list's height ([`Amount::pages`]).
pub fn align_pages(row: usize, rows: usize, spot: Spot) -> f64 {
   if rows == 0 {
      return 0.0;
   }
   let rows = rows as f64;
   let row = row as f64;
   let share = match spot {
      // The row's top to the list's top.
      Spot::Top => row / rows,
      // The row's middle to the list's middle.
      Spot::Middle => (row + 0.5) / rows - 0.5,
      // The row's bottom to the list's bottom.
      Spot::Bottom => (row + 1.0) / rows - 1.0,
   };
   share / 0.9
}

/// What a key leaves behind: the mode, the prefix still pending, the presses
/// to send, in order, whether to open the page of every binding, whether
/// INSERT came with something vimcord opened, and how the message cursor
/// moves.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Step {
   pub mode:    Mode,
   pub pending: Option<Prefix>,
   pub sends:   Vec<Press>,
   pub help:    bool,
   /// In INSERT, whether vimcord opened something to type into (the quick
   /// switcher, search), which Escape must close. False after `i`, and in
   /// NORMAL.
   pub opened:  bool,
   /// In INSERT, whether what vimcord opened is the quick switcher or
   /// search, where Return picks a result: Return is then held, goes on to
   /// Discord and comes back to NORMAL. False after `i`, after a reply or an
   /// edit. In NORMAL, whether the last key was that Return, which may have
   /// left the finder open (a search with no hits): Escape is then held and
   /// goes on to Discord twice, to empty its search and close it.
   pub finder:  bool,
   /// In INSERT, whether that finder is search ([`step_search`]). False in
   /// NORMAL.
   pub search:  bool,
   /// Whether Discord's reaction picker, which `+` opened, is open, and
   /// whether the keys type into its search box or move its selection.
   pub picker:  Option<Picker>,
   pub cursor:  Option<Move>,
   /// What to do to the message under the cursor. An act that opens something
   /// to type into (a reply, an edit, the reaction picker) comes with INSERT,
   /// so what is typed while the host still opens it is text, not keys; when
   /// it fails, press.rs comes back to NORMAL.
   pub act:     Option<Act>,
   /// The pane NORMAL's keys go to next. INSERT is always in the messages
   /// pane.
   pub pane:    Pane,
   /// Whether to put Discord's keyboard focus in the pane's list, which rings
   /// a row there without opening it: set when a key picks a list pane.
   pub focus:   bool,
}

impl Step {
   fn normal(sends: Vec<Press>) -> Self {
      Self {
         mode: Mode::Normal,
         pending: None,
         sends,
         help: false,
         opened: false,
         finder: false,
         search: false,
         picker: None,
         cursor: None,
         act: None,
         pane: Pane::Messages,
         focus: false,
      }
   }

   /// Stays in NORMAL in `pane` and sends `sends`.
   fn in_pane(pane: Pane, sends: Vec<Press>) -> Self {
      Self {
         pane,
         ..Self::normal(sends)
      }
   }

   /// Acts on the message under the cursor and sends nothing.
   fn acting(act: Act) -> Self {
      Self {
         act: Some(act),
         ..Self::normal(Vec::new())
      }
   }

   /// Acts on the message under the cursor, which opens something to type
   /// into: INSERT, where Escape closes it.
   fn typing(act: Act) -> Self {
      Self {
         act: Some(act),
         opened: true,
         ..Self::insert(Vec::new())
      }
   }

   /// Moves the message cursor and sends nothing.
   fn moving(cursor: Move) -> Self {
      Self {
         cursor: Some(cursor),
         ..Self::normal(Vec::new())
      }
   }

   fn scroll(amount: Amount, down: bool) -> Self {
      Self::moving(Move::Scroll { amount, down })
   }

   /// Sends `sends`, then lets the person type: the box they open has focus.
   /// Sending something means it opened a box, which Escape later closes;
   /// `i` sends nothing.
   fn insert(sends: Vec<Press>) -> Self {
      Self {
         mode: Mode::Insert,
         pending: None,
         opened: !sends.is_empty(),
         finder: false,
         search: false,
         picker: None,
         sends,
         help: false,
         cursor: None,
         act: None,
         pane: Pane::Messages,
         focus: false,
      }
   }

   /// Sends `sends` to the message box, which move its caret or open a line,
   /// then lets the person type there. Nothing was opened, so Escape only
   /// comes back to NORMAL, as after `i`.
   fn caret(sends: Vec<Press>) -> Self {
      Self {
         opened: false,
         ..Self::insert(sends)
      }
   }

   /// Opens the quick switcher or search with `sends` and lets the person
   /// type into it: Escape closes it, Return picks a result, and both come
   /// back to NORMAL.
   fn finder(sends: Vec<Press>) -> Self {
      Self {
         finder: true,
         ..Self::insert(sends)
      }
   }

   /// As [`Step::finder`], for search, whose box Escape has to empty before it
   /// closes ([`close_search`]).
   fn search(sends: Vec<Press>) -> Self {
      Self {
         search: true,
         ..Self::finder(sends)
      }
   }

   /// Return in the quick switcher or search: goes on to Discord to pick a
   /// result and comes back to NORMAL. A search with no hits leaves the
   /// finder open with its search typed, so NORMAL holds the next Escape,
   /// which sends two: one empties the search, one closes the finder.
   fn picked() -> Self {
      Self {
         finder: true,
         ..Self::normal(vec![plain("Enter")])
      }
   }

   fn wait(prefix: Prefix) -> Self {
      Self {
         mode:    Mode::Normal,
         pending: Some(prefix),
         sends:   Vec::new(),
         help:    false,
         opened:  false,
         finder:  false,
         search:  false,
         picker:  None,
         cursor:  None,
         act:     None,
         pane:    Pane::Messages,
         focus:   false,
      }
   }
}

/// How many pages `gg` and `G` scroll where the host cannot scroll the list
/// to an end. Phoenix has no key for the top or the bottom of the message
/// list that leaves the message box alone (Home, End, Ctrl+Home and Ctrl+End
/// move its cursor), so they page instead.
pub const JUMP_PAGES: usize = 10;

/// What `key` does in `mode` with `pending`. A key that does not finish a
/// pending sequence clears it and does nothing else, as in vimcord.
///
/// The message box has focus by default, so NORMAL sends no key that acts on
/// text there: Up opens the last message to edit it, Down, Home and End move
/// the cursor. Page Up and Page Down are Phoenix's `SCROLL_UP` and
/// `SCROLL_DOWN`, a page of the message list wherever focus is.
///
/// The other keys sent are Phoenix's defaults from its keyboard shortcuts
/// list (Linux desktop build of 2026-11-23): `UNREAD_NEXT`/`_PREV`
/// Alt+Shift+Down/Up, `MENTION_CHANNEL_NEXT`/`_PREV` Ctrl+Alt+Shift+Down/Up,
/// `NAVIGATE_BACK`/`_FORWARD` Alt+Left/Right, `MARK_SERVER_READ` Shift+Escape,
/// `TOGGLE_INBOX` Ctrl+I, `TOGGLE_CHANNEL_PINS` Ctrl+P, `UPLOAD_FILE`
/// Ctrl+Shift+U, `FOCUS_SEARCH` Ctrl+F (and Ctrl+Shift+F, which vimcord sends
/// for search everywhere as ~/repos/vimcord does), `TOGGLE_MUTE` Ctrl+Shift+M,
/// `TOGGLE_DEAFEN` Ctrl+Shift+D, `USER_SETTINGS` Ctrl+,,
/// `TOGGLE_PREVIOUS_GUILD` Ctrl+Alt+Right, `TOGGLE_USERS` (the member list)
/// Ctrl+U and `JUMP_TO_FIRST_UNREAD` Shift+PageUp. Disconnecting from voice
/// has no default key, so `Space v x` does nothing yet.
///
/// In INSERT, `opened` says whether vimcord opened what the person types
/// into. Escape then goes to Discord too, to close it. After `i` it only
/// comes back to NORMAL: Discord's Escape would jump the message list to the
/// newest message and drop a reply or edit, and a second Escape, in NORMAL,
/// still reaches Discord. [`step_with`] says too whether it is the quick
/// switcher or search.
pub fn step(mode: Mode, pending: Option<Prefix>, opened: bool, key: Key) -> Step {
   step_with(mode, pending, opened, false, key)
}

/// As [`step`], where `finder` says whether it is the quick switcher or
/// search (Space Space, Ctrl+K, `/`, Space s s): Return then goes to Discord
/// too, to pick a result, and comes back to NORMAL, where `j` scrolls again.
#[cfg_attr(
   not(test),
   expect(dead_code, reason = "the plugin steps with step_in, which knows the pane")
)]
pub fn step_with(
   mode: Mode,
   pending: Option<Prefix>,
   opened: bool,
   finder: bool,
   key: Key,
) -> Step {
   step_in(Pane::Messages, mode, pending, opened, finder, key)
}

/// As [`step_with`], in `pane`. `1` to `4`, Tab and Shift+Tab pick the pane,
/// as do Ctrl-h and Ctrl-l (the pane to the left or right, stopping at the
/// ends), and picking a list pane (servers, channels, members) asks for Discord's
/// keyboard focus in its list ([`Step::focus`]), which rings a row there. In
/// the channels pane `j`/`k` send Alt+Down and Alt+Up, which open the next or
/// previous channel at once; in the servers and members panes they send
/// Down and Up, which move the ring without opening anything. In any list
/// pane `g` `g` and `G` send Home and End, and Ctrl-d and Ctrl-u
/// [`LIST_HALF_ROWS`] Downs or Ups, which move the ring only. Return, `l`
/// and `g` `x` send Enter, which opens the ringed row
/// and goes back to the messages pane. Escape goes back too, sending nothing;
/// every other
/// key does what it does in the messages pane, and stays in the pane until
/// INSERT.
pub fn step_in(
   pane: Pane,
   mode: Mode,
   pending: Option<Prefix>,
   opened: bool,
   finder: bool,
   key: Key,
) -> Step {
   if mode == Mode::Normal && pending.is_none() {
      let to = match key {
         Key::One => Some(Pane::Servers),
         Key::Two => Some(Pane::Channels),
         Key::Three => Some(Pane::Messages),
         Key::Four => Some(Pane::Members),
         Key::Tab => Some(pane.next()),
         Key::ShiftTab => Some(pane.prev()),
         Key::CtrlH => Some(pane.left()),
         Key::CtrlL => Some(pane.right()),
         Key::Escape if pane.is_list() => Some(Pane::Messages),
         _ => None,
      };
      if let Some(to) = to {
         return Step {
            focus: to.is_list(),
            ..Step::in_pane(to, Vec::new())
         };
      }
      if pane == Pane::Channels {
         match key {
            // Phoenix's next and previous channel (`CHANNEL_NEXT`/`_PREV`,
            // Alt+Down/Up) open the channel at once, as ? says; Down and Up
            // would only move the ring.
            Key::J => return Step::in_pane(pane, vec![alt("Down")]),
            Key::K => return Step::in_pane(pane, vec![alt("Up")]),
            _ => {},
         }
      }
      if pane.is_list() {
         match key {
            Key::J => return Step::in_pane(pane, vec![plain("Down")]),
            Key::K => return Step::in_pane(pane, vec![plain("Up")]),
            // The ring goes to the list's last row, or half the list down or
            // up. In the channels pane too they only ring a row, which
            // Return opens: the ring stops on voice channels, which Enter
            // would join, and on categories, which it would fold.
            Key::ShiftG => return Step::in_pane(pane, vec![plain("End")]),
            Key::CtrlD => return Step::in_pane(pane, vec![plain("Down"); LIST_HALF_ROWS]),
            Key::CtrlU => return Step::in_pane(pane, vec![plain("Up"); LIST_HALF_ROWS]),
            // Discord gives the message box its focus once a channel opens,
            // so the ring keys would reach it: back to the messages pane.
            // `l` opens the ringed row too, as in vimcord.
            Key::Enter | Key::L => return Step::normal(vec![plain("Enter")]),
            // The caret keys would send Home, End and Shift+Enter to the
            // list, which holds Discord's focus: they type as `i` does.
            Key::ShiftA | Key::ShiftI | Key::O | Key::ShiftO => return Step::insert(Vec::new()),
            _ => {},
         }
      }
   }
   // `g` `g` rings the list's first row, as it goes to the oldest message
   // in the messages pane.
   if mode == Mode::Normal && pending == Some(Prefix::G) && key == Key::G && pane.is_list() {
      return Step::in_pane(pane, vec![plain("Home")]);
   }
   let step = step_keys(mode, pending, opened, finder, key);
   match step.mode {
      Mode::Normal => Step { pane, ..step },
      Mode::Insert => step,
   }
}

/// What closes Discord's search from INSERT, whatever is in its box. Discord's
/// Escape empties a box that holds anything (the 'in: <channel>' chip `/` puts
/// there in a server, typed text) and closes only an empty one: two Escapes
/// or one, and vimcord does not see what was typed, pasted or deleted. One
/// Escape too many reaches the chat and marks the channel read. So a period
/// goes in first, and it is always two. Ctrl+F before it puts the focus back
/// in the box (it stays open when it has it already), so after a
/// click elsewhere the period does not land in the message box. In a channel
/// with no search box it could, unsent. Not a space: that would press the
/// button or row Discord's focus is on, should no search be there.
///
/// The quick switcher closes the same way (task B130): its Escape too empties
/// a box that holds anything and closes an empty one, and while it is open
/// Ctrl+F does nothing. When a click closed it first, Ctrl+F opens search,
/// which takes the period and both Escapes, so none reaches the chat
/// (where there is a search box, as above).
fn close_search() -> Step {
   Step::normal(vec![ctrl("F"), plain("."), plain("Escape"), plain("Escape")])
}

/// What `key` does in INSERT when what vimcord opened is search
/// ([`Step::search`]). `None` for Return, which picks a result as in the
/// quick switcher: [`step_at`] has it. With no channel open (`in_channel`
/// false: the Friends page) Discord has no search to open or close, and Escape
/// goes on alone.
pub fn step_search(key: Key, in_channel: bool) -> Option<Step> {
   match key {
      Key::Enter => None,
      Key::Escape if !in_channel => Some(Step::normal(vec![plain("Escape")])),
      Key::Escape => Some(close_search()),
      _ => Some(Step {
         opened: true,
         ..Step::search(Vec::new())
      }),
   }
}

/// Where the keys go while Discord's reaction picker, which `+` opened, is
/// open.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Picker {
   /// INSERT: letters go to the picker's search box. Escape moves.
   Typing,
   /// NORMAL: `h` `j` `k` `l` move the emoji selection, `i` types again and
   /// Escape closes the picker.
   Moving,
}

/// INSERT in Discord's reaction picker, which `+` opened: letters go to its
/// search box, Return reacts and Escape switches to moving its selection.
pub fn picker_typing() -> Step {
   Step {
      opened: true,
      finder: true,
      picker: Some(Picker::Typing),
      ..Step::insert(Vec::new())
   }
}

/// NORMAL in Discord's reaction picker, sending `sends` to it.
fn picker_moving(sends: Vec<Press>) -> Step {
   Step {
      picker: Some(Picker::Moving),
      ..Step::normal(sends)
   }
}

/// What `key` does in Discord's reaction picker. Return reacts with the
/// selected emoji in either mode, as a click on it does, and comes back to
/// NORMAL. Typing, Escape switches to moving, sending nothing, so the
/// search stays. Moving, `h` `j` `k` `l` send the arrows, which move the
/// selection, `i` types again, Escape goes on to Discord to close the picker
/// and comes back to NORMAL, and every other key does nothing.
pub fn step_picker(picker: Picker, key: Key) -> Step {
   match (picker, key) {
      (_, Key::Enter) => Step::normal(vec![plain("Enter")]),
      (Picker::Typing, Key::Escape) => picker_moving(Vec::new()),
      (Picker::Typing, _) => picker_typing(),
      (Picker::Moving, Key::Escape) => Step::normal(vec![plain("Escape")]),
      (Picker::Moving, Key::I) => picker_typing(),
      (Picker::Moving, Key::H) => picker_moving(vec![plain("Left")]),
      (Picker::Moving, Key::J) => picker_moving(vec![plain("Down")]),
      (Picker::Moving, Key::K) => picker_moving(vec![plain("Up")]),
      (Picker::Moving, Key::L) => picker_moving(vec![plain("Right")]),
      (Picker::Moving, _) => picker_moving(Vec::new()),
   }
}

/// As [`step_in`], with Discord's reaction picker open or not
/// ([`step_picker`]).
pub fn step_at(
   pane: Pane,
   mode: Mode,
   pending: Option<Prefix>,
   opened: bool,
   finder: bool,
   picker: Option<Picker>,
   key: Key,
) -> Step {
   match picker {
      Some(picker) => step_picker(picker, key),
      None => step_in(pane, mode, pending, opened, finder, key),
   }
}

/// What `key` does in the messages pane.
fn step_keys(mode: Mode, pending: Option<Prefix>, opened: bool, finder: bool, key: Key) -> Step {
   if mode == Mode::Insert {
      return match key {
         Key::Escape if opened && finder => close_search(),
         Key::Escape if opened => Step::normal(vec![plain("Escape")]),
         Key::Escape => Step::normal(Vec::new()),
         Key::Enter if finder => Step::picked(),
         _ => Step {
            opened,
            finder,
            ..Step::insert(Vec::new())
         },
      };
   }
   match (pending, key) {
      // Right after a finder's Return: a switcher it left open still holds
      // the typed search, which Discord's first Escape only empties; the
      // second closes it (task B123).
      (None, Key::Escape) if finder => Step::normal(vec![plain("Escape"), plain("Escape")]),
      // Ctrl+K there would close that switcher, not open one, and leave the
      // message box to type into: close it first, then open a new one.
      (None, Key::CtrlK) if finder => {
         Step::finder(vec![plain("Escape"), plain("Escape"), ctrl("K")])
      },
      (Some(Prefix::G), Key::G) => Step::moving(Move::Oldest),
      (Some(Prefix::G), Key::T) => Step::normal(vec![ctrl_alt("Down")]),
      (Some(Prefix::G), Key::ShiftT) => Step::normal(vec![ctrl_alt("Up")]),
      (Some(Prefix::G), Key::D) => Step::acting(Act::GoToReplied),
      (Some(Prefix::G), Key::I) => Step::normal(vec![press("PageUp", false, true, false)]),
      (Some(Prefix::Y), Key::Y) => Step::acting(Act::CopyText),
      (Some(Prefix::Y), Key::L) => Step::acting(Act::CopyLink),
      (Some(Prefix::Y), Key::I) => Step::acting(Act::CopyId),
      (Some(Prefix::Space), Key::Space | Key::F) => Step::finder(vec![ctrl("K")]),
      (Some(Prefix::Space), Key::M) => Step::normal(vec![ctrl("U")]),
      (Some(Prefix::Space), Key::R) => Step::normal(vec![press("Escape", false, true, false)]),
      (Some(Prefix::Space), Key::I | Key::N) => Step::normal(vec![ctrl("I")]),
      (Some(Prefix::Space), Key::P) => Step::normal(vec![ctrl("P")]),
      (Some(Prefix::Space), Key::A) => Step::normal(vec![press("U", true, true, false)]),
      (Some(Prefix::Space), Key::Comma) => Step::normal(vec![ctrl(",")]),
      (Some(Prefix::Space), Key::Backtick) => Step::normal(vec![ctrl_alt("Right")]),
      (Some(Prefix::Space), Key::S) => Step::wait(Prefix::SpaceS),
      (Some(Prefix::Space), Key::V) => Step::wait(Prefix::SpaceV),
      (Some(Prefix::SpaceS), Key::S) => Step::search(vec![ctrl("F")]),
      (Some(Prefix::SpaceS), Key::G) => Step::search(vec![press("F", true, true, false)]),
      (Some(Prefix::Z), Key::Z) => Step::moving(Move::Align(Spot::Middle)),
      (Some(Prefix::Z), Key::T) => Step::moving(Move::Align(Spot::Top)),
      (Some(Prefix::Z), Key::B) => Step::moving(Move::Align(Spot::Bottom)),
      (Some(Prefix::SpaceV), Key::M) => Step::normal(vec![press("M", true, true, false)]),
      (Some(Prefix::SpaceV), Key::D) => Step::normal(vec![press("D", true, true, false)]),
      (Some(Prefix::Next), Key::U) => Step::normal(vec![press("Down", false, true, true)]),
      (Some(Prefix::Prev), Key::U) => Step::normal(vec![press("Up", false, true, true)]),
      (Some(Prefix::Next), Key::M) => Step::normal(vec![press("Down", true, true, true)]),
      (Some(Prefix::Prev), Key::M) => Step::normal(vec![press("Up", true, true, true)]),
      // Backspace takes back the last key typed, as LazyVim's which-key does.
      (Some(prefix), Key::Backspace) => match prefix.parent() {
         Some(parent) => Step::wait(parent),
         None => Step::normal(Vec::new()),
      },
      (Some(_), _) => Step::normal(Vec::new()),
      // `a` types as `i` does: Phoenix's message box has no place after the
      // cursor to append at.
      (None, Key::I | Key::A) => Step::insert(Vec::new()),
      // Vim's other INSERT keys place the caret in the message box first.
      (None, Key::ShiftA) => Step::caret(vec![ctrl("End")]),
      (None, Key::ShiftI) => Step::caret(vec![ctrl("Home")]),
      (None, Key::O) => Step::caret(vec![plain("End"), press("Enter", false, true, false)]),
      (None, Key::ShiftO) => {
         Step::caret(vec![plain("Home"), press("Enter", false, true, false), plain("Up")])
      },
      (None, Key::ShiftH) => Step::moving(Move::Screen(Spot::Top)),
      (None, Key::ShiftM) => Step::moving(Move::Screen(Spot::Middle)),
      (None, Key::ShiftL) => Step::moving(Move::Screen(Spot::Bottom)),
      (None, Key::Z) => Step::wait(Prefix::Z),
      (None, Key::BracketRight) => Step::wait(Prefix::Next),
      (None, Key::BracketLeft) => Step::wait(Prefix::Prev),
      (None, Key::CtrlO) => Step::normal(vec![alt("Left")]),
      (None, Key::CtrlI) => Step::normal(vec![alt("Right")]),
      (None, Key::Slash) => Step::search(vec![ctrl("F")]),
      (None, Key::CtrlK) => Step::finder(vec![ctrl("K")]),
      (None, Key::Question) => Step {
         help: true,
         ..Step::normal(Vec::new())
      },
      (None, Key::J) => Step::moving(Move::Down),
      (None, Key::K) => Step::moving(Move::Up),
      (None, Key::U) => Step::scroll(Amount::Page, false),
      (None, Key::D) => Step::scroll(Amount::Page, true),
      (None, Key::CtrlE) => Step::scroll(Amount::Line, true),
      (None, Key::CtrlY) => Step::scroll(Amount::Line, false),
      (None, Key::CtrlD) => Step::scroll(Amount::Half, true),
      (None, Key::CtrlU) => Step::scroll(Amount::Half, false),
      (None, Key::CtrlF) => Step::scroll(Amount::Page, true),
      (None, Key::CtrlB) => Step::scroll(Amount::Page, false),
      (None, Key::ShiftG) => Step::moving(Move::Newest),
      (None, Key::ShiftJ) => Step::normal(vec![alt("Down")]),
      (None, Key::ShiftK) => Step::normal(vec![alt("Up")]),
      (None, Key::G) => Step::wait(Prefix::G),
      (None, Key::Space) => Step::wait(Prefix::Space),
      (None, Key::Y) => Step::wait(Prefix::Y),
      (None, Key::R) => Step::typing(Act::Reply { ping: true }),
      (None, Key::ShiftR) => Step::typing(Act::Reply { ping: false }),
      (None, Key::E) => Step::typing(Act::Edit),
      (None, Key::X) => Step::acting(Act::Delete),
      (None, Key::Plus) => Step {
         act: Some(Act::React),
         ..picker_typing()
      },
      (None, Key::P) => Step::acting(Act::Pin),
      (None, Key::F) => Step::acting(Act::Forward),
      (None, Key::ShiftU) => Step::acting(Act::MarkUnread),
      (None, Key::Enter) => Step::acting(Act::Open),
      (
         None,
         Key::T
         | Key::ShiftT
         | Key::M
         | Key::S
         | Key::V
         | Key::L
         | Key::N
         | Key::B
         | Key::H
         | Key::CtrlH
         | Key::CtrlL
         | Key::Comma
         | Key::Backtick
         | Key::Escape
         | Key::One
         | Key::Two
         | Key::Three
         | Key::Four
         | Key::Tab
         | Key::ShiftTab
         | Key::Backspace
         | Key::Unbound,
      ) => Step::normal(Vec::new()),
   }
}

/// Where a message key's act goes, by whether the message cursor is on screen.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Target {
   /// The act runs on this message.
   Message(u64),
   /// No message cursor: the key goes on to Discord, with no toast.
   Discord(Press),
   /// No message cursor: a toast asks for one.
   NoCursor,
}

/// Where `act` goes with the message cursor on message `cursor`, or on none.
/// Return with none is Discord's own Enter, which sends what is in the
/// message box: a draft left there by Escape, a pasted file (task B125).
pub fn target(act: Act, cursor: Option<u64>) -> Target {
   match (cursor, act) {
      (Some(id), _) => Target::Message(id),
      (None, Act::Open) => Target::Discord(plain("Enter")),
      (None, _) => Target::NoCursor,
   }
}

/// Every binding in NORMAL, for the page `?` opens: its keys as typed, and
/// what it does.
pub const BINDINGS: &[(&str, &str)] = &[
   ("i", "type (INSERT); Escape comes back"),
   ("a", "type (INSERT) as i does"),
   ("A / I", "type at the end / start of the message box"),
   ("o / O", "type on a new line below / above"),
   ("j / k", "cursor down / up a message"),
   ("G / g g", "newest / oldest message"),
   ("H", "cursor to the top message on screen"),
   ("M", "cursor to the middle message on screen"),
   ("L", "cursor to the bottom message on screen"),
   ("z z", "scroll the cursor's message to the middle"),
   ("z t / z b", "scroll the cursor's message to the top / bottom"),
   ("Ctrl-e / Ctrl-y", "scroll down / up a line"),
   ("Ctrl-d / Ctrl-u", "scroll down / up half a page"),
   ("Ctrl-f / Ctrl-b", "scroll down / up a page"),
   ("d / u", "scroll the messages down / up a page"),
   ("r / R", "reply with / without ping"),
   ("e", "edit your message"),
   ("x", "delete the message (asks first)"),
   ("y y", "copy the message's text"),
   ("y l", "copy the message's link"),
   ("y i", "copy the message's ID"),
   ("+", "react"),
   ("p", "pin or unpin the message"),
   ("f", "forward the message to a DM"),
   ("U", "mark unread from the message"),
   ("g d", "go to the message it replies to"),
   ("g i", "first unread message"),
   ("Return", "open the message's image, video or link; no cursor: send what you typed"),
   ("J / K", "next / previous channel"),
   ("g t / g T", "next / previous server"),
   ("] u / [ u", "next / previous unread channel"),
   ("] m / [ m", "next / previous channel with a mention"),
   ("1", "servers pane (j / k move, g g / G / Ctrl-d / Ctrl-u ring further, Return opens)"),
   ("2", "channels pane (j / k open the next / previous; g g / G / Ctrl-d / Ctrl-u ring, Return opens)"),
   ("3", "messages pane (Escape or Return also)"),
   ("4", "members pane (j / k move, g g / G / Ctrl-d / Ctrl-u ring further; Space m shows it)"),
   ("Tab / Shift-Tab", "next / previous pane"),
   ("Ctrl-h / Ctrl-l", "pane to the left / right"),
   ("l", "open the ringed row (in a list pane)"),
   // In a list pane they move Discord's ring: the which-key box shows each
   // beside what it does in the messages pane.
   ("g g / G", "first / last row in a list"),
   ("Ctrl-d / Ctrl-u", "8 rows down / up in a list"),
   ("Escape", "back out: keys typed, list pane, reply, then mark the channel read"),
   ("Ctrl-i / Ctrl-o", "forward / back"),
   ("Space Space, Space f or Ctrl-k", "quick switcher (then type)"),
   ("/ or Space s s", "search (then type)"),
   ("Space s g", "search everywhere (then type)"),
   ("Space i or Space n", "inbox"),
   ("Space p", "pins"),
   ("Space m", "show / hide members (in a DM: the profile)"),
   ("Space a", "attach a file"),
   ("Space r", "mark the server read"),
   ("Space v m / Space v d", "mute / deafen"),
   ("Space ,", "Discord settings"),
   ("Space `", "between the last server and your DMs"),
   ("?", "this page"),
];

/// Each key sequence one [`BINDINGS`] entry's keys name, as typed: `j / k` is
/// `j` and `k`, `Space Space, Space f or Ctrl-k` is all three.
#[cfg(test)]
pub fn binding_keys(keys: &str) -> impl Iterator<Item = &str> {
   keys.split(" or ")
      .flat_map(|part| part.split(", "))
      .flat_map(|part| part.split(" / "))
      .map(str::trim)
}

/// [`BINDINGS`] as one block of lines, the keys padded to one width so what
/// each does lines up in a column, for one code block on the page `?` opens.
pub fn bindings_text() -> String {
   let width = BINDINGS
      .iter()
      .map(|(keys, _)| keys.chars().count())
      .max()
      .unwrap_or(0);
   BINDINGS
      .iter()
      .map(|(keys, does)| format!("{keys:<width$}   {does}"))
      .collect::<Vec<_>>()
      .join("\n")
}

/// The mode's block on the status bar, like Vim's mode line.
pub const fn mode_label(mode: Mode) -> &'static str {
   match mode {
      Mode::Normal => "-- NORMAL --",
      Mode::Insert => "-- INSERT --",
   }
}

/// The mode block's fill, 0xRRGGBB: blue for NORMAL and green for INSERT, as
/// lualine's default theme has them.
pub const fn mode_color(mode: Mode) -> u32 {
   match mode {
      Mode::Normal => 0x61_AF_EF,
      Mode::Insert => 0x98_C3_79,
   }
}

/// The pending keys after the mode block, if any.
pub const fn pending_label(pending: Option<Prefix>) -> Option<&'static str> {
   match pending {
      None => None,
      Some(Prefix::G) => Some("g"),
      Some(Prefix::Space) => Some("Space"),
      Some(Prefix::Next) => Some("]"),
      Some(Prefix::Prev) => Some("["),
      Some(Prefix::SpaceV) => Some("Space v"),
      Some(Prefix::SpaceS) => Some("Space s"),
      Some(Prefix::Y) => Some("y"),
      Some(Prefix::Z) => Some("z"),
   }
}

/// The status bar's tags, past every key's.
pub const STATUS_TAG: u32 = 100;

#[cfg(test)]
mod tests {
   use super::*;

   /// Runs `keys` from NORMAL with nothing pending.
   fn run(keys: &[Key]) -> Step {
      let mut state = Step::normal(Vec::new());
      for key in keys {
         state = state.search.then(|| step_search(*key, true)).flatten().unwrap_or_else(|| {
            step_in(state.pane, state.mode, state.pending, state.opened, state.finder, *key)
         });
      }
      state
   }

   /// Whether some [`BINDINGS`] entry's keys are `keys`, or name it among
   /// their alternatives.
   fn has_binding(keys: &str) -> bool {
      BINDINGS
         .iter()
         .any(|(bound, _)| *bound == keys || binding_keys(bound).any(|one| one == keys))
   }

   #[test]
   fn the_keys_page_has_one_entry_per_action() {
      // The quick switcher once (it was three entries) and the inbox once
      // (it was two), with all their keys.
      for (i, (_, does)) in BINDINGS.iter().enumerate() {
         let again = BINDINGS[i + 1..].iter().find(|(_, other)| other == does);
         assert!(again.is_none(), "{does:?} twice: {again:?}");
      }
      for keys in ["Space Space", "Space f", "Ctrl-k", "Space i", "Space n"] {
         assert!(has_binding(keys), "{keys:?}");
      }
   }

   #[test]
   fn digits_pick_the_pane() {
      for (key, pane) in [
         (Key::One, Pane::Servers),
         (Key::Two, Pane::Channels),
         (Key::Three, Pane::Messages),
         (Key::Four, Pane::Members),
      ] {
         let picked = Step {
            focus: pane.is_list(),
            ..Step::in_pane(pane, Vec::new())
         };
         assert_eq!(run(&[key]), picked, "{key:?}");
         // From any other pane too.
         assert_eq!(run(&[Key::Four, key]).pane, pane, "{key:?}");
         assert!(Key::held(Mode::Normal).contains(&key), "{key:?}");
         assert!(!Key::held(Mode::Insert).contains(&key), "{key:?}");
      }
      assert_eq!(Key::One.shortcut(), ("1", false));
      assert_eq!(Key::Four.shortcut(), ("4", false));
      assert!(!unbound(Mode::Normal).contains(&("2", false)));
      // Shifted, they still do nothing.
      assert!(unbound(Mode::Normal).contains(&("2", true)));
      // A waiting prefix eats them, and INSERT types them.
      assert_eq!(run(&[Key::G, Key::Two]), Step::normal(Vec::new()));
      assert_eq!(run(&[Key::I, Key::Two]).mode, Mode::Insert);
      assert_eq!(run(&[Key::I, Key::Two]).pane, Pane::Messages);
   }

   #[test]
   fn tab_and_shift_tab_step_through_the_panes_and_wrap() {
      assert_eq!(run(&[Key::Tab]).pane, Pane::Members);
      assert_eq!(run(&[Key::Tab, Key::Tab]).pane, Pane::Servers);
      assert_eq!(run(&[Key::Tab, Key::Tab, Key::Tab]).pane, Pane::Channels);
      assert_eq!(run(&[Key::ShiftTab]).pane, Pane::Channels);
      assert_eq!(run(&[Key::ShiftTab, Key::ShiftTab]).pane, Pane::Servers);
      assert_eq!(run(&[Key::ShiftTab, Key::ShiftTab, Key::ShiftTab]).pane, Pane::Members);
      for pane in Pane::ALL {
         assert_eq!(pane.next().prev(), pane);
      }
      assert_eq!(Key::Tab.shortcut(), ("Tab", false));
      assert_eq!(Key::ShiftTab.shortcut(), ("Tab", true));
      assert!(Key::held(Mode::Normal).contains(&Key::Tab));
      assert!(Key::held(Mode::Normal).contains(&Key::ShiftTab));
      // INSERT lets Tab through, for Discord's autocomplete.
      assert!(!Key::held(Mode::Insert).contains(&Key::Tab));
      assert!(run(&[Key::Tab]).sends.is_empty());
   }

   #[test]
   fn picking_a_list_pane_asks_for_discords_focus_there() {
      // Tab and Shift-Tab onto a list pane ask too, and the messages pane never.
      assert!(run(&[Key::Tab]).focus);
      assert!(run(&[Key::ShiftTab]).focus);
      assert!(!run(&[Key::Two, Key::Tab]).focus);
      assert!(!run(&[Key::Two, Key::Three]).focus);
      // Picking the pane it is in asks again, as the focus may have moved.
      assert!(run(&[Key::Two, Key::Two]).focus);
      // Only the key that picks the pane asks; the keys after it do not.
      assert!(!run(&[Key::Two, Key::J]).focus);
      assert!(!run(&[Key::Two, Key::Escape]).focus);
   }

   #[test]
   fn j_k_and_return_in_a_list_pane_move_discords_ring_and_open_its_row() {
      for (pane_key, pane) in [(Key::One, Pane::Servers), (Key::Four, Pane::Members)] {
         assert_eq!(run(&[pane_key, Key::J]), Step::in_pane(pane, vec![plain("Down")]));
         assert_eq!(run(&[pane_key, Key::K]), Step::in_pane(pane, vec![plain("Up")]));
         for key in [Key::J, Key::K] {
            assert!(run(&[pane_key, key]).sends.iter().all(list_key), "{key:?}");
         }
      }
      for pane_key in [Key::One, Key::Two, Key::Four] {
         // Return opens the ringed row and goes back to the messages pane,
         // where j moves the message cursor.
         assert_eq!(run(&[pane_key, Key::Enter]), Step::normal(vec![plain("Enter")]));
         assert_eq!(run(&[pane_key, Key::Enter, Key::J]), Step::moving(Move::Down));
         assert!(run(&[pane_key, Key::Enter]).sends.iter().all(list_key));
      }
      // J's Alt+Down and a finder's Enter are not ring keys.
      assert!(!list_key(&alt("Down")));
      assert!(run(&[Key::Two, Key::ShiftJ]).sends.iter().all(|press| !list_key(press)));
      // In the messages pane j and k move the message cursor.
      assert_eq!(run(&[Key::Two, Key::Three, Key::J]), Step::moving(Move::Down));
      assert_eq!(run(&[Key::Tab, Key::Tab, Key::Tab, Key::Tab, Key::K]), Step::moving(Move::Up));
   }

   #[test]
   fn j_and_k_in_the_channels_pane_open_the_next_and_previous_channel() {
      // Phoenix's CHANNEL_NEXT / _PREV (Alt+Down/Up) open the channel, as ?
      // says; the ring keys Down and Up only moved Discord's ring (B62).
      assert_eq!(run(&[Key::Two, Key::J]), Step::in_pane(Pane::Channels, vec![alt("Down")]));
      assert_eq!(run(&[Key::Two, Key::K]), Step::in_pane(Pane::Channels, vec![alt("Up")]));
      // Again and again, staying in the pane, and not ring keys, so they go
      // whether or not the channel list holds Discord's focus.
      assert_eq!(
         run(&[Key::Two, Key::J, Key::J, Key::K]),
         Step::in_pane(Pane::Channels, vec![alt("Up")])
      );
      for key in [Key::J, Key::K] {
         assert!(run(&[Key::Two, key]).sends.iter().all(|press| !list_key(press)), "{key:?}");
      }
      // Ctrl-h onto the channels pane does the same.
      assert_eq!(run(&[Key::CtrlH, Key::J]), Step::in_pane(Pane::Channels, vec![alt("Down")]));
      // The keys page promises it.
      assert!(BINDINGS.iter().any(|(keys, does)| *keys == "2" && does.contains("j / k open")));
   }

   #[test]
   fn the_channel_list_rings_a_row_once_the_focus_comes_into_it() {
      // B75: the focus jump lands on the DM list itself, not a row, so End
      // (G), Home (g g) and Down (Ctrl-d) moved nothing and Return opened
      // nothing. Shift+Tab, Tab rings the row the list last rang.
      let shift_tab = press("Tab", false, true, false);
      assert_eq!(ring_row_after_focus(Pane::Channels, false), vec![shift_tab, plain("Tab")]);
      // The list held the focus already: its ringed row stays.
      assert_eq!(ring_row_after_focus(Pane::Channels, true), vec![]);
      for pane in [Pane::Servers, Pane::Members, Pane::Messages] {
         assert_eq!(ring_row_after_focus(pane, false), vec![], "{pane:?}");
      }
      // Tab is no ring key: the message box holding the focus would take it.
      assert!(!list_key(&plain("Tab")));
      assert!(!list_key(&shift_tab));
   }

   #[test]
   fn gg_big_g_ctrl_d_and_ctrl_u_in_a_list_pane_move_the_ring_not_the_messages() {
      // B65: they fell through to the messages pane and scrolled the chat.
      let jumps: [(&[Key], &str); 4] = [
         (&[Key::G, Key::G], "Home"),
         (&[Key::ShiftG], "End"),
         (&[Key::CtrlD], "Down"),
         (&[Key::CtrlU], "Up"),
      ];
      for (pane_key, pane) in
         [(Key::One, Pane::Servers), (Key::Two, Pane::Channels), (Key::Four, Pane::Members)]
      {
         for (keys, sent) in jumps {
            let mut typed = vec![pane_key];
            typed.extend_from_slice(keys);
            let step = run(&typed);
            assert_eq!(step.cursor, None, "{pane:?} {keys:?} scrolled the messages");
            assert_eq!(step.pane, pane, "{pane:?} {keys:?}");
            assert_eq!(step.mode, Mode::Normal, "{pane:?} {keys:?}");
            assert!(!step.sends.is_empty(), "{pane:?} {keys:?} sent nothing");
            assert!(step.sends.iter().all(|press| press.key == sent), "{pane:?} {keys:?}");
            assert!(step.sends.iter().all(list_key), "{pane:?} {keys:?}");
         }
      }
      assert_eq!(run(&[Key::One, Key::CtrlD]).sends.len(), LIST_HALF_ROWS);
      // In the messages pane they still scroll the messages.
      assert_eq!(run(&[Key::G, Key::G]), Step::moving(Move::Oldest));
      assert_eq!(run(&[Key::Two, Key::Three, Key::ShiftG]), Step::moving(Move::Newest));
      // The keys page names them in the list panes' rows and rows of their own.
      for pane_key in ["1", "2", "4"] {
         let (_, does) = BINDINGS.iter().find(|(keys, _)| *keys == pane_key).expect("a pane row");
         assert!(does.contains("g g / G / Ctrl-d / Ctrl-u"), "{does}");
      }
      assert!(BINDINGS.iter().any(|(keys, does)| *keys == "g g / G" && does.contains("in a list")));
   }

   #[test]
   fn j_and_k_in_the_servers_pane_move_the_ring_as_the_keys_page_says() {
      // Down and Up move Discord's ring, so a folder can be ringed and opened
      // with Return; g t / g T open the next or previous server (B63).
      assert_eq!(run(&[Key::One, Key::J]), Step::in_pane(Pane::Servers, vec![plain("Down")]));
      assert_eq!(run(&[Key::One, Key::K]), Step::in_pane(Pane::Servers, vec![plain("Up")]));
      assert_eq!(run(&[Key::One, Key::Enter]), Step::normal(vec![plain("Enter")]));
      let (_, does) = BINDINGS.iter().find(|(keys, _)| *keys == "1").expect("the 1 row");
      assert!(does.contains("j / k move"), "{does}");
      assert!(does.contains("Return opens"), "{does}");
      assert!(!does.contains("open the next"), "{does}");
   }

   #[test]
   fn escape_and_three_in_a_list_pane_go_back_to_messages() {
      for pane_key in [Key::One, Key::Two, Key::Four] {
         for back in [Key::Escape, Key::Three] {
            assert_eq!(run(&[pane_key, back]), Step::normal(Vec::new()), "{pane_key:?} {back:?}");
         }
         // A list pane holds both, the messages pane only Return (which
         // opens the message there).
         let pane = run(&[pane_key]).pane;
         for held in [Key::Escape, Key::Enter] {
            assert!(Key::held_in(Mode::Normal, pane, false, false).contains(&held), "{pane:?}");
         }
         assert!(!Key::held_in(Mode::Normal, Pane::Messages, false, false).contains(&Key::Escape));
         assert!(Key::held_in(Mode::Normal, Pane::Messages, false, false).contains(&Key::Enter));
         // INSERT holds as it did.
         assert_eq!(Key::held_in(Mode::Insert, pane, false, false), Key::held(Mode::Insert));
      }
      assert_eq!(
         Key::held_in(Mode::Normal, Pane::Messages, true, false),
         Key::held_with_keys_page(Mode::Normal, true)
      );
   }

   #[test]
   fn other_keys_work_in_a_list_pane_and_insert_leaves_it() {
      // J still opens the next channel, the pane stays.
      assert_eq!(run(&[Key::Two, Key::ShiftJ]), Step::in_pane(Pane::Channels, vec![alt("Down")]));
      // A prefix waits there and finishes as usual.
      assert_eq!(run(&[Key::One, Key::G]).pane, Pane::Servers);
      assert_eq!(run(&[Key::One, Key::G, Key::T]).sends, vec![ctrl_alt("Down")]);
      assert_eq!(run(&[Key::One, Key::G, Key::T]).pane, Pane::Servers);
      // INSERT is always in the messages pane, and comes back there.
      assert_eq!(run(&[Key::Two, Key::I]).pane, Pane::Messages);
      assert_eq!(run(&[Key::Two, Key::Slash, Key::Escape]), close_search());
      assert_eq!(run(&[Key::Two, Key::CtrlK, Key::Enter]), Step::picked());
   }

   #[test]
   fn status_bar_names_the_pane_with_its_key() {
      assert_eq!(pane_label(Pane::Servers), "1 servers");
      assert_eq!(pane_label(Pane::Channels), "2 channels");
      assert_eq!(pane_label(Pane::Messages), "3 messages");
      assert_eq!(pane_label(Pane::Members), "4 members");
      for keys in ["1", "2", "3", "4", "Tab / Shift-Tab"] {
         assert!(BINDINGS.iter().any(|(bound, _)| *bound == keys), "{keys:?}");
      }
   }

   /// Keys that act on the text when the message box has focus: Up edits
   /// the last message, the others move the cursor.
   fn edits_text(press: &Press) -> bool {
      matches!(press.key, "Up" | "Down" | "Home" | "End") && !press.alt
   }

   #[test]
   fn gg_goes_to_the_oldest_message() {
      assert_eq!(run(&[Key::G]), Step::wait(Prefix::G));
      assert_eq!(run(&[Key::G, Key::G]), Step::moving(Move::Oldest));
      assert!(run(&[Key::G, Key::G]).sends.is_empty());
   }

   #[test]
   fn big_g_goes_to_the_newest_message() {
      assert_eq!(run(&[Key::ShiftG]), Step::moving(Move::Newest));
   }

   #[test]
   fn ctrl_keys_scroll_a_line_half_a_page_and_a_page() {
      for (key, amount, down) in [
         (Key::CtrlE, Amount::Line, true),
         (Key::CtrlY, Amount::Line, false),
         (Key::CtrlD, Amount::Half, true),
         (Key::CtrlU, Amount::Half, false),
         (Key::CtrlF, Amount::Page, true),
         (Key::CtrlB, Amount::Page, false),
      ] {
         assert_eq!(run(&[key]).cursor, Some(Move::Scroll { amount, down }), "{key:?}");
         assert!(run(&[key]).sends.is_empty(), "{key:?}");
         assert!(key.ctrl(), "{key:?}");
         assert!(!Key::held(Mode::Insert).contains(&key), "{key:?}");
      }
      assert!(Amount::Line.pages() < Amount::Half.pages());
      assert!(Amount::Half.pages() < Amount::Page.pages());
      // Held with Ctrl, so plain b is held for z b and alone does nothing;
      // plain e, y and f are message keys.
      assert!(Key::held(Mode::Normal).contains(&Key::B));
      assert_eq!(run(&[Key::B]), Step::normal(Vec::new()));
      for key in [Key::E, Key::Y, Key::F] {
         assert!(!key.ctrl(), "{key:?}");
      }
      // A pending prefix eats them.
      assert_eq!(run(&[Key::G, Key::CtrlD]), Step::normal(Vec::new()));
   }

   #[test]
   fn normal_never_edits_the_message_box() {
      for first in Key::held(Mode::Normal) {
         for second in Key::held(Mode::Normal) {
            let step = run(&[*first, *second]);
            // A list pane's ring keys go only once the list holds Discord's
            // focus (press.rs), never to the message box.
            if step.pane.is_list() && step.sends.iter().all(list_key) {
               continue;
            }
            // A, I, o and O move the caret or open a line on their way to
            // INSERT: that is what they are for.
            if step.mode == Mode::Insert && !step.opened {
               continue;
            }
            assert!(
               !step.sends.iter().any(edits_text),
               "{first:?} {second:?} sends {:?}",
               step.sends
            );
         }
      }
   }

   #[test]
   fn gt_and_big_gt_switch_servers() {
      assert_eq!(run(&[Key::G, Key::T]), Step::normal(vec![ctrl_alt("Down")]));
      assert_eq!(run(&[Key::G, Key::ShiftT]), Step::normal(vec![ctrl_alt("Up")]));
   }

   #[test]
   fn j_k_and_shifted_move() {
      assert_eq!(run(&[Key::J]), Step::moving(Move::Down));
      assert_eq!(run(&[Key::K]), Step::moving(Move::Up));
      assert_eq!(run(&[Key::ShiftJ]).sends, vec![alt("Down")]);
      assert_eq!(run(&[Key::ShiftK]).sends, vec![alt("Up")]);
   }

   #[test]
   fn u_and_d_page_the_messages() {
      // A scroll, not a Page Up sent on: so the message cursor stays on
      // screen (task B196).
      assert_eq!(run(&[Key::U]), Step::scroll(Amount::Page, false));
      assert_eq!(run(&[Key::D]), Step::scroll(Amount::Page, true));
      assert_eq!(Key::U.shortcut(), ("U", false));
      assert_eq!(Key::D.shortcut(), ("D", false));
      assert!(Key::held(Mode::Normal).contains(&Key::U));
      assert!(Key::held(Mode::Normal).contains(&Key::D));
      assert!(!unbound(Mode::Normal).contains(&("U", false)));
      assert!(!unbound(Mode::Normal).contains(&("D", false)));
      // Shifted, they are still held and do nothing.
      assert!(unbound(Mode::Normal).contains(&("D", true)));
      // A pending prefix eats them, as any other key (g d is a message key).
      assert_eq!(run(&[Key::Space, Key::D]), Step::normal(Vec::new()));
      assert_eq!(run(&[Key::BracketRight, Key::D]), Step::normal(Vec::new()));
      // INSERT types them.
      assert!(!Key::held(Mode::Insert).contains(&Key::D));
      assert_eq!(run(&[Key::I, Key::D]).sends, Vec::new());
   }

   #[test]
   fn space_space_opens_the_quick_switcher_in_insert() {
      assert_eq!(run(&[Key::Space]), Step::wait(Prefix::Space));
      let step = run(&[Key::Space, Key::Space]);
      assert_eq!(step.mode, Mode::Insert);
      assert_eq!(step.pending, None);
      assert_eq!(step.sends, vec![Press {
         key:   "K",
         ctrl:  true,
         shift: false,
         alt:   false,
      }]);
   }

   #[test]
   fn brackets_go_to_unread_and_mentioned_channels() {
      assert_eq!(run(&[Key::BracketRight]), Step::wait(Prefix::Next));
      assert_eq!(run(&[Key::BracketLeft]), Step::wait(Prefix::Prev));
      assert_eq!(
         run(&[Key::BracketRight, Key::U]),
         Step::normal(vec![press("Down", false, true, true)])
      );
      assert_eq!(
         run(&[Key::BracketLeft, Key::U]),
         Step::normal(vec![press("Up", false, true, true)])
      );
      assert_eq!(
         run(&[Key::BracketRight, Key::M]),
         Step::normal(vec![press("Down", true, true, true)])
      );
      assert_eq!(
         run(&[Key::BracketLeft, Key::M]),
         Step::normal(vec![press("Up", true, true, true)])
      );
      // Any other key clears the bracket.
      assert_eq!(run(&[Key::BracketRight, Key::J]), Step::normal(Vec::new()));
      assert_eq!(pending_label(Some(Prefix::Next)), Some("]"));
      assert_eq!(pending_label(Some(Prefix::Prev)), Some("["));
      assert_eq!(Key::BracketRight.shortcut(), ("]", false));
      assert_eq!(Key::BracketLeft.shortcut(), ("[", false));
   }

   #[test]
   fn ctrl_o_and_ctrl_i_go_back_and_forward() {
      assert_eq!(run(&[Key::CtrlO]), Step::normal(vec![alt("Left")]));
      assert_eq!(run(&[Key::CtrlI]), Step::normal(vec![alt("Right")]));
      assert!(Key::CtrlO.ctrl() && Key::CtrlI.ctrl());
      assert!(!Key::I.ctrl());
      assert_eq!(Key::CtrlO.shortcut(), ("O", false));
      assert_eq!(Key::CtrlI.shortcut(), ("I", false));
      // Held with Ctrl, so plain o and i are keys of their own.
      assert!(!unbound(Mode::Normal).contains(&("O", false)));
      assert!(!unbound(Mode::Normal).contains(&("I", false)));
      // INSERT holds neither.
      assert!(!Key::held(Mode::Insert).contains(&Key::CtrlO));
   }

   #[test]
   fn space_keys_open_discord_panels() {
      assert_eq!(
         run(&[Key::Space, Key::R]),
         Step::normal(vec![press("Escape", false, true, false)])
      );
      assert_eq!(run(&[Key::Space, Key::I]), Step::normal(vec![ctrl("I")]));
      assert_eq!(run(&[Key::Space, Key::P]), Step::normal(vec![ctrl("P")]));
      assert_eq!(
         run(&[Key::Space, Key::A]),
         Step::normal(vec![press("U", true, true, false)])
      );
      assert_eq!(run(&[Key::Space, Key::Comma]), Step::normal(vec![ctrl(",")]));
      assert_eq!(run(&[Key::Space, Key::Backtick]), Step::normal(vec![ctrl_alt("Right")]));
      // Space i is the inbox, not INSERT.
      assert_eq!(run(&[Key::Space, Key::I]).mode, Mode::Normal);
   }

   #[test]
   fn slash_and_space_s_s_search_in_insert() {
      assert_eq!(run(&[Key::Slash]), Step::search(vec![ctrl("F")]));
      assert_eq!(run(&[Key::Space, Key::S]), Step::wait(Prefix::SpaceS));
      assert_eq!(run(&[Key::Space, Key::S, Key::S]), Step::search(vec![ctrl("F")]));
      assert_eq!(run(&[Key::Space, Key::S, Key::J]), Step::normal(Vec::new()));
      assert_eq!(pending_label(Some(Prefix::SpaceS)), Some("Space s"));
      assert_eq!(Key::Slash.shortcut(), ("/", false));
   }

   #[test]
   fn space_v_mutes_and_deafens_and_x_waits() {
      assert_eq!(run(&[Key::Space, Key::V]), Step::wait(Prefix::SpaceV));
      assert_eq!(
         run(&[Key::Space, Key::V, Key::M]),
         Step::normal(vec![press("M", true, true, false)])
      );
      assert_eq!(
         run(&[Key::Space, Key::V, Key::D]),
         Step::normal(vec![press("D", true, true, false)])
      );
      // Phoenix has no default key to disconnect.
      assert_eq!(run(&[Key::Space, Key::V, Key::X]), Step::normal(Vec::new()));
      assert_eq!(pending_label(Some(Prefix::SpaceV)), Some("Space v"));
   }

   #[test]
   fn question_mark_opens_the_bindings_page() {
      let step = run(&[Key::Question]);
      assert!(step.help);
      assert!(step.sends.is_empty());
      assert_eq!(step.mode, Mode::Normal);
      assert_eq!(Key::Question.shortcut(), ("/", true));
      assert!(!unbound(Mode::Normal).contains(&("/", true)));
      assert!(!run(&[Key::G, Key::Question]).help);
      assert!(!run(&[Key::Slash]).help);
      for keys in ["] u / [ u", "] m / [ m", "Space i", "Space p", "?"] {
         assert!(has_binding(keys), "{keys:?}");
      }
   }

   #[test]
   fn bindings_text_lines_up_every_binding_and_ends_with_question_mark() {
      let text = bindings_text();
      let lines = text.lines().collect::<Vec<_>>();
      assert_eq!(lines.len(), BINDINGS.len());
      let column = lines[0].find(BINDINGS[0].1).expect("first line's text");
      for (line, (keys, does)) in lines.iter().zip(BINDINGS) {
         assert!(line.starts_with(keys), "{line:?}");
         assert_eq!(line.find(does), Some(column), "{line:?} not aligned");
         assert!(line.ends_with(does), "{line:?}");
      }
      assert_eq!(lines.last().map(|line| line.split_whitespace().collect::<Vec<_>>()), Some(vec![
         "?", "this", "page"
      ]));
   }

   #[test]
   fn new_keys_alone_do_nothing() {
      for key in [
         Key::M,
         Key::S,
         Key::V,
         Key::L,
         Key::N,
         Key::B,
         Key::Comma,
         Key::Backtick,
      ] {
         assert_eq!(run(&[key]), Step::normal(Vec::new()), "{key:?}");
      }
   }

   #[test]
   fn message_keys_act_on_the_message_under_the_cursor() {
      for (keys, act) in [
         (&[Key::X][..], Act::Delete),
         (&[Key::Y, Key::Y], Act::CopyText),
         (&[Key::Y, Key::L], Act::CopyLink),
         (&[Key::Y, Key::I], Act::CopyId),
         (&[Key::P], Act::Pin),
         (&[Key::F], Act::Forward),
         (&[Key::ShiftU], Act::MarkUnread),
         (&[Key::G, Key::D], Act::GoToReplied),
      ] {
         let step = run(keys);
         assert_eq!(step, Step::acting(act), "{keys:?}");
         // The keymap sends no key and moves no cursor. The acts that end in
         // INSERT are in act_typing_tests.rs.
         assert_eq!(step.mode, Mode::Normal, "{keys:?}");
         assert!(step.sends.is_empty(), "{keys:?}");
         assert_eq!(step.cursor, None, "{keys:?}");
      }
   }

   #[test]
   fn message_keys_are_held_with_their_shift() {
      for (key, shortcut) in [
         (Key::E, ("E", false)),
         (Key::F, ("F", false)),
         (Key::Y, ("Y", false)),
         (Key::L, ("L", false)),
         (Key::ShiftR, ("R", true)),
         (Key::ShiftU, ("U", true)),
         (Key::Plus, ("=", true)),
      ] {
         assert_eq!(key.shortcut(), shortcut, "{key:?}");
         assert!(Key::held(Mode::Normal).contains(&key), "{key:?}");
         assert!(!unbound(Mode::Normal).contains(&shortcut), "{key:?}");
         assert!(!Key::held(Mode::Insert).contains(&key), "{key:?}");
      }
      // Plain = still does nothing.
      assert!(unbound(Mode::Normal).contains(&("=", false)));
   }

   #[test]
   fn y_waits_and_anything_else_clears_it() {
      assert_eq!(run(&[Key::Y]), Step::wait(Prefix::Y));
      assert_eq!(pending_label(Some(Prefix::Y)), Some("y"));
      assert_eq!(run(&[Key::Y, Key::J]), Step::normal(Vec::new()));
      assert_eq!(run(&[Key::Y, Key::D]), Step::normal(Vec::new()));
      // A prefix eats the message keys too.
      assert_eq!(run(&[Key::Y, Key::X]), Step::normal(Vec::new()));
      assert_eq!(run(&[Key::Space, Key::E]), Step::normal(Vec::new()));
   }

   #[test]
   fn message_keys_leave_u_d_and_the_space_keys_as_they_were() {
      // u and d still page (task F11), so delete is x and mark unread U.
      assert_eq!(run(&[Key::U]), Step::scroll(Amount::Page, false));
      assert_eq!(run(&[Key::D]), Step::scroll(Amount::Page, true));
      assert_eq!(run(&[Key::D, Key::D]), Step::scroll(Amount::Page, true));
      assert_eq!(run(&[Key::Space, Key::P]), Step::normal(vec![ctrl("P")]));
      assert_eq!(run(&[Key::Space, Key::V, Key::X]), Step::normal(Vec::new()));
      assert_eq!(run(&[Key::Space, Key::R]).act, None);
      // INSERT types them.
      for key in [Key::R, Key::X, Key::E, Key::P, Key::F, Key::Plus] {
         assert_eq!(run(&[Key::I, key]).act, None, "{key:?}");
      }
   }

   #[test]
   fn every_message_key_is_on_the_keys_page() {
      for keys in [
         "r / R", "e", "x", "y y", "y l", "y i", "+", "p", "f", "U", "g d",
      ] {
         assert!(BINDINGS.iter().any(|(bound, _)| *bound == keys), "{keys:?}");
      }
   }

   #[test]
   fn i_enters_insert_with_nothing_opened() {
      let insert = run(&[Key::I]);
      assert_eq!(insert.mode, Mode::Insert);
      assert!(insert.sends.is_empty());
      assert!(!insert.opened);
      assert!(run(&[Key::Slash]).opened);
   }

   #[test]
   fn escape_after_i_only_comes_back_and_sends_nothing() {
      assert_eq!(run(&[Key::I, Key::Escape]), Step::normal(Vec::new()));
      // After a pending prefix too, and with keys typed in between.
      assert_eq!(run(&[Key::G, Key::J, Key::I, Key::Escape]), Step::normal(Vec::new()));
      // The next Escape, in NORMAL, is not held, so it still reaches Discord.
      assert!(!Key::held(Mode::Normal).contains(&Key::Escape));
   }

   #[test]
   fn escape_is_held_in_normal_only_while_the_keys_page_is_open() {
      assert!(Key::held_with_keys_page(Mode::Normal, true).contains(&Key::Escape));
      assert!(!Key::held_with_keys_page(Mode::Normal, false).contains(&Key::Escape));
      // The page adds Escape and nothing else.
      let with_page = Key::held_with_keys_page(Mode::Normal, true);
      assert_eq!(&with_page[..with_page.len() - 1], Key::held(Mode::Normal));
      assert_eq!(Key::held_with_keys_page(Mode::Insert, true), Key::held(Mode::Insert));
   }

   #[test]
   fn escape_after_what_vimcord_opened_still_closes_it() {
      for keys in [&[Key::Space, Key::Space][..], &[Key::Space, Key::F], &[Key::CtrlK]] {
         let mut sequence = keys.to_vec();
         sequence.push(Key::Escape);
         assert_eq!(run(&sequence), close_search(), "{keys:?}");
         // Live in Discord 2.0.100825 (task B130): with text typed, one
         // Escape only emptied it.
         sequence.pop();
         sequence.extend([Key::J, Key::Unbound, Key::Escape]);
         assert_eq!(run(&sequence), close_search(), "{keys:?}");
      }
      // A reply or an edit has no search box to empty: one Escape drops it.
      for key in [Key::R, Key::E] {
         assert_eq!(run(&[key, Key::Escape]), Step::normal(vec![plain("Escape")]), "{key:?}");
      }
      // What was opened is forgotten once back in NORMAL.
      assert_eq!(
         run(&[Key::Slash, Key::Escape, Key::I, Key::Escape]),
         Step::normal(Vec::new())
      );
   }

   #[test]
   fn escape_in_search_empties_its_box_and_closes_it() {
      // Live in Discord 2.0.100825 (task B129): Escape empties a box holding
      // the 'in:' chip or text and closes an empty one. With a period put in
      // first, the second of two always closes it and none reaches the chat.
      let closes = vec![ctrl("F"), plain("."), plain("Escape"), plain("Escape")];
      for keys in [
         &[Key::Slash][..],
         &[Key::Space, Key::S, Key::S],
         &[Key::Space, Key::S, Key::G],
      ] {
         for typed in [&[][..], &[Key::J, Key::Unbound]] {
            let mut sequence = [keys, typed].concat();
            assert!(run(&sequence).search, "{sequence:?}");
            sequence.push(Key::Escape);
            assert_eq!(run(&sequence), Step::normal(closes.clone()), "{sequence:?}");
            // The next Escape is not held: it is the person's own.
            assert!(!Key::held_in(Mode::Normal, Pane::Messages, false, false).contains(&Key::Escape));
         }
      }
      // With no channel open there is no search: one Escape, no letter.
      assert_eq!(step_search(Key::Escape, false), Some(Step::normal(vec![plain("Escape")])));
      // The quick switcher is no search: it opens with no channel open too.
      assert!(!run(&[Key::CtrlK]).search);
   }

   #[test]
   fn return_in_the_quick_switcher_or_search_comes_back_to_normal() {
      for keys in [
         &[Key::Space, Key::Space][..],
         &[Key::CtrlK],
         &[Key::Slash],
         &[Key::Space, Key::S, Key::S],
      ] {
         let opened = run(keys);
         assert_eq!(opened.mode, Mode::Insert, "{keys:?}");
         assert!(opened.finder, "{keys:?}");
         assert!(
            Key::held_for(Mode::Insert, false, opened.finder).contains(&Key::Enter),
            "{keys:?}"
         );
         // Typed letters keep it, then Return goes on to Discord.
         let mut sequence = keys.to_vec();
         sequence.extend([Key::J, Key::Unbound, Key::Enter]);
         assert_eq!(run(&sequence), Step::picked(), "{keys:?}");
         // Back in NORMAL, j moves the cursor again.
         sequence.push(Key::J);
         assert_eq!(run(&sequence), Step::moving(Move::Down), "{keys:?}");
      }
      // Return after i is not held: it types or sends as usual.
      let insert = run(&[Key::I]);
      assert!(!insert.finder);
      assert!(!Key::held_for(Mode::Insert, false, insert.finder).contains(&Key::Enter));
      assert_eq!(run(&[Key::I, Key::Enter]).mode, Mode::Insert);
      assert!(run(&[Key::I, Key::Enter]).sends.is_empty());
      // NORMAL holds it, keys page or not, to open the message (F39).
      assert!(Key::held_for(Mode::Normal, true, true).contains(&Key::Enter));
      assert!(Key::held_for(Mode::Normal, false, false).contains(&Key::Enter));
      // What was opened is forgotten once back in NORMAL.
      assert!(!run(&[Key::Slash, Key::Escape, Key::I]).finder);
   }

   #[test]
   fn escape_after_a_finders_return_closes_what_it_left_open() {
      // A Return on a search with no hits leaves the quick switcher open
      // while vimcord comes back to NORMAL (task B123): NORMAL then holds
      // Escape, which goes on to Discord twice: the first only empties the
      // search still typed there, the second closes it.
      for keys in [&[Key::CtrlK][..], &[Key::Space, Key::Space], &[Key::Slash]] {
         let mut sequence = keys.to_vec();
         sequence.extend([Key::J, Key::Enter]);
         let picked = run(&sequence);
         assert_eq!(picked.mode, Mode::Normal, "{keys:?}");
         assert!(
            Key::held_in(Mode::Normal, picked.pane, false, picked.finder).contains(&Key::Escape),
            "{keys:?}"
         );
         sequence.push(Key::Escape);
         assert_eq!(
            run(&sequence),
            Step::normal(vec![plain("Escape"), plain("Escape")]),
            "{keys:?}"
         );
         // That Escape lets go of it again: a next Escape is not held.
         let closed = run(&sequence);
         assert!(!Key::held_in(Mode::Normal, closed.pane, false, closed.finder).contains(&Key::Escape));
         // Any other key lets go of it too, as the finder closed after all.
         sequence.pop();
         sequence.push(Key::J);
         let moved = run(&sequence);
         assert_eq!(moved, Step::moving(Move::Down), "{keys:?}");
         assert!(!Key::held_in(Mode::Normal, moved.pane, false, moved.finder).contains(&Key::Escape));
      }
      // Ctrl+K right after it closes what the Return left open, then opens
      // the quick switcher again; later it only opens it.
      let again = run(&[Key::CtrlK, Key::J, Key::Enter, Key::CtrlK]);
      assert_eq!(again.sends, vec![plain("Escape"), plain("Escape"), ctrl("K")]);
      assert!(again.mode == Mode::Insert && again.finder);
      assert_eq!(run(&[Key::CtrlK, Key::J, Key::Enter, Key::J, Key::CtrlK]), run(&[Key::CtrlK]));
      // NORMAL with nothing picked still lets Escape through.
      assert!(!Key::held_in(Mode::Normal, Pane::Messages, false, false).contains(&Key::Escape));
      assert_eq!(run(&[Key::Escape]), Step::normal(Vec::new()));
   }

   #[test]
   fn ctrl_k_opens_the_quick_switcher_in_insert() {
      assert_eq!(run(&[Key::CtrlK]), run(&[Key::Space, Key::Space]));
      assert!(Key::CtrlK.ctrl());
      assert_eq!(Key::CtrlK.shortcut(), ("K", false));
      assert!(Key::held(Mode::Normal).contains(&Key::CtrlK));
      // Plain k still moves the cursor.
      assert_eq!(run(&[Key::K]), Step::moving(Move::Up));
      // Letters then go to the quick switcher, not to vimcord.
      assert!(!Key::held(Mode::Insert).contains(&Key::CtrlK));
      assert_eq!(run(&[Key::CtrlK, Key::J]).mode, Mode::Insert);
      assert_eq!(run(&[Key::CtrlK, Key::E]).act, None);
      // Escape closes it, as after Space Space.
      assert_eq!(run(&[Key::CtrlK, Key::Escape]), close_search());
      // A waiting prefix takes it as any other key: the prefix is dropped
      // and the which-key box hides, with no hint for it under each prefix.
      // The next Ctrl+K opens the quick switcher.
      assert_eq!(run(&[Key::G, Key::CtrlK]), Step::normal(Vec::new()));
      assert_eq!(run(&[Key::G, Key::CtrlK, Key::CtrlK]), run(&[Key::CtrlK]));
   }

   #[test]
   fn space_f_opens_the_quick_switcher_as_space_space_does() {
      assert_eq!(run(&[Key::Space, Key::F]), run(&[Key::Space, Key::Space]));
      let step = run(&[Key::Space, Key::F]);
      assert_eq!(step.mode, Mode::Insert);
      assert!(step.opened && step.finder);
      assert_eq!(step.act, None, "Space f must not forward the message");
      // Letters then type into it; Escape closes it, Return picks a result.
      assert_eq!(run(&[Key::Space, Key::F, Key::J]).mode, Mode::Insert);
      assert_eq!(run(&[Key::Space, Key::F, Key::Escape]), close_search());
      assert_eq!(run(&[Key::Space, Key::F, Key::Enter]), Step::picked());
      // Plain f still forwards.
      assert_eq!(run(&[Key::F]), Step::acting(Act::Forward));
      assert!(has_binding("Space f"));
   }

   #[test]
   fn space_m_shows_or_hides_the_member_list() {
      // Phoenix's TOGGLE_USERS, Ctrl+U, which NORMAL holds for half a page up.
      assert_eq!(run(&[Key::Space, Key::M]), Step::normal(vec![ctrl("U")]));
      assert_eq!(run(&[Key::CtrlU]).sends, Vec::new());
      // m alone still does nothing.
      assert_eq!(run(&[Key::M]), Step::normal(Vec::new()));
      assert!(BINDINGS.iter().any(|(bound, _)| *bound == "Space m"));
   }

   #[test]
   fn space_m_and_the_keys_page_name_the_member_list_and_a_dms_profile() {
      // TOGGLE_USERS shows or hides whichever panel is at the window's right:
      // the member list in a server channel, the profile panel in a DM
      // (measured on 2.0.100825 by toggling each with Ctrl+U; vimcord-check's
      // check_look_side walks both). One key does both, from any pane (F31).
      for pane_key in [Key::One, Key::Two, Key::Three, Key::Four] {
         assert_eq!(run(&[pane_key, Key::Space, Key::M]).sends, vec![ctrl("U")], "{pane_key:?}");
      }
      // In the members pane it stays there, so 4 then Space m shows the list
      // and j / k move the ring in it.
      assert_eq!(run(&[Key::Four, Key::Space, Key::M]).pane, Pane::Members);
      let does = |keys: &str| {
         BINDINGS
            .iter()
            .find(|(bound, _)| *bound == keys)
            .map(|(_, does)| *does)
            .expect(keys)
      };
      assert!(does("Space m").contains("members"), "{}", does("Space m"));
      assert!(does("Space m").contains("in a DM: the profile"), "{}", does("Space m"));
      // The members pane's j / k send Down and Up, as its row says.
      assert_eq!(run(&[Key::Four, Key::J]).sends, vec![plain("Down")]);
      assert_eq!(run(&[Key::Four, Key::K]).sends, vec![plain("Up")]);
      assert!(does("4").contains("j / k move"), "{}", does("4"));
      assert!(does("4").contains("Space m"), "{}", does("4"));
      assert!(!does("4").contains("nothing"), "{}", does("4"));
   }

   #[test]
   fn gi_goes_to_the_first_unread_message() {
      // Phoenix's JUMP_TO_FIRST_UNREAD, Shift+PageUp.
      assert_eq!(
         run(&[Key::G, Key::I]),
         Step::normal(vec![press("PageUp", false, true, false)])
      );
      // In NORMAL, so the next j moves the cursor; i alone still types.
      assert_eq!(run(&[Key::G, Key::I]).mode, Mode::Normal);
      assert_eq!(run(&[Key::G, Key::I, Key::J]).cursor, Some(Move::Down));
      assert_eq!(run(&[Key::I]).mode, Mode::Insert);
      assert!(BINDINGS.iter().any(|(bound, _)| *bound == "g i"));
   }

   #[test]
   fn ctrl_page_keys_are_held_in_normal_only() {
      for key in [Key::CtrlD, Key::CtrlU, Key::CtrlF, Key::CtrlB] {
         assert!(Key::held(Mode::Normal).contains(&key), "{key:?}");
         assert!(!Key::held(Mode::Insert).contains(&key), "{key:?}");
         assert!(key.ctrl(), "{key:?}");
      }
      // Ctrl-f pages, so Discord's search is reached through / instead.
      assert_eq!(run(&[Key::CtrlF]).cursor, Some(Move::Scroll {
         amount: Amount::Page,
         down:   true,
      }));
      assert_eq!(run(&[Key::Slash]).sends, vec![ctrl("F")]);
   }

   #[test]
   fn an_unknown_key_clears_the_prefix() {
      assert_eq!(run(&[Key::G, Key::J]), Step::normal(Vec::new()));
      assert_eq!(run(&[Key::Space, Key::G]), Step::normal(Vec::new()));
      assert_eq!(run(&[Key::G, Key::Space]), Step::normal(Vec::new()));
      // and the next key works as usual again
      assert_eq!(run(&[Key::G, Key::J, Key::J]).cursor, Some(Move::Down));
   }

   #[test]
   fn t_alone_does_nothing() {
      assert_eq!(run(&[Key::T]), Step::normal(Vec::new()));
   }

   #[test]
   fn status_bar_shows_the_mode_and_the_pending_keys() {
      assert_eq!(mode_label(Mode::Normal), "-- NORMAL --");
      assert_eq!(mode_label(Mode::Insert), "-- INSERT --");
      assert_ne!(mode_color(Mode::Normal), mode_color(Mode::Insert));
      assert_eq!(pending_label(None), None);
      assert_eq!(pending_label(Some(Prefix::Space)), Some("Space"));
      let after_g = run(&[Key::G]);
      assert_eq!(pending_label(after_g.pending), Some("g"));
      let after_gg = run(&[Key::G, Key::G]);
      assert_eq!(pending_label(after_gg.pending), None);
   }

   #[test]
   fn status_bar_tags_are_no_keys() {
      assert_eq!(Key::from_tag(STATUS_TAG), None);
      assert_eq!(Key::from_tag(STATUS_TAG + 2), None);
   }

   #[test]
   fn normal_holds_every_printable_key_and_unbound_ones_do_nothing() {
      let unbound = unbound(Mode::Normal);
      let held = Key::held(Mode::Normal)
         .iter()
         .map(|key| key.shortcut())
         .chain(unbound.iter().copied())
         .collect::<Vec<_>>();
      for at in 0..PRINTABLE.len() {
         let name = &PRINTABLE[at..=at];
         for shift in [false, true] {
            assert!(held.contains(&(name, shift)), "{name:?} shift {shift} not held");
         }
      }
      for key in ["Q", "5", "6", "0", ";", "W"] {
         assert!(unbound.contains(&(key, false)), "{key:?}");
      }
      assert!(!unbound.contains(&("X", false)));
      assert!(unbound.contains(&("X", true)));
      assert!(unbound.contains(&("1", true)));
      assert!(unbound.contains(&("Space", true)));
      // bound keys stay under their own tags, held once
      assert!(!unbound.contains(&("J", false)));
      assert!(!unbound.contains(&("G", true)));
      assert!(!unbound.contains(&("Space", false)));
      // Escape and arrows pass through; Tab picks the next pane, Enter opens
      // the message under the cursor, both as keys of their own
      for name in ["Escape", "Return", "Up", "Down", "Left", "Right"] {
         assert!(!held.iter().any(|(held, _)| *held == name), "{name:?}");
      }
      assert!(!unbound.iter().any(|(held, _)| *held == "Enter"));
      assert_eq!(Key::from_tag(UNBOUND_TAG), Some(Key::Unbound));
      assert_eq!(Key::Unbound.tag(), UNBOUND_TAG);
      assert_eq!(run(&[Key::Unbound]), Step::normal(Vec::new()));
      assert_eq!(run(&[Key::G, Key::Unbound]), Step::normal(Vec::new()));
      assert_eq!(run(&[Key::Unbound, Key::J]).cursor, Some(Move::Down));
   }

   #[test]
   fn backspace_takes_back_the_last_key_of_a_prefix() {
      assert_eq!(run(&[Key::Space, Key::V, Key::Backspace]), Step::wait(Prefix::Space));
      assert_eq!(run(&[Key::Space, Key::S, Key::Backspace]), Step::wait(Prefix::Space));
      // Back to Space, the next key goes on from there.
      assert_eq!(run(&[Key::Space, Key::V, Key::Backspace, Key::V]), Step::wait(Prefix::SpaceV));
      assert_eq!(run(&[Key::G, Key::Backspace]), Step::normal(Vec::new()));
      assert_eq!(run(&[Key::Space, Key::Backspace]), Step::normal(Vec::new()));
      assert_eq!(run(&[Key::G, Key::Backspace, Key::J]).cursor, Some(Move::Down));
      // With nothing waiting it does nothing (it is held only while a prefix waits).
      assert_eq!(run(&[Key::Backspace]), Step::normal(Vec::new()));
      assert_eq!(Key::from_tag(BACKSPACE_TAG), Some(Key::Backspace));
      assert_eq!(Key::Backspace.tag(), BACKSPACE_TAG);
      assert_eq!(Key::Backspace.shortcut(), ("Backspace", false));
      assert!(!Key::ALL.contains(&Key::Backspace));
   }

   #[test]
   fn insert_holds_no_unbound_key() {
      assert!(unbound(Mode::Insert).is_empty());
   }

   /// Asserts `key` is held in NORMAL as `shortcut`, not in INSERT, and not
   /// among the keys that do nothing.
   fn held_as(key: Key, shortcut: (&str, bool), ctrl: bool) {
      assert_eq!(key.shortcut(), shortcut, "{key:?}");
      assert_eq!(key.ctrl(), ctrl, "{key:?}");
      assert!(Key::held(Mode::Normal).contains(&key), "{key:?}");
      assert!(!Key::held(Mode::Insert).contains(&key), "{key:?}");
      if !ctrl {
         assert!(!unbound(Mode::Normal).contains(&shortcut), "{key:?}");
      }
   }

   #[test]
   fn big_h_m_l_put_the_cursor_on_the_top_middle_and_bottom_row() {
      for (key, spot, shortcut) in [
         (Key::ShiftH, Spot::Top, ("H", true)),
         (Key::ShiftM, Spot::Middle, ("M", true)),
         (Key::ShiftL, Spot::Bottom, ("L", true)),
      ] {
         assert_eq!(run(&[key]), Step::moving(Move::Screen(spot)), "{key:?}");
         held_as(key, shortcut, false);
         // A prefix eats them, and INSERT types them.
         assert_eq!(run(&[Key::G, key]), Step::normal(Vec::new()), "{key:?}");
         assert_eq!(run(&[Key::I, key]).cursor, None, "{key:?}");
      }
      // Plain m and l are still what they were.
      assert_eq!(run(&[Key::M]), Step::normal(Vec::new()));
      assert_eq!(run(&[Key::Y, Key::L]).act, Some(Act::CopyLink));
      assert_eq!(screen_row(7, Spot::Top), 0);
      assert_eq!(screen_row(7, Spot::Middle), 3);
      assert_eq!(screen_row(6, Spot::Middle), 2);
      assert_eq!(screen_row(7, Spot::Bottom), 6);
      assert_eq!(screen_row(1, Spot::Middle), 0);
      assert_eq!(screen_row(0, Spot::Bottom), 0);
   }

   #[test]
   fn z_waits_and_zz_zt_zb_align_the_cursors_message() {
      assert_eq!(run(&[Key::Z]), Step::wait(Prefix::Z));
      assert_eq!(pending_label(Some(Prefix::Z)), Some("z"));
      assert_eq!(run(&[Key::Z, Key::Z]), Step::moving(Move::Align(Spot::Middle)));
      assert_eq!(run(&[Key::Z, Key::T]), Step::moving(Move::Align(Spot::Top)));
      assert_eq!(run(&[Key::Z, Key::B]), Step::moving(Move::Align(Spot::Bottom)));
      assert_eq!(run(&[Key::Z, Key::J]), Step::normal(Vec::new()));
      held_as(Key::Z, ("Z", false), false);
      held_as(Key::B, ("B", false), false);
      // t and b alone still do nothing.
      assert_eq!(run(&[Key::T]), Step::normal(Vec::new()));
      assert_eq!(run(&[Key::B]), Step::normal(Vec::new()));
      // With 10 rows on screen, the list is 1/0.9 pages tall, a row 1/9 of
      // a page: row 0 is at the top already, row 9 at the bottom.
      let close = |a: f64, b: f64| (a - b).abs() < 1e-9;
      assert!(close(align_pages(0, 10, Spot::Top), 0.0));
      assert!(close(align_pages(9, 10, Spot::Bottom), 0.0));
      assert!(close(align_pages(5, 10, Spot::Top), 0.5 / 0.9));
      assert!(close(align_pages(2, 10, Spot::Middle), -0.25 / 0.9));
      assert!(close(align_pages(0, 10, Spot::Bottom), -0.9 / 0.9));
      assert!(align_pages(8, 10, Spot::Middle) > 0.0);
      assert!(close(align_pages(0, 0, Spot::Middle), 0.0));
   }

   #[test]
   fn a_enters_insert_as_i_does() {
      assert_eq!(run(&[Key::A]), run(&[Key::I]));
      assert_eq!(run(&[Key::A, Key::Escape]), Step::normal(Vec::new()));
      // From a list pane too, back in the messages pane.
      assert_eq!(run(&[Key::Two, Key::A]).mode, Mode::Insert);
      assert_eq!(run(&[Key::Two, Key::A]).pane, Pane::Messages);
      // Space a still attaches a file.
      assert_eq!(run(&[Key::Space, Key::A]), Step::normal(vec![press("U", true, true, false)]));
   }

   #[test]
   fn g_then_x_does_nothing_and_return_opens_the_link() {
      // g x is no key: the prefix eats x, nothing acts, back to NORMAL.
      assert_eq!(run(&[Key::G]), Step::wait(Prefix::G));
      assert_eq!(run(&[Key::G, Key::X]), Step::normal(Vec::new()));
      assert_eq!(run(&[Key::Two, Key::Three, Key::G, Key::X]), Step::normal(Vec::new()));
      // In a list pane too: Return or l opens the ringed row.
      for pane_key in [Key::One, Key::Two, Key::Four] {
         let step = run(&[pane_key, Key::G, Key::X]);
         assert_eq!(step.mode, Mode::Normal, "{pane_key:?}");
         assert_eq!(step.act, None, "{pane_key:?}");
         assert!(step.sends.is_empty(), "{pane_key:?}");
      }
      assert!(!has_binding("g x"));
      // Return opens the message's image, video or link.
      assert_eq!(run(&[Key::Enter]), Step::acting(Act::Open));
      // o opens no link, and x alone still deletes.
      assert_eq!(run(&[Key::O]).act, None);
      assert_eq!(run(&[Key::X]).act, Some(Act::Delete));
      assert_eq!(run(&[Key::I, Key::G, Key::X]).act, None);
      // Ctrl-o still goes back.
      assert_eq!(run(&[Key::CtrlO]), Step::normal(vec![alt("Left")]));
   }

   /// INSERT after sending `sends` to the message box, with Escape only
   /// coming back to NORMAL, as after `i`.
   fn caret(sends: Vec<Press>) -> Step {
      Step {
         mode: Mode::Insert,
         opened: false,
         ..Step::insert(sends)
      }
   }

   #[test]
   fn a_i_o_big_o_place_the_caret_and_enter_insert() {
      let shift_enter = press("Enter", false, true, false);
      assert_eq!(run(&[Key::ShiftA]), caret(vec![ctrl("End")]));
      assert_eq!(run(&[Key::ShiftI]), caret(vec![ctrl("Home")]));
      assert_eq!(run(&[Key::O]), caret(vec![plain("End"), shift_enter]));
      assert_eq!(run(&[Key::ShiftO]), caret(vec![plain("Home"), shift_enter, plain("Up")]));
      held_as(Key::ShiftA, ("A", true), false);
      held_as(Key::ShiftI, ("I", true), false);
      held_as(Key::O, ("O", false), false);
      held_as(Key::ShiftO, ("O", true), false);
      for key in [Key::ShiftA, Key::ShiftI, Key::O, Key::ShiftO] {
         // Escape only comes back to NORMAL: nothing was opened.
         assert_eq!(run(&[key, Key::Escape]), Step::normal(Vec::new()), "{key:?}");
         // In INSERT they type.
         assert_eq!(run(&[Key::I, key]), caret(Vec::new()), "{key:?}");
         // A prefix eats them.
         assert_eq!(run(&[Key::G, key]), Step::normal(Vec::new()), "{key:?}");
         // In a list pane, which holds Discord's focus, they type as i does
         // and send nothing there.
         for pane_key in [Key::One, Key::Two, Key::Four] {
            assert_eq!(run(&[pane_key, key]), run(&[pane_key, Key::I]), "{key:?}");
         }
      }
      // i and a stay as they are.
      assert_eq!(run(&[Key::I]), Step::insert(Vec::new()));
      assert_eq!(run(&[Key::A]), Step::insert(Vec::new()));
   }

   #[test]
   fn ctrl_h_and_ctrl_l_go_to_the_pane_left_or_right_and_stop_at_the_ends() {
      assert_eq!(run(&[Key::CtrlH]), Step {
         focus: true,
         ..Step::in_pane(Pane::Channels, Vec::new())
      });
      assert_eq!(run(&[Key::CtrlH, Key::CtrlH]).pane, Pane::Servers);
      assert_eq!(run(&[Key::CtrlH, Key::CtrlH, Key::CtrlH]).pane, Pane::Servers);
      assert_eq!(run(&[Key::CtrlL]).pane, Pane::Members);
      assert!(run(&[Key::CtrlL]).focus);
      assert_eq!(run(&[Key::CtrlL, Key::CtrlL]).pane, Pane::Members);
      assert_eq!(run(&[Key::One, Key::CtrlL]).pane, Pane::Channels);
      assert_eq!(run(&[Key::Two, Key::CtrlL]), Step::normal(Vec::new()));
      for pane in Pane::ALL {
         assert!(pane.left().at() <= pane.at() && pane.right().at() >= pane.at());
      }
      held_as(Key::CtrlH, ("H", false), true);
      held_as(Key::CtrlL, ("L", false), true);
      // A prefix eats them.
      assert_eq!(run(&[Key::G, Key::CtrlH]), Step::normal(Vec::new()));
   }

   #[test]
   fn l_in_a_list_pane_opens_the_ringed_row() {
      for pane_key in [Key::One, Key::Two, Key::Four] {
         for keys in [&[Key::L][..], &[Key::Enter]] {
            let mut typed = vec![pane_key];
            typed.extend_from_slice(keys);
            assert_eq!(run(&typed), Step::normal(vec![plain("Enter")]), "{keys:?}");
            assert!(run(&typed).sends.iter().all(list_key), "{keys:?}");
            assert_eq!(run(&typed).act, None, "{keys:?}");
         }
         // o no longer opens it.
         assert_ne!(run(&[pane_key, Key::O]).sends, vec![plain("Enter")]);
      }
      // In the messages pane l does nothing.
      assert_eq!(run(&[Key::L]), Step::normal(Vec::new()));
   }

   #[test]
   fn space_n_opens_the_inbox_as_space_i_does() {
      assert_eq!(run(&[Key::Space, Key::N]), Step::normal(vec![ctrl("I")]));
      assert_eq!(run(&[Key::Space, Key::N]), run(&[Key::Space, Key::I]));
      held_as(Key::N, ("N", false), false);
      assert_eq!(run(&[Key::N]), Step::normal(Vec::new()));
   }

   #[test]
   fn space_s_g_searches_everywhere_in_insert() {
      // FOCUS_SEARCH's second key in Phoenix's list, Ctrl+Shift+F.
      assert_eq!(
         run(&[Key::Space, Key::S, Key::G]),
         Step::search(vec![press("F", true, true, false)])
      );
      let step = run(&[Key::Space, Key::S, Key::G]);
      assert!(step.opened && step.finder);
      assert_eq!(
         run(&[Key::Space, Key::S, Key::G, Key::Escape]),
         close_search()
      );
      assert_eq!(
         run(&[Key::Space, Key::S, Key::G, Key::Enter]),
         Step::picked()
      );
      // g alone still waits for its own next key.
      assert_eq!(run(&[Key::G]), Step::wait(Prefix::G));
   }

   #[test]
   fn escape_in_normal_backs_out_one_thing_at_a_time() {
      // Keys typed so far: the prefix goes, nothing is sent (press.rs holds
      // Escape while one waits).
      for prefix in [&[Key::G][..], &[Key::Space], &[Key::Space, Key::S], &[Key::Z], &[Key::Y]] {
         let mut keys = prefix.to_vec();
         keys.push(Key::Escape);
         assert_eq!(run(&keys), Step::normal(Vec::new()), "{prefix:?}");
      }
      // In a list pane, waiting keys go first, then the pane.
      assert_eq!(run(&[Key::Two, Key::G, Key::Escape]).pane, Pane::Channels);
      assert_eq!(run(&[Key::Two, Key::G, Key::Escape, Key::Escape]), Step::normal(Vec::new()));
      // Then, in the messages pane, Escape is not held: it reaches Discord,
      // whose Escape drops a pending reply, else marks the channel read.
      assert!(!Key::held_in(Mode::Normal, Pane::Messages, false, false).contains(&Key::Escape));
      assert!(BINDINGS.iter().any(|(keys, _)| *keys == "Escape"));
   }

   #[test]
   fn every_new_key_is_on_the_keys_page() {
      for keys in [
         "a",
         "H",
         "M",
         "L",
         "z z",
         "z t / z b",
         "A / I",
         "o / O",
         "Ctrl-h / Ctrl-l",
         "l",
         "Space n",
         "Space s g",
         "Escape",
      ] {
         assert!(has_binding(keys), "{keys:?}");
      }
   }

   #[test]
   fn held_keys_match_the_mode() {
      assert!(!Key::held(Mode::Normal).contains(&Key::Escape));
      assert!(Key::held(Mode::Normal).contains(&Key::Enter));
      assert_eq!(Key::held(Mode::Normal).len(), Key::ALL.len() - 1);
      assert_eq!(Key::held(Mode::Insert), &[Key::Escape]);
      assert_eq!(Key::held_for(Mode::Insert, false, true), &[Key::Enter, Key::Escape]);
      for key in Key::ALL {
         assert_eq!(Key::from_tag(key.tag()), Some(key));
      }
   }

   #[test]
   fn return_opens_the_message_in_the_messages_pane_only() {
      // In the messages pane, Return opens the cursor's message's image,
      // video or link, and sends Discord nothing.
      assert_eq!(run(&[Key::Enter]), Step::acting(Act::Open));
      assert_eq!(run(&[Key::Two, Key::Three, Key::Enter]), Step::acting(Act::Open));
      assert!(run(&[Key::Enter]).sends.is_empty());
      // In a list pane it still opens the ringed row.
      for pane_key in [Key::One, Key::Two, Key::Four] {
         let step = run(&[pane_key, Key::Enter]);
         assert_eq!(step, Step::normal(vec![plain("Enter")]), "{pane_key:?}");
         assert_eq!(step.act, None, "{pane_key:?}");
      }
      // In a finder it still picks the result, and after i it types.
      for finder in [Key::Slash, Key::CtrlK] {
         let step = run(&[finder, Key::Enter]);
         assert_eq!(step, Step::picked(), "{finder:?}");
         assert_eq!(step.act, None, "{finder:?}");
      }
      assert_eq!(run(&[Key::I, Key::Enter]).act, None);
      assert_eq!(run(&[Key::I, Key::Enter]).mode, Mode::Insert);
      // After a prefix it cancels the prefix, as every other key does.
      assert_eq!(run(&[Key::G, Key::Enter]), Step::normal(Vec::new()));
      // It is on the keys page.
      assert!(BINDINGS.iter().any(|(keys, _)| *keys == "Return"));
   }

   #[test]
   fn return_with_no_message_cursor_goes_on_to_discord() {
      let act = run(&[Key::Enter]).act.expect("Return acts on the message");
      // With no cursor on screen Discord gets a plain Enter, which sends the
      // message in its box, and no toast shows.
      assert_eq!(target(act, None), Target::Discord(plain("Enter")));
      // With a cursor it still opens the message's image, video or link.
      assert_eq!(act, Act::Open);
      assert_eq!(target(act, Some(7)), Target::Message(7));
   }

   #[test]
   fn the_other_message_keys_still_ask_for_a_cursor() {
      for act in [
         Act::Reply { ping: true },
         Act::Reply { ping: false },
         Act::Edit,
         Act::Delete,
         Act::CopyText,
         Act::CopyLink,
         Act::CopyId,
         Act::React,
         Act::Pin,
         Act::Forward,
         Act::MarkUnread,
         Act::GoToReplied,
      ] {
         assert_eq!(target(act, None), Target::NoCursor, "{act:?}");
         assert_eq!(target(act, Some(7)), Target::Message(7), "{act:?}");
      }
   }

   /// Runs `keys` from `state`, with Discord's reaction picker open or not.
   fn run_from(mut state: Step, keys: &[Key]) -> Step {
      for key in keys {
         state = step_at(
            state.pane,
            state.mode,
            state.pending,
            state.opened,
            state.finder,
            state.picker,
            *key,
         );
      }
      state
   }

   #[test]
   fn the_reaction_picker_opens_typing() {
      // + asks to react, and the keys type into the picker from then on.
      let plus = run(&[Key::Plus]);
      assert_eq!(plus.act, Some(Act::React));
      let typing = picker_typing();
      assert_eq!(Step { act: None, ..plus }, typing);
      assert_eq!(typing.mode, Mode::Insert);
      assert_eq!(typing.picker, Some(Picker::Typing));
      // Letters type into its search box: only Return and Escape are held.
      assert_eq!(
         Key::held_at(Mode::Insert, Pane::Messages, false, true, Some(Picker::Typing)),
         &[Key::Enter, Key::Escape]
      );
      assert!(unbound(Mode::Insert).is_empty());
      // A key that reaches vimcord anyway keeps typing.
      assert_eq!(run_from(typing.clone(), &[Key::J]), typing);
   }

   #[test]
   fn escape_in_the_reaction_picker_switches_to_moving_then_closes() {
      let moving = run_from(picker_typing(), &[Key::Escape]);
      assert_eq!(moving.mode, Mode::Normal);
      assert_eq!(moving.picker, Some(Picker::Moving));
      // The search stays: nothing goes to Discord.
      assert!(moving.sends.is_empty());
      // Moving holds every key, Escape too, so letters never type into the
      // search box and Escape reaches vimcord.
      let held = Key::held_at(Mode::Normal, Pane::Messages, false, false, Some(Picker::Moving));
      assert_eq!(held, &Key::ALL);
      assert!(held.contains(&Key::H) && held.contains(&Key::Escape));
      assert!(!unbound(Mode::Normal).contains(&("H", false)));
      // A second Escape closes the picker in Discord, back to NORMAL.
      let closed = run_from(moving, &[Key::Escape]);
      assert_eq!(closed, Step::normal(vec![plain("Escape")]));
      assert_eq!(closed.picker, None);
      assert_eq!(
         Key::held_at(Mode::Normal, Pane::Messages, false, false, closed.picker),
         Key::held(Mode::Normal)
      );
   }

   #[test]
   fn hjkl_move_the_reaction_pickers_selection() {
      let moving = run_from(picker_typing(), &[Key::Escape]);
      for (key, arrow) in [(Key::H, "Left"), (Key::J, "Down"), (Key::K, "Up"), (Key::L, "Right")] {
         let step = run_from(moving.clone(), &[key]);
         assert_eq!(step.sends, vec![plain(arrow)], "{key:?}");
         assert_eq!(step.picker, Some(Picker::Moving), "{key:?}");
         assert_eq!(step.mode, Mode::Normal, "{key:?}");
         assert_eq!(step.cursor, None, "{key:?}");
      }
      // Other keys do nothing there: no message act, no pane, no prefix.
      for key in [Key::Plus, Key::X, Key::G, Key::Two, Key::Question, Key::Unbound] {
         assert_eq!(run_from(moving.clone(), &[key]), moving, "{key:?}");
      }
      // i goes back to typing in the search box.
      assert_eq!(run_from(moving, &[Key::I]), picker_typing());
      // Outside the picker h does nothing.
      assert_eq!(run(&[Key::H]), Step::normal(Vec::new()));
   }

   #[test]
   fn return_reacts_in_either_picker_mode() {
      let typing = picker_typing();
      let moving = run_from(typing.clone(), &[Key::Escape, Key::L]);
      for (state, mode) in [(typing, "typing"), (moving, "moving")] {
         let reacted = run_from(state, &[Key::Enter]);
         assert_eq!(reacted, Step::normal(vec![plain("Enter")]), "{mode}");
         assert_eq!(reacted.picker, None, "{mode}");
      }
      // The check's walk: + then t h u, Escape, l, Return.
      let walk = run_from(picker_typing(), &[
         Key::Unbound,
         Key::Unbound,
         Key::Unbound,
         Key::Escape,
         Key::L,
      ]);
      assert_eq!(walk.sends, vec![plain("Right")]);
      assert_eq!(run_from(walk, &[Key::Enter]).sends, vec![plain("Enter")]);
   }
}
