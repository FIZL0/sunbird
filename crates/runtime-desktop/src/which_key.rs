//! The which-key box near the window's bottom right, above the status bar,
//! that wasm plugins fill through the `which-key` slot: columns of lines of
//! texts, like an editor's list of the keys that may come next. It is pushed
//! onto the overlays [`crate::modal`] hooks, and takes no clicks. Linux only
//! for now, like the status bar.

use std::{
   collections::BTreeMap,
   sync::{
      Mutex,
      MutexGuard,
      PoisonError,
   },
};

use phoenix_runtime::{
   StatusSegment,
   WhichKeySpec,
};

use crate::{
   gpui::{
      self,
      RawDiv,
      gpui_px,
   },
   mana_theme::{
      color_to_argb,
      color_to_hsla,
      sunbird_palette,
   },
};

/// Lines a column holds before the rest go on in a column beside it.
const MAX_ROWS: usize = 12;
const LINE_PX: f32 = 18.0;
/// Room between the box and the window's right edge or the status bar.
const MARGIN: f32 = 12.0;
const PAD: f32 = 8.0;
const COLUMN_GAP: f32 = 16.0;
const ROW_GAP: f32 = 2.0;
const RADIUS: f32 = 8.0;
const POSITION_ABSOLUTE: u8 = 1;

/// One line: its texts, left to right.
type Line = Vec<StatusSegment>;

/// Each plugin's part, by mount id, drawn in mount order.
static BOXES: Mutex<BTreeMap<u64, WhichKeySpec>> = Mutex::new(BTreeMap::new());

fn boxes() -> MutexGuard<'static, BTreeMap<u64, WhichKeySpec>> {
   BOXES.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Shows or redraws part `id`, hidden while it has no line, or returns
/// `false` when the box cannot be drawn here.
pub fn show(id: u64, keys: &WhichKeySpec) -> bool {
   if !crate::modal::hooked() {
      return false;
   }
   let changed = boxes().insert(id, keys.clone()).as_ref() != Some(keys);
   if changed {
      crate::modal::force_redraw();
   }
   true
}

pub fn remove(id: u64) {
   if boxes().remove(&id).is_some() {
      crate::modal::force_redraw();
   }
}

/// The columns drawn for every part's columns, in mount order: one that holds
/// more than `max_rows` lines goes on in columns beside it, as even in length
/// as they can be, so a long list reads top to bottom, then left to right.
fn layout(parts: &[WhichKeySpec], max_rows: usize) -> Vec<Vec<Line>> {
   let max_rows = max_rows.max(1);
   let mut out = Vec::new();
   for column in parts.iter().flat_map(|part| &part.columns) {
      if column.is_empty() {
         continue;
      }
      let count = column.len().div_ceil(max_rows);
      let rows = column.len().div_ceil(count);
      out.extend(column.chunks(rows).map(<[Line]>::to_vec));
   }
   out
}

fn line(texts: &[StatusSegment], plain: u32) -> Option<RawDiv> {
   let mut row = gpui::h_row(0.0, false)?;
   for text in texts {
      if let Some(div) = crate::status_bar::segment_in(text, LINE_PX, plain) {
         row = gpui::push_div(row, div);
      }
   }
   Some(row)
}

/// The box, or `None` while no plugin has a line in it.
pub fn build() -> Option<RawDiv> {
   let parts = boxes().values().cloned().collect::<Vec<_>>();
   let columns = layout(&parts, MAX_ROWS);
   if columns.is_empty() {
      return None;
   }
   let pal = sunbird_palette();
   let plain = color_to_argb(pal.text);
   let bottom = crate::status_bar::height() + MARGIN;
   let mut frame = gpui::h_row(COLUMN_GAP, false)?;
   gpui::style_div(&mut frame, |s| {
      s.set(s.at.position, POSITION_ABSOLUTE);
      s.length(s.at.inset[1], gpui_px(MARGIN));
      s.length(s.at.inset[2], gpui_px(bottom));
      s.pad_xy(PAD, PAD);
      s.lengths(&s.at.border_widths, gpui_px(1.0));
      s.lengths(&s.at.corner_radii, gpui_px(RADIUS));
      s.hsla(s.at.border_color, color_to_hsla(pal.border, None));
      s.solid_background(color_to_hsla(pal.bg_code, None));
   });
   // A press on the box stays on it instead of reaching what lies under it.
   crate::modal::swallow_presses(&mut frame);
   for column in &columns {
      let mut stack = gpui::v_stack(ROW_GAP)?;
      for texts in column {
         if let Some(row) = line(texts, plain) {
            stack = gpui::push_div(stack, row);
         }
      }
      frame = gpui::push_div(frame, stack);
   }
   Some(frame)
}

#[cfg(test)]
mod tests {
   use super::*;

   fn key(key: &str, what: &str) -> Line {
      vec![
         StatusSegment {
            text:  key.to_owned(),
            color: None,
            block: true,
         },
         StatusSegment {
            text:  what.to_owned(),
            color: None,
            block: false,
         },
      ]
   }

   fn keys(n: usize) -> Vec<Line> {
      (0..n).map(|i| key(&i.to_string(), "x")).collect()
   }

   #[test]
   fn a_short_root_is_one_column_per_divider() {
      let part = WhichKeySpec {
         columns: vec![vec![key("f", "find"), key("v", "+voice")], vec![key("g", "top")]],
      };
      let columns = layout(&[part], MAX_ROWS);
      assert_eq!(columns, vec![vec![key("f", "find"), key("v", "+voice")], vec![key(
         "g", "top"
      )]]);
   }

   #[test]
   fn a_long_column_goes_on_beside_itself_evenly() {
      let part = WhichKeySpec { columns: vec![keys(13)] };
      let lengths = layout(&[part], 12).iter().map(Vec::len).collect::<Vec<_>>();
      assert_eq!(lengths, vec![7, 6]);
      let part = WhichKeySpec { columns: vec![keys(25)] };
      let columns = layout(&[part], 12);
      assert_eq!(columns.iter().map(Vec::len).collect::<Vec<_>>(), vec![9, 9, 7]);
      // Top to bottom, then left to right.
      assert_eq!(columns[1][0], key("9", "x"));
   }

   #[test]
   fn parts_follow_in_mount_order_and_empty_ones_hide() {
      let empty = WhichKeySpec::default();
      assert!(layout(&[empty.clone()], MAX_ROWS).is_empty());
      let a = WhichKeySpec { columns: vec![vec![key("a", "one")], Vec::new()] };
      let b = WhichKeySpec { columns: vec![vec![key("b", "two")]] };
      assert_eq!(layout(&[a, empty, b], MAX_ROWS), vec![vec![key("a", "one")], vec![key(
         "b", "two"
      )]]);
   }
}
