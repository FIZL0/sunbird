mod help;
mod keymap;
mod press;
mod status;

use exports::sunbird::plugin::ui_handler::Event;
use keymap::Key;
use sunbird::plugin::types::Place;

// Vim keys for Discord, after ~/repos/vimcord's keymap and modes. The plugin
// keeps the mode itself: it does not yet see where focus is, so `i` is how the
// person says they are about to type.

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
      press::start();
      status::show_status(press::mode());
      Ok(())
   }

   async fn deferred(tag: u32, _id: u64) {
      status::poll_place(tag).await;
   }

   async fn ui_event(tag: u32, event: Event, _place: Place) {
      if matches!(event, Event::Dismissed) && tag == help::HELP_TAG {
         help::closed();
         return;
      }
      if !matches!(event, Event::Press) {
         return;
      }
      if let Some(key) = Key::from_tag(tag) {
         press::press(key);
      }
   }
}
