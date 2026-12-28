mod channel_open;
mod cursor;
mod cursor_steps;
mod dm_list_scroll;
mod dm_list_walk;
mod fresh_rows;
mod held_clock;
mod help;
mod hold_speed;
mod hints;
mod key_repeat;
mod keymap;
mod left_row;
mod look;
mod look_shown;
mod message;
mod message_keys;
mod open;
mod picker_watch;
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

/// vimcord's settings: the TUI look ([`look`]).
#[derive(sunbird_sdk::Settings)]
struct Options {
   #[setting(
      key = "tui",
      title = "TUI look",
      description = "Frames Discord's panes like a terminal app, numbered 1-4 with the picked one lit, in the terminal's font, with powerline arrows on the status bar when that font is a Nerd Font. Off: Discord's own layout, fonts and colors",
      default = true
   )]
   tui:    bool,
   #[setting(
      key = "colors",
      title = "Colors",
      description = "The palette the TUI look draws Discord in, each with one flat background and square corners: refact0r's system24, your current Omarchy theme's (system24's when there is none), Tokyo Night or Catppuccin. It takes the place of a theme you applied. Discord: Discord's colors, or your theme",
      default = look::Colors::System24
   )]
   colors: look::Colors,
   #[setting(
      key = "font",
      title = "Terminal font",
      description = "The font family the TUI look draws Discord in. Empty: an installed Nerd Font, JetBrainsMono Nerd Font first",
      default = ""
   )]
   font:   String,
}

impl look::Colors {
   /// The `colors` setting's pick list.
   fn choices() -> Vec<sunbird::plugin::settings::Choice> {
      Self::ALL
         .map(|colors| {
            sunbird::plugin::settings::Choice {
               value: colors.as_str().to_owned(),
               label: colors.label().to_owned(),
            }
         })
         .into()
   }
}

/// The palette picked, after moving an older vimcord's "system24 colors"
/// switch, saved under the same key, over: off is Discord's colors.
fn picked_colors(options: &Options) -> look::Colors {
   let old_switch = match sunbird::plugin::settings::get("colors") {
      sunbird::plugin::settings::Value::Switch(on) => Some(on),
      _ => None,
   };
   look::Colors::moved_over(old_switch, options.colors)
}

#[sunbird_sdk::plugin(
   settings: Options,
   // http: Return opens a message's link in the browser, and links
   // off Discord need it (Permissions::link).
   grants: [discord_write, http],
   description: "Vim keys for Discord: j/k move a message cursor, gg/G, Ctrl-e/y/d/u/f/b or u/d scroll, r/e/x/yy/p/+ on the message under the cursor, J/K for channels, gt/gT for servers, ]u/[u unread, Space Space for the quick switcher, ? for every key (Linux desktop)",
   version: "0.1.0",
   author: "RyanAHayden",
   enabled: false,
   unlisted: true,
)]
impl Plugin for Vimcord {
   async fn init() -> Result<(), String> {
      // With no keys there is no mode, cursor or status bar: only the look.
      if !press::host_has_keys() {
         let options = Options::load();
         look_shown::set(options.tui, picked_colors(&options), &options.font);
         return Ok(());
      }
      // Pages jump instead of gliding; where the host cannot, they glide and
      // the rest of vimcord still works.
      match take(Tweak::NoPageGlide.name()) {
         Ok(held) => PAGE_JUMP.set(Some(held)),
         Err(err) => write(Level::Info, &format!("pages glide on this build: {}", err.name())),
      }
      cursor::start();
      press::start();
      // The TUI look first, so the status bar knows whether to draw arrows.
      let options = Options::load();
      look_shown::set(options.tui, picked_colors(&options), &options.font);
      status::show_status(press::mode());
      Ok(())
   }

   async fn setting_changed(_key: OptionsKey, options: Options) {
      look_shown::set(options.tui, picked_colors(&options), &options.font);
      status::redraw_again();
   }

   async fn deferred(tag: u32, id: u64) {
      cursor::settled(tag, id).await;
      status::poll_place(tag).await;
      press::walked(tag, id).await;
      press::watch_picker(tag, id).await;
      message_keys::run_later(tag).await;
   }

   async fn ui_event(tag: u32, event: Event, _place: Place) {
      if matches!(event, Event::Dismissed) && tag == help::HELP_TAG {
         press::keys_page_closed();
         return;
      }
      if !matches!(event, Event::Press) {
         return;
      }
      let asked = match key_repeat::from_tag(tag) {
         Some(key) => press::repeat(key),
         None => Key::from_tag(tag).and_then(press::press),
      };
      if let Some(asked) = asked {
         message_keys::run(asked).await;
      }
   }
}
