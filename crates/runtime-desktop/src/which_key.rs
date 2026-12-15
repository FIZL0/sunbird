//! The which-key box in the window's bottom right corner, above the status
//! bar, that wasm plugins fill through the `which-key` slot. It is drawn like
//! the helix preset of `LazyVim`'s which-key (folke/which-key.nvim,
//! Apache-2.0): a narrow rounded frame with its title set into the top
//! border, the keys in one column, each `key → what it does`, and hints set
//! into the bottom border. It is pushed onto the overlays [`crate::modal`]
//! hooks, and takes no clicks: they reach what lies under it. Linux only for
//! now, like the status bar.
//!
//! Every line takes the widest entry's width (at least [`MIN_CHARS`]), so the
//! column is as narrow as its entries allow. It shows as many lines at once
//! as fit under its height cap ([`fit_lines`]), the window's height read off
//! an invisible div that fills the overlay area and tracks a GPUI scroll
//! handle of ours, which GPUI writes the div's laid-out bounds into:
//! [`scroll`] (Ctrl-d and Ctrl-u in vimcord) moves the view, and the bottom
//! border says how many lines lie above and below it.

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
      argb_to_hsla,
      gpui_px,
      gpui_rems,
   },
   mana_theme::{
      color_to_argb,
      color_to_hsla,
      sunbird_palette,
   },
};

const FONT_PX: f32 = 13.0;
const LINE_PX: f32 = 20.0;
/// About how wide one character is drawn in a terminal's font (0.6 em), which
/// sizes the cells.
const CHAR_PX: f32 = FONT_PX * 0.6;
/// Room between the box and the window's sides or the status bar.
const MARGIN: f32 = 8.0;
const PAD_X: f32 = 12.0;
/// Room above and below the column, past the title and hints in the borders.
const PAD_Y: f32 = 12.0;
/// The fewest characters a line keeps room for, so a panel of short entries
/// is not a sliver: the helix preset's 30-column minimum.
const MIN_CHARS: usize = 30;
/// The share of the window's height the box may take at most.
const MAX_HEIGHT: f32 = 0.8;
/// Room the box leaves at the window's top, so it starts below the messages
/// pane's header and the "new messages since ... / Mark As Read" bar Discord
/// draws under it: both paint over the overlays and hid the box's title
/// (task B113). At 100% zoom on 2.0.1: the title bar's 32 px, the 48 px
/// banner a build near its expiry shows, the 48 px channel header, about
/// 40 px of the bar and [`MARGIN`]. Discord's zoom scales the window's rem
/// size and that band with it (task T93), so the box keeps clear of
/// [`TOP_PX`] in rems, read off [`band_div`] each frame; this many px is the
/// fallback where that cannot be read.
const TOP_PX: f32 = 176.0;
/// GPUI's rem at 100% zoom, which Discord's zoom scales.
const REM: f32 = 16.0;
/// The lines the column shows at once while the window's height is unknown
/// (no scroll handle on this build, or before the first frame is laid out):
/// what fits an 800 px window, 28 lines and the frame taking 586 px of the
/// 596 left below [`TOP_PX`] and above the status bar.
const VIEW_LINES: usize = 28;
/// The height the frame adds to its lines: padding and border, top and
/// bottom. The title and hints sit in the borders and add none.
const FRAME_PX: f32 = 2.0 * (PAD_Y + BORDER);
/// Room either side of the arrow between a key and what it does.
const ARROW_PAD: f32 = 6.0;
const ARROW: &str = "→";
/// Room either side of the title and the hints, over the border.
const TAG_PAD: f32 = 6.0;
/// Room between the hints in the bottom border.
const HINT_GAP: f32 = 6.0;
const RADIUS: f32 = 8.0;
const BORDER: f32 = 1.0;
/// The most characters a line takes, the helix preset's maximum width: what
/// a key does is clipped to the room left after the widest key and arrow.
const MAX_CHARS: usize = 50;
/// How far the arrow and the hints' words sink from the muted text toward the
/// background.
const DIM: f32 = 0.35;
const SEMIBOLD: f32 = 600.0;
const POSITION_ABSOLUTE: u8 = 1;
const JUSTIFY_CENTER: u8 = 4;
const OVERFLOW_HIDDEN: u8 = 2;
const WHITE_SPACE_NOWRAP: u8 = 1;

/// One line of a part: its texts, left to right.
type Line = Vec<StatusSegment>;

type ScrollNewFn = unsafe extern "C" fn() -> usize;

/// Each plugin's part, by mount id, drawn in mount order.
static BOXES: Mutex<BTreeMap<u64, WhichKeySpec>> = Mutex::new(BTreeMap::new());

/// The column's first line in view.
static TOP: Mutex<usize> = Mutex::new(0);

fn boxes() -> MutexGuard<'static, BTreeMap<u64, WhichKeySpec>> {
   BOXES.lock().unwrap_or_else(PoisonError::into_inner)
}

fn top() -> MutexGuard<'static, usize> {
   TOP.lock().unwrap_or_else(PoisonError::into_inner)
}

/// How many lines the column showed at once on the last frame, which a page
/// of [`scroll`] counts.
static FIT: Mutex<usize> = Mutex::new(VIEW_LINES);

fn fit() -> MutexGuard<'static, usize> {
   FIT.lock().unwrap_or_else(PoisonError::into_inner)
}

/// The overlay area's measure: our scroll handles' `Rc` pointers, one
/// reference each ours for good, one for the area and one for the band at
/// its top ([`band_div`]), and the heights the last frame read.
struct Area {
   handle:  Option<usize>,
   px:      Option<f32>,
   band:    Option<usize>,
   band_px: Option<f32>,
}

static AREA: Mutex<Area> = Mutex::new(Area {
   handle:  None,
   px:      None,
   band:    None,
   band_px: None,
});

fn area() -> MutexGuard<'static, Area> {
   AREA.lock().unwrap_or_else(PoisonError::into_inner)
}

