//! The page scroll of `mana-gpui`'s virtual lists, for a switch that makes
//! Page Up and Page Down jump in place of a glide (not built yet).
//!
//! Page Up and Page Down in the message list (Phoenix's `SCROLL_UP` and
//! `SCROLL_DOWN`, the `nav::ScrollChatUp` and `nav::ScrollChatDown` actions)
//! and in the other virtual lists end in one function, `(&list, &handle,
//! animate: bool, &mut Window, &mut App, direction: f64) -> f64`. It moves the
//! target 0.9 viewports (an `f32` 0.9, widened) in `direction` and clamps it.
//! With `animate` it starts a glide of about 450 ms toward it, else it sets
//! the offset at once. Callers pass `!reduced_motion`, so the list glides
//! unless Discord's Reduced Motion is on.
//!
//! Clearing `animate` here alone is not enough: the chat pane's caller reads
//! Reduced Motion too, and when it is off it keeps pending scroll state that
//! only the glide clears, so the next Page Down after a jump did nothing.
//! A switch has to make that caller's own Reduced Motion read come out true.
//!
//! It is the one small function that loads that 0.9: the other two loaders
//! on the Linux build of 2026-11-23 run past 1000 bytes. Linux only: the
//! `f64` comes after five
//! integer arguments, which SysV and Win64 place differently, and only the
//! Linux build has been read.

use phoenix_hook::image::Format;

use crate::{
   Found,
   index::{
      Index,
      Op,
   },
};

/// Why a build other than Linux reports no page scroll.
pub const LINUX_ONLY: &str = "Linux only";

/// The share of the viewport a page scrolls, as the function loads it.
pub const PAGE: f64 = 0.9_f32 as f64;

/// The page scroll is a few hundred bytes (298 on the 2026-11-23 build).
const MOST_BYTES: usize = 0x200;

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct PageScroll {
   /// The page scroll function.
   pub func: usize,
}

pub fn page_scroll(ix: &Index<'_>) -> Found<PageScroll> {
   if ix.image.format != Format::Elf {
      return Err(LINUX_ONLY.to_owned());
   }
   let animate = ix.isa.arg(2).ok_or("no third argument register")?;
   let mut found = ix
      .text(&PAGE.to_le_bytes())
      .into_iter()
      .flat_map(|at| ix.loaders(at..at + 8).iter().copied().collect::<Vec<_>>())
      .filter(|func| func.size() < MOST_BYTES)
      // It keeps `animate` for after its calls.
      .filter(|func| {
         func
            .head(16)
            .iter()
            .any(|step| matches!(step.op, Op::Move { src, .. } if src == animate))
      })
      .map(|func| func.start)
      .collect::<Vec<_>>();
   found.sort_unstable();
   found.dedup();
   let func = crate::one("virtual list page scroll", &found)?;
   Ok(PageScroll { func })
}
