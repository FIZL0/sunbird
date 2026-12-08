//! Pane frames (`pane-frames-N`): a frame around each of Discord's four
//! panes, servers, channels, messages and members, with its number and name
//! set into its top border as lazygit does, and frame `N` lit as the picked
//! pane. vimcord holds it for its TUI look, after system24's.
//!
//! The frames are pushed onto the overlays [`crate::modal`] hooks, under the
//! status bar, and take no clicks: they reach the panes under them. They are
//! drawn from the widths the workspace last laid the server rail and the
//! channel sidebar out at ([`crate::sidebar::laid_out`]); the member list's
//! width is not read from Discord, so its frame takes [`MEMBERS_WIDTH`], what
//! Phoenix Linux drew on 2026-12-07 at a 1280 px window. Linux only, like the
//! status bar.

use std::sync::atomic::{
   AtomicU8,
   Ordering,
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

/// Discord's title bar, which the frames start under.
const TITLE_BAR: f32 = 32.0;
/// The member list (or a DM's profile) at the window's right.
const MEMBERS_WIDTH: f32 = 322.0;
const LABEL_PX: f32 = 12.0;
const LABEL_LINE: f32 = 14.0;
/// How far from a frame's left corner its label starts.
const LABEL_LEFT: f32 = 8.0;
const POSITION_ABSOLUTE: u8 = 1;
const SEMIBOLD: f32 = 600.0;

/// The lit pane, 1-4, or 0 while no plugin holds the frames.
static LIT: AtomicU8 = AtomicU8::new(0);

/// Whether the frames can be drawn on this build.
pub fn ready() -> bool {
   cfg!(target_os = "linux") && crate::modal::hooked() && crate::sidebar::ready()
}

/// Shows the frames with pane `lit` lit, or hides them for `None`.
pub fn show(lit: Option<u8>) {
   let lit = lit.unwrap_or(0);
   if LIT.swap(lit, Ordering::AcqRel) != lit {
      crate::modal::force_redraw();
   }
}

/// One frame: its number, its name, and where it lies as distances from the
/// window's edges (`None` for an edge it does not hold, where its width
/// does).
#[derive(Clone, Copy, Debug, PartialEq)]
struct Frame {
   number: u8,
   name:   &'static str,
   left:   Option<f32>,
   right:  Option<f32>,
   width:  Option<f32>,
}

/// The four frames, for a rail and a sidebar (rail, border and channel
/// column) that wide: the servers on the rail, the channels beside it, the
/// members at the right and the messages between. A collapsed sidebar leaves
/// the channels' frame out.
fn frames(rail: f32, sidebar: f32) -> Vec<Frame> {
   let mut out = vec![Frame {
      number: 1,
      name:   "servers",
      left:   Some(0.0),
      right:  None,
      width:  Some(rail),
   }];
   if sidebar > rail {
      out.push(Frame {
         number: 2,
         name:   "channels",
         left:   Some(rail),
         right:  None,
         width:  Some(sidebar - rail),
      });
   }
   out.push(Frame {
      number: 3,
      name:   "messages",
      left:   Some(sidebar),
      right:  Some(MEMBERS_WIDTH),
      width:  None,
   });
   out.push(Frame {
      number: 4,
      name:   "members",
      left:   None,
      right:  Some(0.0),
      width:  Some(MEMBERS_WIDTH),
   });
   out
}

/// About how wide one character of a label is drawn, in a terminal's font.
const LABEL_CHAR: f32 = 7.5;

/// A frame's label, as lazygit writes it: `[1] servers`, or only `[1]` in a
/// frame too narrow for its name (the server rail).
fn label(frame: &Frame) -> String {
   let full = format!("[{}] {}", frame.number, frame.name);
   let room = frame.width.map_or(f32::INFINITY, |width| width - 2.0 * LABEL_LEFT);
   #[expect(clippy::cast_precision_loss, reason = "a label is a few characters")]
   let needed = full.chars().count() as f32 * LABEL_CHAR + 8.0;
   if needed <= room { full } else { format!("[{}]", frame.number) }
}

fn frame_div(frame: &Frame, lit: bool, bottom: f32) -> Option<RawDiv> {
   let pal = sunbird_palette();
   let color = if lit { pal.accent } else { pal.border };
   let mut div = gpui::raw_div()?;
   gpui::style_div(&mut div, |s| {
      s.set(s.at.position, POSITION_ABSOLUTE);
      s.length(s.at.inset[0], gpui_px(TITLE_BAR + LABEL_LINE / 2.0));
      s.length(s.at.inset[2], gpui_px(bottom));
      if let Some(left) = frame.left {
         s.length(s.at.inset[3], gpui_px(left));
      }
      if let Some(right) = frame.right {
         s.length(s.at.inset[1], gpui_px(right));
      }
      if let Some(width) = frame.width {
         s.length(s.at.size[0], gpui_px(width));
      }
      s.lengths(&s.at.border_widths, gpui_px(1.0));
      s.hsla(s.at.border_color, color_to_hsla(color, None));
   });
   let mut tag = gpui::h_row(0.0, false)?;
   let text = if lit { color_to_argb(pal.accent) } else { color_to_argb(pal.text_muted) };
   gpui::style_div(&mut tag, |s| {
      s.set(s.at.position, POSITION_ABSOLUTE);
      s.length(s.at.inset[0], gpui_px(-LABEL_LINE / 2.0 - 1.0));
      s.length(s.at.inset[3], gpui_px(LABEL_LEFT));
      s.pad_xy(4.0, 0.0);
      s.length(s.at.font_size, gpui_px(LABEL_PX));
      s.length(s.at.line_height, gpui_px(LABEL_LINE));
      s.hsla(s.at.text_color, argb_to_hsla(text));
      s.solid_background(color_to_hsla(pal.bg_code, None));
      if lit && let Some(field) = s.at.font_weight {
         // `Some(FontWeight(weight))`, laid out as `Some(f32)`.
         s.float(field, SEMIBOLD);
      }
   });
   let mut any = gpui::str_to_any(&label(frame))?;
   if !gpui::push_any(&mut tag, &mut any) {
      return None;
   }
   Some(gpui::push_div(div, tag))
}

/// The frames, or `None` while no plugin holds them or the sidebar was not
/// laid out yet. No press listener: clicks reach the panes under them.
pub fn build() -> Option<RawDiv> {
   let lit = LIT.load(Ordering::Acquire);
   if lit == 0 {
      return None;
   }
   let (rail, sidebar) = crate::sidebar::laid_out()?;
   let bottom = crate::status_bar::height();
   let mut layer = gpui::raw_div()?;
   gpui::style_div(&mut layer, |s| {
      s.set(s.at.position, POSITION_ABSOLUTE);
      s.lengths(&s.at.inset, gpui_px(0.0));
   });
   for frame in frames(rail, sidebar) {
      if let Some(div) = frame_div(&frame, frame.number == lit, bottom) {
         layer = gpui::push_div(layer, div);
      }
   }
   Some(layer)
}

#[cfg(test)]
mod tests {
   use super::*;

   #[test]
   fn four_frames_side_by_side_numbered_left_to_right() {
      let shown = frames(75.0, 377.0);
      let numbers = shown.iter().map(|frame| frame.number).collect::<Vec<_>>();
      assert_eq!(numbers, vec![1, 2, 3, 4]);
      assert_eq!(shown[0].width, Some(75.0));
      assert_eq!((shown[1].left, shown[1].width), (Some(75.0), Some(302.0)));
      assert_eq!((shown[2].left, shown[2].right), (Some(377.0), Some(MEMBERS_WIDTH)));
      assert_eq!((shown[3].right, shown[3].width), (Some(0.0), Some(MEMBERS_WIDTH)));
   }

   #[test]
   fn a_collapsed_sidebar_has_no_channels_frame() {
      let shown = frames(75.0, 75.0);
      let numbers = shown.iter().map(|frame| frame.number).collect::<Vec<_>>();
      assert_eq!(numbers, vec![1, 3, 4]);
      assert_eq!(shown[1].left, Some(75.0));
   }

   #[test]
   fn labels_carry_the_pane_key() {
      let shown = frames(75.0, 377.0);
      let labels = shown.iter().map(label).collect::<Vec<_>>();
      // The rail is too narrow for its name.
      assert_eq!(labels, ["[1]", "[2] channels", "[3] messages", "[4] members"]);
      let wide = frames(200.0, 500.0);
      assert_eq!(label(&wide[0]), "[1] servers");
   }
}