/// An invisible div filling the overlay area, which tracks our scroll handle
/// so its layout notes the area's height, or `None` where GPUI's scroll
/// handle was not found. It has no listener, so clicks pass through it.
fn area_div() -> Option<RawDiv> {
   tracked_div(|area| &mut area.handle, |s| {
      s.lengths(&s.at.inset, gpui_px(0.0));
   })
}

/// An invisible div at the overlay area's top left, [`TOP_PX`] tall at 100%
/// zoom and set in rems, so its layout notes how tall the band the box keeps
/// clear of is at Discord's zoom now. One px wide; it takes no clicks.
fn band_div() -> Option<RawDiv> {
   tracked_div(|area| &mut area.band, |s| {
      s.length(s.at.inset[0], gpui_px(0.0));
      s.length(s.at.inset[3], gpui_px(0.0));
      s.length(s.at.size[0], gpui_px(1.0));
      s.length(s.at.size[1], gpui_rems(TOP_PX / REM));
   })
}

/// An invisible absolute div styled by `style`, which tracks the scroll
/// handle `slot` picks (made on first use) so its layout notes its bounds,
/// or `None` where GPUI's scroll handle was not found.
fn tracked_div(
   slot: fn(&mut Area) -> &mut Option<usize>,
   style: impl FnOnce(&gpui::Style),
) -> Option<RawDiv> {
   let layout = crate::row_place::layout()?;
   let mut div = gpui::raw_div()?;
   gpui::style_div(&mut div, |s| {
      s.set(s.at.position, POSITION_ABSOLUTE);
      style(s);
   });
   let interactivity = crate::modal::interactivity(&mut div)?;
   let handle = *slot(&mut area()).get_or_insert_with(|| {
      // SAFETY: `sigs` checked `new` takes nothing and returns the `Rc`.
      unsafe { std::mem::transmute::<usize, ScrollNewFn>(layout.new)() }
   });
   // SAFETY: `interactivity` is our fresh div's live `Interactivity`, whose
   // `tracked_scroll_handle` starts empty and takes one counted reference,
   // dropped with the div, as `row_place` does.
   unsafe {
      let strong = std::ptr::with_exposed_provenance_mut::<usize>(handle);
      strong.write(strong.read() + 1);
      interactivity
         .add(layout.tracked)
         .cast::<usize>()
         .write_unaligned(handle);
   }
   Some(div)
}

/// The overlay area's height in window pixels as the last frame laid it out,
/// or `None` before then or where it cannot be read. Read on the UI thread,
/// as the overlays render, before this frame's layout.
fn area_px() -> Option<f32> {
   tracked_px(area().handle?)
}

/// The band [`band_div`] measures, in window pixels as the last frame laid
/// it out: [`TOP_PX`] at Discord's zoom. `None` as [`area_px`].
fn band_px() -> Option<f32> {
   tracked_px(area().band?)
}

/// The height of the div that tracks scroll handle `handle`, as the last
/// frame laid it out.
fn tracked_px(handle: usize) -> Option<f32> {
   let layout = crate::row_place::layout()?;
   // SAFETY: our handle's `Rc` allocation lives for good; its `RefCell` is
   // read only while nothing borrows it, at the offsets `sigs` decoded.
   let bounds = unsafe {
      let handle = std::ptr::with_exposed_provenance::<u8>(handle);
      let free = handle.add(layout.borrow).cast::<isize>().read_unaligned() == 0;
      free.then(|| handle.add(layout.bounds).cast::<[f32; 4]>().read_unaligned())
   }?;
   (bounds[3].is_finite() && bounds[3] > 0.0).then_some(bounds[3])
}

/// How many lines the column shows at once in an overlay area `area_px`
/// tall (`None` when unknown, which shows [`VIEW_LINES`]) above a status bar
/// `bar_px` tall: as many as fit, with the frame, under [`MAX_HEIGHT`] of
/// the area and between `top_px` (the band [`TOP_PX`] at Discord's zoom)
/// below the window's top and the status bar, and at least one.
#[expect(
   clippy::cast_possible_truncation,
   clippy::cast_sign_loss,
   reason = "clamped to a few hundred lines first"
)]
fn fit_lines(area_px: Option<f32>, bar_px: f32, top_px: f32) -> usize {
   let Some(area_px) = area_px else {
      return VIEW_LINES;
   };
   let room = MAX_HEIGHT * area_px;
   let room = room.min(area_px - bar_px - MARGIN - top_px) - FRAME_PX;
   // A hair under a whole line still counts as one, against rounding.
   ((room + 0.01) / LINE_PX).floor().clamp(1.0, 500.0) as usize
}

/// Shows or redraws part `id`, hidden while it has no line, or returns
/// `false` when the box cannot be drawn here. A part whose lines change
/// scrolls the box back to its top.
pub fn show(id: u64, keys: &WhichKeySpec) -> bool {
   if !crate::modal::hooked() {
      return false;
   }
   let changed = boxes().insert(id, keys.clone()).as_ref() != Some(keys);
   if changed {
      *top() = 0;
      crate::modal::force_redraw();
   }
   true
}

pub fn remove(id: u64) {
   if boxes().remove(&id).is_some() {
      *top() = 0;
      crate::modal::force_redraw();
   }
}

/// Scrolls the column by `pages` of the lines in view, up when negative, or
/// returns `false` while no box shows.
pub fn scroll(pages: f64) -> bool {
   let parts = boxes().values().cloned().collect::<Vec<_>>();
   let Some(grid) = grid(&parts) else {
      return false;
   };
   let fit = *fit();
   let mut top = top();
   let next = scrolled(*top, grid.cells.len(), fit, pages);
   if next != *top {
      *top = next;
      drop(top);
      crate::modal::force_redraw();
   }
   true
}

/// The first line in view after scrolling a column of `lines` lines, its
/// first in view `top`, by `pages` of the `fit` lines in view: it stops
/// where the last line comes into view, and at the first.
#[expect(
   clippy::cast_possible_truncation,
   clippy::cast_precision_loss,
   clippy::cast_sign_loss,
   reason = "a column is a few dozen lines, and the result is clamped to them"
)]
const fn scrolled(top: usize, lines: usize, fit: usize, pages: f64) -> usize {
   let last = lines.saturating_sub(fit);
   // Whole lines, rounded once, so half a page down and half a page up
   // move as far as each other with an odd number of lines in view.
   let step = (pages * fit as f64).round();
   (top as f64 + step).clamp(0.0, last as f64) as usize
}

