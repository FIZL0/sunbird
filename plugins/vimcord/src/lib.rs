mod cursor;
mod help;
mod hints;
mod keymap;
mod message;
mod message_keys;
mod press;
mod status;
mod which_key;

use std::cell::{
   Cell,
   RefCell,
};

use exports::sunbird::plugin::ui_handler::Event;
use keymap::{
   Key,
   Mode,
};
use sunbird::plugin::{
   log::{
      Level,
      write,
   },
   tweaks::{
      Held,
      hide,
      take,
   },
   types::Place,
};
use sunbird_sdk::Tweak;

thread_local! {
   // The no-page-glide tweak, held while vimcord runs so pages jump.
   static PAGE_JUMP: RefCell<Option<Held>> = const { RefCell::new(None) };
   // The message box's caret, hidden in NORMAL so the box does not look
   // ready for typing.
   static CARET: RefCell<Option<Held>> = const { RefCell::new(None) };
   // Whether the host refused to hide the caret, said once in the log.
   static CARET_REFUSED: Cell<bool> = const { Cell::new(false) };
}

/// Hides the message box's caret in NORMAL and lets it blink in INSERT.
pub fn show_caret_for(mode: Mode) {
   if mode == Mode::Insert {
      CARET.set(None);
      return;
   }
   if CARET.with_borrow(Option::is_some) || CARET_REFUSED.get() {
      return;
   }
   match hide("composer.caret") {
      Ok(held) => CARET.set(Some(held)),
      Err(err) => {
         CARET_REFUSED.set(true);
         write(Level::Info, &format!("the caret blinks in NORMAL on this build: {}", err.name()));
      },
   }
}

// Vim keys for Discord, after ~/repos/vimcord's keymap and modes. The plugin
// keeps the mode itself: it does not yet see where focus is, so `i` is how the
// person says they are about to type.

struct Vimcord;

#[sunbird_sdk::plugin(
   grants: [discord_write],
   description: "Vim keys for Discord: j/k move a message cursor, gg/G, Ctrl-e/y/d/u/f/b or u/d scroll, r/e/x/yy/p/+ on the message under the cursor, J/K for channels, gt/gT for servers, ]u/[u unread, Space Space for the quick switcher, ? for every key (Linux desktop)",
   version: "0.1.0",
   author: "RyanAHayden",
   enabled: false,
   unlisted: true,
)]
impl Plugin for Vimcord {
   async fn init() -> Result<(), String> {
      // Pages jump instead of gliding; where the host cannot, they glide and
      // the rest of vimcord still works.
      match take(Tweak::NoPageGlide.name()) {
         Ok(held) => PAGE_JUMP.set(Some(held)),
         Err(err) => write(Level::Info, &format!("pages glide on this build: {}", err.name())),
      }
      cursor::start();
      press::start();
      status::show_status(press::mode());
      Ok(())
   }

   async fn deferred(tag: u32, id: u64) {
      cursor::settled(tag, id).await;
      status::poll_place(tag).await;
   }

   async fn ui_event(tag: u32, event: Event, _place: Place) {
      if matches!(event, Event::Dismissed) && tag == help::HELP_TAG {
         press::keys_page_closed();
         return;
      }
      if !matches!(event, Event::Press) {
         return;
      }
      if let Some(key) = Key::from_tag(tag) {
         if let Some(act) = press::press(key) {
            message_keys::run(act).await;
         }
      }
   }
}
