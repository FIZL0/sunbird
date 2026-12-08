//! The status bar along the window's bottom that wasm plugins fill through the
//! `status-bar` slot, pushed onto the overlays [`crate::modal`] hooks.
//!
//! It lies over the window's last pixels rather than pushing the workspace up,
//! since only the overlays are hooked. Linux only for now: it is the platform
//! vimcord is tried on.

use std::{
   collections::BTreeMap,
   sync::{
      Mutex,
      MutexGuard,
      PoisonError,
   },
};

use phoenix_runtime::{
   StatusBarSpec,
   StatusSegment,
};

use crate::{
   gpui::{
      self,
      RawDiv,
      argb_to_hsla,
      gpui_px,
   },
   mana_theme::{
      color_to_argb,
      color_to_hsla,
      sunbird_palette,
   },
};

const HEIGHT: f32 = 20.0;
const FONT_PX: f32 = 12.0;
const POSITION_ABSOLUTE: u8 = 1;
const SEMIBOLD: f32 = 600.0;
const OVERFLOW_HIDDEN: u8 = 2;
const FLEX_WRAP: u8 = 1;

/// Each plugin's part, by mount id, drawn in mount order.
static BARS: Mutex<BTreeMap<u64, StatusBarSpec>> = Mutex::new(BTreeMap::new());

fn bars() -> MutexGuard<'static, BTreeMap<u64, StatusBarSpec>> {
   BARS.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Shows or redraws part `id`, or returns `false` when the bar cannot be drawn
/// here.
pub fn show(id: u64, bar: &StatusBarSpec) -> bool {
   if !crate::modal::hooked() {
      return false;
   }
   let changed = bars().insert(id, bar.clone()).as_ref() != Some(bar);
   if changed {
      crate::modal::force_redraw();
   }
   true
}

pub fn remove(id: u64) {
   if bars().remove(&id).is_some() {
      crate::modal::force_redraw();
   }
}

/// How tall the bar is drawn: none while no plugin fills it.
pub(crate) fn height() -> f32 {
   let shown = bars().values().any(|bar| !bar.left.is_empty() || !bar.right.is_empty());
   if shown { HEIGHT } else { 0.0 }
}

/// Every part's left segments, then every part's right ones.
fn segments() -> (Vec<StatusSegment>, Vec<StatusSegment>) {
   let bars = bars();
   let left = bars.values().flat_map(|bar| bar.left.iter().cloned()).collect();
   let right = bars.values().flat_map(|bar| bar.right.iter().cloned()).collect();
   drop(bars);
   (left, right)
}

/// `0xRRGGBB` as opaque ARGB.
const fn opaque(rgb: u32) -> u32 {
   0xFF00_0000 | (rgb & 0x00FF_FFFF)
}

fn segment(segment: &StatusSegment) -> Option<RawDiv> {
   // The bar's top border takes a pixel.
   segment_in(segment, HEIGHT - 1.0, color_to_argb(sunbird_palette().text_muted))
}

/// Whether `text` is one of the powerline separators (U+E0B0 to U+E0B3) a
/// status bar draws between its sections, with a Nerd Font.
fn is_powerline(text: &str) -> bool {
   let mut chars = text.chars();
   matches!((chars.next(), chars.next()), (Some('\u{e0b0}'..='\u{e0b3}'), None))
}

/// One segment as a text `line_height` tall: a block filled with its color, or
/// its text in its color or `plain`. The which-key box draws its texts so too.
pub(crate) fn segment_in(segment: &StatusSegment, line_height: f32, plain: u32) -> Option<RawDiv> {
   let pal = sunbird_palette();
   let color = segment.color.map(opaque);
   let (text, fill) = if segment.block {
      (color_to_argb(pal.bg_code), Some(color.unwrap_or_else(|| color_to_argb(pal.accent))))
   } else {
      (color.unwrap_or(plain), None)
   };
   // A powerline arrow touches the block before it and fills the line.
   let arrow = is_powerline(&segment.text);
   let mut div = gpui::h_row(0.0, false)?;
   gpui::style_div(&mut div, |s| {
      s.pad_xy(if arrow { 0.0 } else { 8.0 }, 0.0);
      // Keeps its width, so a side that gives way clips it instead of
      // wrapping its text.
      s.float(s.at.flex_shrink, 0.0);
      s.length(s.at.font_size, gpui_px(if arrow { line_height } else { FONT_PX }));
      s.length(s.at.line_height, gpui_px(line_height));
      s.hsla(s.at.text_color, argb_to_hsla(text));
      if let Some(fill) = fill {
         s.solid_background(argb_to_hsla(fill));
         if let Some(field) = s.at.font_weight {
            // `Some(FontWeight(weight))`, laid out as `Some(f32)`.
            s.float(field, SEMIBOLD);
         }
      }
   });
   let mut any = gpui::str_to_any(&segment.text)?;
   gpui::push_any(&mut div, &mut any).then_some(div)
}

fn side(segments: &[StatusSegment]) -> Option<RawDiv> {
   let mut row = gpui::h_row(0.0, false)?;
   for one in segments {
      if let Some(div) = segment(one) {
         row = gpui::push_div(row, div);
      }
   }
   Some(row)
}

/// The bar across the window's bottom, or `None` while no plugin fills it.
pub fn build() -> Option<RawDiv> {
   let (left, right) = segments();
   if left.is_empty() && right.is_empty() {
      return None;
   }
   let pal = sunbird_palette();
   let mut bar = gpui::h_row(0.0, true)?;
   gpui::style_div(&mut bar, |s| {
      s.set(s.at.position, POSITION_ABSOLUTE);
      s.lengths(&[s.at.inset[1], s.at.inset[2], s.at.inset[3]], gpui_px(0.0));
      s.length(s.at.size[1], gpui_px(HEIGHT));
      s.length(s.at.border_widths[0], gpui_px(1.0));
      s.hsla(s.at.border_color, color_to_hsla(pal.border, None));
      s.solid_background(color_to_hsla(pal.bg_code, None));
   });
   // A press on the bar stays on it instead of reaching what lies under it.
   crate::modal::swallow_presses(&mut bar);
   // On a narrow window the left side gives way while the right side (the
   // open channel) keeps its width. Its segments that no longer fit wrap to a
   // second line, which is clipped, so they drop whole, last first (a
   // plugin's hints), instead of being cut mid-word.
   let mut left = side(&left)?;
   gpui::style_div(&mut left, |s| {
      s.length(s.at.min_size[0], gpui_px(0.0));
      s.length(s.at.size[1], gpui_px(HEIGHT - 1.0));
      s.float(s.at.flex_shrink, 1.0);
      s.set(s.at.flex_wrap, FLEX_WRAP);
      s.set(s.at.overflow_x, OVERFLOW_HIDDEN);
      s.set(s.at.overflow_y, OVERFLOW_HIDDEN);
   });
   let mut right = side(&right)?;
   gpui::style_div(&mut right, |s| s.float(s.at.flex_shrink, 0.0));
   bar = gpui::push_div(bar, left);
   Some(gpui::push_div(bar, right))
}

#[cfg(test)]
mod tests {
   use super::is_powerline;

   #[test]
   fn only_a_lone_powerline_glyph_is_an_arrow() {
      assert!(is_powerline("\u{e0b0}"));
      assert!(is_powerline("\u{e0b3}"));
      assert!(!is_powerline("\u{e0b4}"));
      assert!(!is_powerline("\u{e0b0} NORMAL"));
      assert!(!is_powerline("NORMAL"));
      assert!(!is_powerline(""));
   }
}