/// The lines in view of a column of `lines` lines whose first in view is
/// `top`, `fit` at once, kept within the column.
fn view(top: usize, lines: usize, fit: usize) -> std::ops::Range<usize> {
   let start = top.min(lines.saturating_sub(fit));
   start..lines.min(start + fit)
}

/// What the bottom border says of lines out of view, before the hints:
/// `↑ 3` for lines above, `↓ 12 more` for lines below.
#[cfg(test)]
fn out_of_view(shown: &std::ops::Range<usize>, lines: usize) -> Line {
   counts(shown.start, lines.saturating_sub(shown.end), false)
}

/// The bottom border's counts of `above` and `below` lines out of view, the
/// latter `↓ 12` alone when `short`, for a box too narrow for `↓ 12 more`.
fn counts(above: usize, below: usize, short: bool) -> Line {
   let dim = |text: String| StatusSegment {
      text,
      color: None,
      block: false,
   };
   let mut tags = Vec::new();
   if above > 0 {
      tags.push(dim(format!("↑ {above}")));
   }
   if below > 0 {
      tags.push(dim(if short { format!("↓ {below}") } else { format!("↓ {below} more") }));
   }
   tags
}

/// One cell of the grid.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Cell {
   /// A line whose first text is a key: the key, then what it does.
   Key {
      key:  StatusSegment,
      does: Line,
   },
   /// Any other line, its texts as they are.
   Text(Line),
}

/// What the box draws for every part, in mount order.
#[derive(Debug, PartialEq, Eq)]
struct Grid {
   /// The first part's title that has one.
   title:      Option<String>,
   cells:      Vec<Cell>,
   /// Every part's hints.
   footer:     Line,
   /// The widest key, in characters, which every cell keeps room for.
   key_chars:  usize,
   /// The room every cell keeps after its key and arrow, in characters.
   does_chars: usize,
   /// The characters a line needs so the hints in the bottom border fit
   /// within the box, set by [`Grid::fitting_hints`].
   hint_chars: usize,
   /// Whether the count of lines below drops its `more`, so the hints fit
   /// a box at its widest; set by [`Grid::fitting_hints`].
   short_counts: bool,
}

fn chars(line: &[StatusSegment]) -> usize {
   line.iter().map(|text| text.text.chars().count()).sum()
}

/// The characters an arrow and its room take, so a text cell lines up with
/// the key cells around it.
const ARROW_CHARS: usize = 3;

/// The grid every part's lines make, or `None` while no part has a line.
fn grid(parts: &[WhichKeySpec]) -> Option<Grid> {
   let cells = parts
      .iter()
      .flat_map(|part| part.columns.iter().flatten())
      .filter(|line| !line.is_empty())
      .map(|line| match line.split_first() {
         Some((key, does)) if key.block => Cell::Key {
            key:  key.clone(),
            does: does.to_vec(),
         },
         _ => Cell::Text(line.clone()),
      })
      .collect::<Vec<_>>();
   if cells.is_empty() {
      return None;
   }
   let key_chars = cells
      .iter()
      .filter_map(|cell| match cell {
         Cell::Key { key, .. } => Some(key.text.chars().count()),
         Cell::Text(_) => None,
      })
      .max()
      .unwrap_or(0);
   let does_chars = cells
      .iter()
      .map(|cell| match cell {
         Cell::Key { does, .. } => chars(does),
         Cell::Text(line) => chars(line).saturating_sub(key_chars + ARROW_CHARS),
      })
      .max()
      .unwrap_or(0)
      .min(MAX_CHARS.saturating_sub(key_chars + ARROW_CHARS));
   Some(Grid {
      title: parts.iter().find_map(|part| part.title.clone()),
      cells,
      footer: parts.iter().flat_map(|part| part.footer.iter().cloned()).collect(),
      key_chars,
      does_chars,
      hint_chars: 0,
      short_counts: false,
   })
}

/// The characters a line needs for a box whose bottom border holds hints
/// `hints_px` wide, clear of its rounded corners.
#[expect(
   clippy::cast_possible_truncation,
   clippy::cast_sign_loss,
   reason = "a few hundred px, not negative"
)]
fn chars_for(hints_px: f32) -> usize {
   let cell_px = 2.0f32.mul_add(RADIUS - PAD_X - BORDER, hints_px);
   (cell_px / CHAR_PX).ceil().max(0.0) as usize
}

/// How wide `footer` is drawn in the bottom border: its texts, the gaps
/// between them and the tag's padding.
#[expect(clippy::cast_precision_loss, reason = "a few hints")]
fn hints_px(footer: &[StatusSegment]) -> f32 {
   let gaps = footer.len().saturating_sub(1) as f32;
   2.0f32.mul_add(TAG_PAD, gaps.mul_add(HINT_GAP, chars_px(chars(footer))))
}

/// `line` cut to `room` characters, its last kept one an ellipsis where any
/// were cut.
fn clip(line: &[StatusSegment], room: usize) -> Line {
   if chars(line) <= room {
      return line.to_vec();
   }
   let mut left = room.saturating_sub(1);
   let mut out = Vec::new();
   for text in line {
      if left == 0 {
         break;
      }
      let kept = text.text.chars().take(left).collect::<String>();
      left -= kept.chars().count();
      out.push(StatusSegment { text: kept, ..text.clone() });
   }
   match out.last_mut() {
      Some(last) => last.text.push('…'),
      None => out.push(StatusSegment {
         text:  "…".to_owned(),
         color: None,
         block: false,
      }),
   }
   out
}

#[expect(clippy::cast_precision_loss, reason = "a cell is a few dozen characters")]
fn chars_px(count: usize) -> f32 {
   count as f32 * CHAR_PX
}

