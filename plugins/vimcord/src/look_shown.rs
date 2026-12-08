//! The TUI look as shown: the pane frames tweak and the fonts vimcord holds
//! for [`crate::look::plan`], let go when the look goes off or vimcord stops.

use std::cell::RefCell;

use crate::{
   keymap::Pane,
   look::plan,
   sunbird::plugin::{
      appearance::{
         Look,
         fonts,
         set_fonts,
      },
      log::{
         Level,
         write,
      },
      tweaks::{
         Held,
         take,
      },
   },
};

/// What the look holds now.
#[derive(Default)]
struct Shown {
   tui:      bool,
   wanted:   String,
   /// The installed font families, read once.
   families: Option<Vec<String>>,
   pane:     Option<Pane>,
   frames:   Option<(u8, Held)>,
   font:     Option<(String, Look)>,
   arrows:   bool,
}

thread_local! {
   static SHOWN: RefCell<Shown> = RefCell::new(Shown::default());
}

/// Takes the frames with pane `lit` lit before letting the old ones go, so
/// they never blink.
fn hold_frames(shown: &mut Shown, lit: Option<u8>) {
   if shown.frames.as_ref().map(|(held, _)| *held) == lit {
      return;
   }
   let Some(lit) = lit else {
      shown.frames = None;
      return;
   };
   match take(&sunbird_sdk::pane_frames(lit)) {
      Ok(held) => shown.frames = Some((lit, held)),
      Err(err) => {
         shown.frames = None;
         write(Level::Info, &format!("no pane frames on this build: {}", err.name()));
      },
   }
}

fn hold_font(shown: &mut Shown, family: Option<String>) {
   if shown.font.as_ref().map(|(held, _)| held) == family.as_ref() {
      return;
   }
   shown.font = None;
   let Some(family) = family else {
      return;
   };
   match set_fonts(&family, &family) {
      Ok(look) => shown.font = Some((family, look)),
      Err(err) => write(Level::Info, &format!("the TUI look keeps Discord's fonts: {err:?}")),
   }
}

fn apply(shown: &mut Shown) {
   if shown.tui && shown.families.is_none() {
      shown.families = Some(fonts().unwrap_or_default());
   }
   let pane = shown.pane.unwrap_or(Pane::Messages);
   let families = shown.families.as_deref().unwrap_or_default();
   let planned = plan(shown.tui, &shown.wanted, families, pane);
   hold_frames(shown, planned.frames);
   hold_font(shown, planned.font);
   shown.arrows = planned.arrows;
}

/// Shows the look as the `tui` and `font` settings set it, at start and when
/// a setting changes.
pub fn set(tui: bool, font: &str) {
   SHOWN.with_borrow_mut(|shown| {
      shown.tui = tui;
      font.clone_into(&mut shown.wanted);
      apply(shown);
   });
}

/// Lights `pane`'s frame, after 1-4, Tab or Ctrl-h/l picked it.
pub fn pick(pane: Pane) {
   SHOWN.with_borrow_mut(|shown| {
      if shown.pane == Some(pane) {
         return;
      }
      shown.pane = Some(pane);
      if shown.tui {
         apply(shown);
      }
   });
}

/// Whether the status bar draws powerline arrows now.
pub fn arrows() -> bool {
   SHOWN.with_borrow(|shown| shown.arrows)
}
