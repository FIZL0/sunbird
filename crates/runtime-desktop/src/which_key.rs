//! The which-key box along the window's bottom, above the status bar, that
//! wasm plugins fill through the `which-key` slot. It is drawn like `LazyVim`'s
//! which-key (folke/which-key.nvim, Apache-2.0): a rounded frame the window's
//! width with its title set into the top border, the keys in an even grid of
//! cells, each `key → what it does`, and hints set into the bottom border.
//! It is pushed onto the overlays [`crate::modal`] hooks, and takes no
//! clicks: they reach what lies under it. Linux only for now, like the status
//! bar.
//!
//! The window's width is not known here, so the cells all take the widest
//! entry's width and wrap onto the next line where the window ends: the grid
//! reads left to right, then top to bottom.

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
/// Room above and below the grid, past the title and hints in the borders.
const PAD_Y: f32 = 12.0;
/// Room after each cell, so neighbouring cells stand apart.
const CELL_GAP: f32 = 20.0;
/// The share of the window's height the box may take at most.
const MAX_HEIGHT: f32 = 0.8;
/// Room either side of the arrow between a key and what it does.
const ARROW_PAD: f32 = 6.0;
const ARROW: &str = "→";
/// Room either side of the title and the hints, over the border.
const TAG_PAD: f32 = 6.0;
/// Room between the hints in the bottom border.
const HINT_GAP: f32 = 6.0;
const RADIUS: f32 = 8.0;
const BORDER: f32 = 1.0;
/// What a key does is clipped past this many characters, so one long entry
/// does not widen every cell: three columns of vimcord's every binding
/// (keys up to `Space Space`) fit a 1280 px window.
const MAX_DOES_CHARS: usize = 36;
/// How far the arrow and the hints' words sink from the muted text toward the
/// background.
const DIM: f32 = 0.35;
const SEMIBOLD: f32 = 600.0;
const POSITION_ABSOLUTE: u8 = 1;
const JUSTIFY_CENTER: u8 = 4;
const FLEX_WRAP: u8 = 1;
const OVERFLOW_HIDDEN: u8 = 2;
const WHITE_SPACE_NOWRAP: u8 = 1;

/// One line of a part: its texts, left to right.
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
      .min(MAX_DOES_CHARS);
   Some(Grid {
      title: parts.iter().find_map(|part| part.title.clone()),
      cells,
      footer: parts.iter().flat_map(|part| part.footer.iter().cloned()).collect(),
      key_chars,
      does_chars,
   })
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
   /// How wide every cell is drawn, its gap after it included.
   fn cell_px(&self) -> f32 {
      chars_px(self.key_chars + ARROW_CHARS + self.does_chars) + CELL_GAP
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
         let room = grid.key_chars + ARROW_CHARS + grid.does_chars;
         Some(push_texts(row, &clip(line, room), colors.plain))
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

/// The box, or `None` while no plugin has a line in it.
pub fn build() -> Option<RawDiv> {
   let parts = boxes().values().cloned().collect::<Vec<_>>();
   let grid = grid(&parts)?;
   let pal = sunbird_palette();
   let colors = colors();
   let background = color_to_hsla(pal.bg_code, None);
   let bottom = crate::status_bar::height() + MARGIN;
   let mut layer = gpui::v_stack(0.0)?;
   gpui::style_div(&mut layer, |s| {
      s.set(s.at.position, POSITION_ABSOLUTE);
      s.lengths(&[s.at.inset[1], s.at.inset[3]], gpui_px(MARGIN));
      s.length(s.at.inset[2], gpui_px(bottom));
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
   let mut cells = gpui::h_row(0.0, false)?;
   gpui::style_div(&mut cells, |s| s.set(s.at.flex_wrap, FLEX_WRAP));
   for cell in &grid.cells {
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
   if !grid.footer.is_empty()
      && let Some(hints) = footer_div(&grid.footer, &colors)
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
      let long = "x".repeat(MAX_DOES_CHARS + 10);
      let part = WhichKeySpec {
         columns: vec![vec![key("Space s g", "short"), key("a", &long)]],
         ..WhichKeySpec::default()
      };
      let grid = grid(&[part]).expect("a grid");
      assert_eq!((grid.key_chars, grid.does_chars), (9, MAX_DOES_CHARS));
      assert!((grid.cell_px() - (chars_px(9 + 3 + MAX_DOES_CHARS) + CELL_GAP)).abs() < 0.01);
   }

   #[test]
   fn three_of_the_widest_cells_fit_a_1280_px_window() {
      let long = "x".repeat(MAX_DOES_CHARS + 10);
      let part = WhichKeySpec {
         columns: vec![vec![key("Space Space", &long)]],
         ..WhichKeySpec::default()
      };
      let grid = grid(&[part]).expect("a grid");
      let room = 2.0f32.mul_add(-(MARGIN + PAD_X + BORDER), 1280.0);
      assert!(3.0 * grid.cell_px() <= room, "{} > {room}", 3.0 * grid.cell_px());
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
   fn a_long_line_is_clipped_with_an_ellipsis() {
      let line = vec![segment("abc", false), segment("defg", false)];
      assert_eq!(clip(&line, 7), line);
      assert_eq!(clip(&line, 5), vec![segment("abc", false), segment("d…", false)]);
      assert_eq!(clip(&line, 3), vec![segment("ab…", false)]);
      assert_eq!(clip(&line, 0), vec![segment("…", false)]);
   }
}