impl Grid {
   /// The characters every line keeps room for: the widest entry, or the
   /// hints in the bottom border where they are wider, within [`MIN_CHARS`]
   /// and [`MAX_CHARS`].
   fn line_chars(&self) -> usize {
      (self.key_chars + ARROW_CHARS + self.does_chars)
         .max(self.hint_chars)
         .clamp(MIN_CHARS, MAX_CHARS)
   }

   /// The grid widened so its hints fit within the box's bottom border,
   /// clear of its rounded corners, with `fit` lines in view: when the
   /// column scrolls, with room for both `↑ n` and `↓ n more`, `n` the most
   /// lines out of view, so the box keeps its width as it scrolls. Where
   /// that is wider than [`MAX_CHARS`], the count below drops its `more`.
   fn fitting_hints(mut self, fit: usize) -> Self {
      let out = self.cells.len().saturating_sub(fit);
      let needed = |short: bool| {
         let mut widest = counts(out, out, short);
         widest.extend(self.footer.iter().cloned());
         if widest.is_empty() { 0 } else { chars_for(hints_px(&widest)) }
      };
      self.hint_chars = needed(false);
      if self.hint_chars > MAX_CHARS {
         self.short_counts = true;
         self.hint_chars = needed(true);
      }
      self
   }

   /// How wide every cell, one line of the column, is drawn.
   fn cell_px(&self) -> f32 {
      chars_px(self.line_chars())
   }

   /// How wide the box is drawn, its padding and border included.
   fn box_px(&self) -> f32 {
      2.0f32.mul_add(PAD_X + BORDER, self.cell_px())
   }
}

const fn opaque(rgb: u32) -> u32 {
   0xFF00_0000 | (rgb & 0x00FF_FFFF)
}

/// `text` in `argb`, a line tall.
fn piece(text: &str, argb: u32, bold: bool) -> Option<RawDiv> {
   let mut div = gpui::h_row(0.0, false)?;
   gpui::style_div(&mut div, |s| {
      s.float(s.at.flex_shrink, 0.0);
      s.length(s.at.font_size, gpui_px(FONT_PX));
      s.length(s.at.line_height, gpui_px(LINE_PX));
      s.hsla(s.at.text_color, argb_to_hsla(argb));
      if bold && let Some(field) = s.at.font_weight {
         // `Some(FontWeight(weight))`, laid out as `Some(f32)`.
         s.float(field, SEMIBOLD);
      }
   });
   let mut any = gpui::str_to_any(text)?;
   gpui::push_any(&mut div, &mut any).then_some(div)
}

/// The box's colors, as ARGB.
struct Colors {
   plain:  u32,
   accent: u32,
   dim:    u32,
}

fn colors() -> Colors {
   let pal = sunbird_palette();
   Colors {
      plain:  color_to_argb(pal.text),
      accent: color_to_argb(pal.accent),
      dim:    color_to_argb(pal.text_muted.mix(pal.bg_code, DIM)),
   }
}

fn push_texts(mut row: RawDiv, line: &[StatusSegment], plain: u32) -> RawDiv {
   for text in line {
      if let Some(div) = piece(&text.text, text.color.map_or(plain, opaque), false) {
         row = gpui::push_div(row, div);
      }
   }
   row
}

/// One cell, [`Grid::cell_px`] wide: `key → what it does`, the key in its
/// color, the arrow dim.
fn cell_div(grid: &Grid, cell: &Cell, colors: &Colors) -> Option<RawDiv> {
   let mut row = gpui::h_row(0.0, false)?;
   gpui::style_div(&mut row, |s| {
      s.length(s.at.size[0], gpui_px(grid.cell_px()));
      s.float(s.at.flex_shrink, 0.0);
      s.set(s.at.overflow_x, OVERFLOW_HIDDEN);
      s.set(s.at.white_space, WHITE_SPACE_NOWRAP);
   });
   match cell {
      Cell::Key { key, does } => {
         let color = key.color.map_or(colors.accent, opaque);
         let mut key_div = piece(&key.text, color, true)?;
         gpui::style_div(&mut key_div, |s| {
            s.length(s.at.min_size[0], gpui_px(chars_px(grid.key_chars)));
         });
         row = gpui::push_div(row, key_div);
         let mut arrow = piece(ARROW, colors.dim, false)?;
         gpui::style_div(&mut arrow, |s| s.pad_xy(ARROW_PAD, 0.0));
         row = gpui::push_div(row, arrow);
         Some(push_texts(row, &clip(does, grid.does_chars), colors.plain))
      },
      Cell::Text(line) => {
         Some(push_texts(row, &clip(line, grid.line_chars()), colors.plain))
      },
   }
}

/// A row the box's width, centred, laid over its top (`edge` 0) or bottom
/// (`edge` 2) border, holding `tag`: the title or the hints, on the box's
/// background so the border stops either side of it.
fn border_tag(edge: usize, tag: RawDiv, background: [f32; 4]) -> Option<RawDiv> {
   let mut tag = tag;
   gpui::style_div(&mut tag, |s| {
      s.pad_xy(TAG_PAD, 0.0);
      s.solid_background(background);
   });
   let mut row = gpui::h_row(0.0, false)?;
   gpui::style_div(&mut row, |s| {
      s.set(s.at.position, POSITION_ABSOLUTE);
      s.length(s.at.inset[edge], gpui_px((BORDER - LINE_PX) / 2.0));
      s.lengths(&[s.at.inset[1], s.at.inset[3]], gpui_px(0.0));
      s.set(s.at.justify_content, JUSTIFY_CENTER);
   });
   Some(gpui::push_div(row, tag))
}

/// The hints: a key in its color, a word dim.
fn footer_div(footer: &[StatusSegment], colors: &Colors) -> Option<RawDiv> {
   let mut row = gpui::h_row(HINT_GAP, false)?;
   for text in footer {
      let color = text.color.map_or(colors.dim, opaque);
      if let Some(div) = piece(&text.text, color, false) {
         row = gpui::push_div(row, div);
      }
   }
   Some(row)
}

/// Where the box sits, as its top, right, bottom and left insets: docked to
/// the bottom right corner above a status bar `bar_px` tall, its other edges
/// free, so it is only as wide as [`Grid::box_px`] and as tall as its lines
/// (up to [`MAX_HEIGHT`]).
const fn dock(bar_px: f32) -> [Option<f32>; 4] {
   [None, Some(MARGIN), Some(bar_px + MARGIN), None]
}

/// The box in the invisible div that measures the overlay area, the div
/// alone while no plugin has a line in the box, so the window's height is
/// known before it opens; or the box alone, or `None`, where the area
/// cannot be measured.
pub fn build() -> Option<RawDiv> {
   let measure = match (area_div(), band_div()) {
      (Some(measure), Some(band)) => Some(gpui::push_div(measure, band)),
      (measure, _) => measure,
   };
   let px = area_px();
   let band = band_px();
   let changed = {
      let mut area = area();
      let changed = area.px != px || area.band_px != band;
      area.px = px;
      area.band_px = band;
      changed
   };
   let bar_px = crate::status_bar::height();
   *fit() = fit_lines(px, bar_px, band.unwrap_or(TOP_PX));
   let Some(layer) = build_box(bar_px) else {
      return measure;
   };
   if changed {
      // This frame's lines follow the last frame's layout: one more frame
      // fits them to a window that was just resized or zoomed.
      crate::modal::force_redraw();
   }
   Some(match measure {
      Some(measure) => gpui::push_div(measure, layer),
      None => layer,
   })
}

/// The box, docked above a status bar `bar_px` tall, or `None` while no
/// plugin has a line in it.
fn build_box(bar_px: f32) -> Option<RawDiv> {
   let parts = boxes().values().cloned().collect::<Vec<_>>();
   let grid = grid(&parts)?.fitting_hints(*fit());
   let pal = sunbird_palette();
   let colors = colors();
   let background = color_to_hsla(pal.bg_code, None);
   let insets = dock(bar_px);
   let mut layer = gpui::v_stack(0.0)?;
   gpui::style_div(&mut layer, |s| {
      s.set(s.at.position, POSITION_ABSOLUTE);
      for (edge, inset) in insets.iter().enumerate() {
         if let Some(px) = inset {
            s.length(s.at.inset[edge], gpui_px(*px));
         }
      }
      s.length(s.at.size[0], gpui_px(grid.box_px()));
      s.length(s.at.max_size[1], gpui::fraction(MAX_HEIGHT));
   });
   let mut frame = gpui::v_stack(0.0)?;
   // The frame and the grid in it give way to the layer's highest, the grid
   // clipping its last lines, so the title stays in view on a short window.
   // The clip is the grid's own: on the frame it squared the frame's corners.
   let give_way = |s: &gpui::Style| {
      s.length(s.at.min_size[1], gpui_px(0.0));
      s.float(s.at.flex_shrink, 1.0);
   };
   gpui::style_div(&mut frame, |s| {
      give_way(s);
      s.pad_xy(PAD_X, PAD_Y);
      s.lengths(&s.at.border_widths, gpui_px(BORDER));
      s.lengths(&s.at.corner_radii, gpui_px(RADIUS));
      s.hsla(s.at.border_color, color_to_hsla(pal.border, None));
      s.solid_background(background);
   });
   let mut clip = gpui::v_stack(0.0)?;
   gpui::style_div(&mut clip, |s| {
      give_way(s);
      s.set(s.at.overflow_y, OVERFLOW_HIDDEN);
   });
   let shown = view(*top(), grid.cells.len(), *fit());
   let below = grid.cells.len().saturating_sub(shown.end);
   let mut footer = counts(shown.start, below, grid.short_counts);
   footer.extend(grid.footer.iter().cloned());
   let mut cells = gpui::v_stack(0.0)?;
   for cell in &grid.cells[shown] {
      if let Some(div) = cell_div(&grid, cell, &colors) {
         cells = gpui::push_div(cells, div);
      }
   }
   frame = gpui::push_div(frame, gpui::push_div(clip, cells));
   // No press listener: a click on the box reaches what lies under it. The
   // title and hints come after the frame, as GPUI paints a border over the
   // children of its own box.
   layer = gpui::push_div(layer, frame);
   if let Some(title) = &grid.title
      && let Some(tag) = piece(title, colors.accent, true)
      && let Some(row) = border_tag(0, tag, background)
   {
      layer = gpui::push_div(layer, row);
   }
   if !footer.is_empty()
      && let Some(hints) = footer_div(&footer, &colors)
      && let Some(row) = border_tag(2, hints, background)
   {
      layer = gpui::push_div(layer, row);
   }
   Some(layer)
}

#[cfg(test)]
mod tests {
   use super::*;

   fn segment(text: &str, block: bool) -> StatusSegment {
      StatusSegment {
         text: text.to_owned(),
         color: None,
         block,
      }
   }

   fn key(key: &str, what: &str) -> Line {
      vec![segment(key, true), segment(what, false)]
   }

   fn key_cell(key: &str, what: &str) -> Cell {
      Cell::Key {
         key:  segment(key, true),
         does: vec![segment(what, false)],
      }
   }

   #[test]
   fn every_line_is_a_cell_and_dividers_are_laid_aside() {
      let part = WhichKeySpec {
         title:   Some("Space".to_owned()),
         columns: vec![vec![key("f", "find"), key("v", "+voice")], vec![key("gg", "top")]],
         footer:  vec![segment("<esc>", false), segment("close", false)],
      };
      let grid = grid(&[part]).expect("a grid");
      assert_eq!(grid.title.as_deref(), Some("Space"));
      assert_eq!(grid.cells, vec![
         key_cell("f", "find"),
         key_cell("v", "+voice"),
         key_cell("gg", "top")
      ]);
      assert_eq!(grid.footer, vec![segment("<esc>", false), segment("close", false)]);
      assert_eq!((grid.key_chars, grid.does_chars), (2, 6));
   }

   #[test]
   fn every_cell_is_as_wide_as_the_widest_entry_up_to_a_cap() {
      let long = "x".repeat(MAX_CHARS + 10);
      let part = WhichKeySpec {
         columns: vec![vec![key("Space s g", "short"), key("a", &long)]],
         ..WhichKeySpec::default()
      };
      let grid = grid(&[part]).expect("a grid");
      assert_eq!((grid.key_chars, grid.does_chars), (9, MAX_CHARS - 9 - 3));
      assert!((grid.cell_px() - chars_px(MAX_CHARS)).abs() < 0.01);
   }

   #[test]
   fn short_keys_leave_room_for_a_whole_description() {
      // z's real entries: one-letter keys, so 41 characters fit in the 50.
      let does = "scroll the cursor's message to the middle";
      let part = WhichKeySpec {
         columns: vec![vec![key("z", does)]],
         ..WhichKeySpec::default()
      };
      let grid = grid(&[part]).expect("a grid");
      let Cell::Key { does: line, .. } = &grid.cells[0] else {
         panic!("a key cell");
      };
      assert_eq!(clip(line, grid.does_chars), vec![segment(does, false)]);
   }

   /// A sample of vimcord's NORMAL panel and its z panel, in groups as a
   /// plugin's dividers make them.
   fn normal_and_z() -> [WhichKeySpec; 2] {
      let normal = WhichKeySpec {
         title:   Some("NORMAL".to_owned()),
         columns: vec![
            vec![key("j", "next message"), key("k", "previous message"), key("gg", "top")],
            vec![key("Space s g", "search in this server"), key("zz", "centre the cursor")],
            vec![key("Space Space", "find a channel, a server or a person anywhere")],
         ],
         footer:  vec![segment("<esc>", false), segment("close", false)],
      };
      let z = WhichKeySpec {
         title:   Some("z +align".to_owned()),
         columns: vec![vec![key("z", "centre"), key("t", "top")], vec![key("b", "bottom")]],
         footer:  vec![segment("<esc>", false), segment("close", false)],
      };
      [normal, z]
   }

   #[test]
   fn every_panel_is_one_column_of_its_lines_in_order() {
      let [normal, z] = normal_and_z();
      let grid = grid(&[z]).expect("a grid");
      // The groups' dividers start no column: the lines follow one another.
      assert_eq!(grid.cells, vec![
         key_cell("z", "centre"),
         key_cell("t", "top"),
         key_cell("b", "bottom")
      ]);
      let normal = super::grid(&[normal]).expect("a grid");
      assert_eq!(normal.cells.len(), 6);
      assert_eq!(normal.cells[3], key_cell("Space s g", "search in this server"));
   }

   #[test]
   fn the_column_is_narrow_and_keeps_a_minimum_width() {
      let [normal, z] = normal_and_z();
      let z = grid(&[z]).expect("a grid");
      // Short entries still take the helix preset's 30 columns.
      assert_eq!(z.line_chars(), MIN_CHARS);
      let normal = grid(&[normal]).expect("a grid");
      // The widest key and a clipped long entry stay within 50 columns.
      assert_eq!(normal.line_chars(), MAX_CHARS);
      assert_eq!(normal.does_chars, MAX_CHARS - 11 - ARROW_CHARS);
      // Narrow beside a 1280 px window: under a third of it, frame included.
      for grid in [&z, &normal] {
         assert!(grid.box_px() < 1280.0 / 3.0, "{} px", grid.box_px());
         assert!(grid.box_px() > grid.cell_px());
      }
   }

   #[test]
   fn an_entry_past_the_maximum_is_clipped_to_the_column() {
      let part = WhichKeySpec {
         columns: vec![vec![vec![segment(&"y".repeat(80), false)]]],
         ..WhichKeySpec::default()
      };
      let grid = grid(&[part]).expect("a grid");
      assert!(grid.line_chars() <= MAX_CHARS);
      let Cell::Text(line) = &grid.cells[0] else {
         panic!("a text cell");
      };
      // What the cell draws is cut to the column's room, an ellipsis last.
      let drawn = clip(line, grid.line_chars());
      assert_eq!(chars(&drawn), grid.line_chars());
      assert!(drawn.last().is_some_and(|text| text.text.ends_with('…')));
   }

   #[test]
   fn the_widest_box_fits_every_window_from_430_px_wide() {
      // The widest column any panel draws (T60: window sizes other than
      // 1280x800), frame included, with its right margin.
      let part = WhichKeySpec {
         columns: vec![vec![vec![segment(&"y".repeat(80), false)]]],
         ..WhichKeySpec::default()
      };
      let widest = grid(&[part]).expect("a grid").box_px();
      for width in 430..4000u16 {
         let width = f32::from(width);
         assert!(widest + MARGIN <= width, "{width} px wide: a {widest} px box");
      }
      // From 1024 px it leaves more than half the window to its left.
      for width in [1024.0, 1280.0, 1600.0, 1920.0, 2560.0, 3840.0f32] {
         assert!(widest + MARGIN < width / 2.0, "{width} px wide: a {widest} px box");
      }
   }

   #[test]
   fn the_hints_fit_within_the_bottom_border() {
      // The ? box's hints (T60: on a 1024x700 window `↑ 9 <esc> close ?
      // close <c-d>/<c-u> scroll` ran past both of the box's sides).
      let hints = ["<esc>", "close", "?", "close", "<c-d>/<c-u>", "scroll"]
         .map(|text| segment(text, false))
         .to_vec();
      let part = |lines: usize| WhichKeySpec {
         columns: vec![(0..lines).map(|n| key(&format!("k{n}"), "does a thing")).collect()],
         footer: hints.clone(),
         ..WhichKeySpec::default()
      };
      let bare = grid(&[part(34)]).expect("a grid");
      assert!(hints_px(&hints) > bare.box_px(), "the case the fix is for");
      // A column that fits whole: room for the hints alone.
      let whole = grid(&[part(34)]).expect("a grid").fitting_hints(40);
      assert!(2.0f32.mul_add(RADIUS, hints_px(&hints)) <= whole.box_px() + 0.01);
      // One that scrolls: room for both counts too, in full where they fit.
      let scrolls = grid(&[part(34)]).expect("a grid").fitting_hints(25);
      assert!(scrolls.box_px() > whole.box_px());
      assert!(!scrolls.short_counts);
      // At every scroll of columns up to 150 lines, in windows from 200 px
      // tall, the hints drawn fit, the box no wider than the widest column.
      for lines in [34, 60, 150] {
         for height in (200..1500u16).step_by(10) {
            let fit = fit_lines(Some(f32::from(height)), BAR_PX, TOP_PX);
            let grid = grid(&[part(lines)]).expect("a grid").fitting_hints(fit);
            assert!(grid.line_chars() <= MAX_CHARS);
            for top in 0..=lines.saturating_sub(fit) {
               let shown = view(top, lines, fit);
               let mut footer = counts(shown.start, lines - shown.end, grid.short_counts);
               footer.extend(hints.iter().cloned());
               let need = 2.0f32.mul_add(RADIUS, hints_px(&footer));
               assert!(need <= grid.box_px() + 0.01, "{lines} lines, {height} px, top {top}");
            }
         }
      }
      // A short box keeps its width.
      let z = WhichKeySpec {
         columns: vec![vec![key("z", "middle")]],
         footer: ["<esc>", "close"].map(|text| segment(text, false)).to_vec(),
         ..WhichKeySpec::default()
      };
      assert_eq!(grid(&[z]).expect("a grid").fitting_hints(25).line_chars(), MIN_CHARS);
   }

   #[test]
   fn the_box_is_docked_to_the_bottom_right_corner() {
      let [top, right, bottom, left] = dock(30.0);
      // Right and bottom only, so it hugs the corner and leaves the left be.
      assert_eq!((top, left), (None, None));
      assert_eq!(right, Some(MARGIN));
      assert_eq!(bottom, Some(30.0 + MARGIN));
   }

   #[test]
   fn a_line_with_no_key_is_a_text_cell() {
      let part = WhichKeySpec {
         columns: vec![vec![vec![segment("g  +go", false)], key("d", "down")]],
         ..WhichKeySpec::default()
      };
      let grid = grid(&[part]).expect("a grid");
      assert_eq!(grid.cells[0], Cell::Text(vec![segment("g  +go", false)]));
      // Its six characters fit in the room after the key and arrow.
      assert_eq!(grid.does_chars, 4);
   }

   #[test]
   fn parts_follow_in_mount_order_and_empty_ones_hide() {
      let empty = WhichKeySpec::default();
      assert_eq!(grid(std::slice::from_ref(&empty)), None);
      // A title alone shows no box.
      let titled = WhichKeySpec {
         title: Some("Space".to_owned()),
         ..WhichKeySpec::default()
      };
      assert_eq!(grid(std::slice::from_ref(&titled)), None);
      let a = WhichKeySpec {
         columns: vec![vec![key("a", "one")], Vec::new()],
         ..WhichKeySpec::default()
      };
      let b = WhichKeySpec {
         columns: vec![vec![key("b", "two")]],
         ..WhichKeySpec::default()
      };
      let grid = grid(&[a, empty, titled, b]).expect("a grid");
      assert_eq!(grid.cells, vec![key_cell("a", "one"), key_cell("b", "two")]);
      assert_eq!(grid.title.as_deref(), Some("Space"));
   }

   #[test]
   fn half_a_page_scrolls_half_the_view_and_stops_at_the_ends() {
      let lines = 60;
      for fit in [VIEW_LINES, 22, 30] {
         let last = lines - fit;
         // Ctrl-d: half the lines in view, then on until the last line shows.
         assert_eq!(scrolled(0, lines, fit, 0.5), fit / 2);
         assert_eq!(scrolled(fit / 2, lines, fit, 0.5), fit.min(last));
         assert_eq!(scrolled(last, lines, fit, 0.5), last);
         // Ctrl-u: back up, and no further than the first line.
         assert_eq!(scrolled(last, lines, fit, -0.5), last.saturating_sub(fit / 2));
         assert_eq!(scrolled(3, lines, fit, -0.5), 0);
         assert_eq!(scrolled(0, lines, fit, -0.5), 0);
         // A huge number reaches either end.
         assert_eq!(scrolled(0, lines, fit, 1e9), last);
         assert_eq!(scrolled(last, lines, fit, -1e9), 0);
      }
      assert_eq!(scrolled(VIEW_LINES, lines, VIEW_LINES, 0.5), lines - VIEW_LINES);
      // A tall window's view: half of it is past the last stop.
      assert_eq!(scrolled(0, lines, 46, 0.5), lines - 46);
   }

   #[test]
   fn half_a_page_up_undoes_half_a_page_down() {
      // T60: 21 lines in view on a 1024x600 window, Ctrl-d went 11 down and
      // Ctrl-u only 10 back, never reaching the top.
      for fit in 1..40 {
         for top in 0..=20 {
            let down = scrolled(top, 60, fit, 0.5);
            if down < 60 - fit {
               assert_eq!(scrolled(down, 60, fit, -0.5), top, "fit {fit}, top {top}");
            }
         }
      }
   }

   #[test]
   fn a_column_that_fits_does_not_scroll() {
      assert_eq!(scrolled(0, VIEW_LINES, VIEW_LINES, 0.5), 0);
      assert_eq!(scrolled(0, 3, VIEW_LINES, 1.0), 0);
      assert_eq!(view(0, 3, VIEW_LINES), 0..3);
      assert_eq!(out_of_view(&view(0, 3, VIEW_LINES), 3), Vec::<StatusSegment>::new());
      // A column a taller window fits whole, though a short one scrolls it.
      assert_eq!(scrolled(0, 40, 46, 0.5), 0);
      assert_eq!(view(0, 40, 46), 0..40);
   }

   #[test]
   fn the_view_shows_its_lines_and_says_how_many_are_out_of_it() {
      let lines = 60;
      for fit in [VIEW_LINES, 22, 30] {
         // At the top: the first lines, and how many follow.
         let shown = view(0, lines, fit);
         assert_eq!(shown, 0..fit);
         assert_eq!(out_of_view(&shown, lines), vec![segment(
            &format!("↓ {} more", lines - fit),
            false
         )]);
         // Half a page down: lines above and below.
         let shown = view(fit / 2, lines, fit);
         assert_eq!(shown, fit / 2..fit / 2 + fit);
         assert_eq!(out_of_view(&shown, lines), vec![
            segment(&format!("↑ {}", fit / 2), false),
            segment(&format!("↓ {} more", lines - fit / 2 - fit), false),
         ]);
         // At the bottom, the last line in view and nothing below.
         let shown = view(lines - fit, lines, fit);
         assert_eq!(shown.end, lines);
         assert_eq!(out_of_view(&shown, lines), vec![segment(
            &format!("↑ {}", lines - fit),
            false
         )]);
         // A top left past the end, after the column got shorter, keeps a
         // full view that ends on the last line.
         assert_eq!(view(50, 40, fit), 40 - fit..40);
      }
   }

   /// The status bar's height on Linux.
   const BAR_PX: f32 = 20.0;

   #[expect(clippy::cast_precision_loss, reason = "a few dozen lines")]
   fn box_px(lines: usize) -> f32 {
      (lines as f32).mul_add(LINE_PX, FRAME_PX)
   }

   #[test]
   fn the_view_follows_the_window_height() {
      // Unknown: the lines an 800 px window fits with room to spare.
      assert_eq!(fit_lines(None, BAR_PX, TOP_PX), VIEW_LINES);
      assert!(box_px(VIEW_LINES) <= 800.0 - BAR_PX - MARGIN - TOP_PX);
      // Up to 1020 px the room below TOP_PX, past it 80% of the window, less
      // the frame's 26 px, in 20 px lines.
      assert_eq!(fit_lines(Some(800.0), BAR_PX, TOP_PX), 28);
      assert_eq!(fit_lines(Some(600.0), BAR_PX, TOP_PX), 18);
      assert_eq!(fit_lines(Some(720.0), BAR_PX, TOP_PX), 24);
      // T82's 1024x700 and 1024x600 outputs, their windows 30 px shorter
      // under sway's title bar.
      assert_eq!(fit_lines(Some(670.0), BAR_PX, TOP_PX), 22);
      assert_eq!(fit_lines(Some(570.0), BAR_PX, TOP_PX), 17);
      assert_eq!(fit_lines(Some(1080.0), BAR_PX, TOP_PX), 41);
      assert_eq!(fit_lines(Some(1440.0), BAR_PX, TOP_PX), 56);
      // A tiny window still shows a line, its box clipped.
      assert_eq!(fit_lines(Some(100.0), BAR_PX, TOP_PX), 1);
      assert_eq!(fit_lines(Some(10.0), BAR_PX, TOP_PX), 1);
   }

   #[test]
   fn the_view_and_frame_fit_every_window_from_200_px() {
      for height in 200..2000u16 {
         let height = f32::from(height);
         let fit = fit_lines(Some(height), BAR_PX, TOP_PX);
         let px = box_px(fit);
         // Under the box's cap, between TOP_PX and the status bar, and one
         // more line would not be.
         let below_top = |px: f32| TOP_PX + px + MARGIN + BAR_PX <= height;
         let fits = |px: f32| px <= MAX_HEIGHT * height && below_top(px);
         if height >= TOP_PX + box_px(1) + MARGIN + BAR_PX {
            assert!(fits(px), "{height} px: {fit} lines, {px} px");
         }
         assert!(fit == 1 || fits(px), "{height} px: {fit} lines, {px} px");
         assert!(!fits(box_px(fit + 1)), "{height} px: {fit} lines");
      }
   }

   #[test]
   fn the_box_starts_below_the_messages_header_and_new_messages_bar() {
      // B113: at 1024x700 on 2.0.1 the box's top was 118 px down the 670 px
      // window, and Discord's 'new messages' bar, drawn from 129 px down to
      // about 165 over the overlays, hid its title and first lines. The
      // box's bottom is the status bar's height and MARGIN up from the
      // window's bottom.
      for height in [570.0, 670.0, 770.0, 800.0, 1000.0, 1080.0f32] {
         let top = height - BAR_PX - MARGIN - box_px(fit_lines(Some(height), BAR_PX, TOP_PX));
         assert!(top >= TOP_PX, "{height} px: the box's top at {top} px");
      }
   }

   #[test]
   fn the_box_keeps_clear_of_the_band_at_every_zoom() {
      // T93: Discord's zoom scales the rem, and the header and bar with it,
      // so at 110% the band is 193.6 px, which 176 px fell 17.6 px short of.
      // The band is set in rems of what it measures at 100%, and its height
      // read off the layout (`band_px`, live only: no GPUI here); this takes
      // the zoomed band as that read gives it.
      assert_eq!(gpui_rems(TOP_PX / REM), gpui_rems(11.0));
      for zoom in [1.0, 1.1, 1.25, 1.5f32] {
         let band = TOP_PX * zoom;
         for height in [570.0, 670.0, 800.0, 1000.0, 1080.0f32] {
            let top = height - BAR_PX - MARGIN - box_px(fit_lines(Some(height), BAR_PX, band));
            assert!(top >= band, "{zoom}x, {height} px: the box's top at {top} px");
         }
      }
      // T82's 1024x700 window at 110%: 21 lines where 100% shows 22.
      assert_eq!(fit_lines(Some(670.0), BAR_PX, TOP_PX * 1.1), 21);
   }

   #[test]
   fn a_long_line_is_clipped_with_an_ellipsis() {
      let line = vec![segment("abc", false), segment("defg", false)];
      assert_eq!(clip(&line, 7), line);
      assert_eq!(clip(&line, 5), vec![segment("abc", false), segment("d…", false)]);
      assert_eq!(clip(&line, 3), vec![segment("ab…", false)]);
      assert_eq!(clip(&line, 0), vec![segment("…", false)]);
   }
}
