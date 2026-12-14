//! Pane frames (`pane-frames-N`): a frame around each of Discord's four
//! panes, servers, channels, messages and members, with its number and name
//! set into its top border as lazygit does, and frame `N` lit as the picked
//! pane. vimcord holds it for its TUI look, after refact0r's system24 (MIT):
//! square 2 px frames a gap apart, faint with the label in the dimmest text,
//! the lit one in the accent, all in Discord's live colors.
//!
//! The frames are pushed onto the overlays [`crate::modal`] hooks, under the
//! status bar, and take no clicks: they reach the panes under them. They are
//! drawn from the widths the workspace last laid the server rail and the
//! channel sidebar out at ([`crate::sidebar::laid_out`]). The members' frame
//! goes around the panel at the window's right, the member list or a DM's
//! profile, while that panel's render runs: GPUI calls it on every frame the
//! panel is shown and never while it is hidden. Each panel has a fixed width
//! in Discord ([`Side::width`]). Discord's zoom scales the window's rem size,
//! the title bar, the rail, the sidebar and the panels alike, so every edge
//! is set in rems of what it measures at 100%. Linux only, like the status
//! bar.

use std::{
   sync::{
      OnceLock,
      atomic::{
         AtomicBool,
         AtomicU8,
         Ordering,
      },
      mpsc,
   },
   time::Duration,
};

use phoenix_hook::image::Image;
use phoenix_themes::Color;

use crate::{
   gpui::{
      self,
      RawDiv,
      argb_to_hsla,
      gpui_px,
      gpui_rems,
   },
   mana_theme::{
      SunbirdPalette,
      color_to_argb,
      color_to_hsla,
      sunbird_palette,
   },
};

/// Discord's title bar, which the frames start under: 32 px at 100% zoom,
/// 35 px at 110% (measured on 2.0.100825).
const TITLE_BAR: f32 = 32.0;
/// The member list at the window's right: 264 px and its 1 px left border at
/// 100% zoom, whatever the window's width (measured at 1280 and 1700 px
/// windows on 2.0.100825; 291 px at 110%).
const MEMBERS_WIDTH: f32 = 265.0;
/// A DM's profile panel at the window's right, at 100% zoom (measured at a
/// 1280 px window on 2.0.100825).
const PROFILE_WIDTH: f32 = 322.0;
/// GPUI's rem at 100% zoom, which Discord's zoom scales.
const REM: f32 = 16.0;
/// system24's panel labels: 16 px, weight 500, 8 px from the corner with
/// 4 px either side.
const LABEL_PX: f32 = 16.0;
const LABEL_LINE: f32 = 18.0;
/// How far from a frame's left corner its label starts.
const LABEL_LEFT: f32 = 8.0;
const LABEL_WEIGHT: f32 = 500.0;
/// system24's `--border-thickness`.
const BORDER: f32 = 2.0;
/// How far each frame keeps in from its pane's edges, so neighbouring frames
/// stand twice this apart, as system24's panels stand `--gap` apart (8 px in
/// vimcord's original).
const GAP: f32 = 4.0;
/// How far an unlit label's color sinks from the muted text toward the
/// background: system24's labels are its dimmest text, `--text-5`.
const LABEL_DIM: f32 = 0.52;
const POSITION_ABSOLUTE: u8 = 1;
/// How long after a frame that drew the members' frame its panel must have
/// rendered again, or the frames are drawn once more without it: many
/// frames' time, as the panel renders in the same frame.
const HIDDEN_AFTER: Duration = Duration::from_millis(200);

/// The lit pane, 1-4, or 0 while no plugin holds the frames.
static LIT: AtomicU8 = AtomicU8::new(0);

/// What shows at the window's right, where the members' frame goes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
enum Side {
   Nothing = 0,
   Members = 1,
   Profile = 2,
}

impl Side {
   /// How wide it is at 100% zoom.
   const fn width(self) -> f32 {
      match self {
         Self::Nothing => 0.0,
         Self::Members => MEMBERS_WIDTH,
         Self::Profile => PROFILE_WIDTH,
      }
   }

   const fn from_u8(side: u8) -> Self {
      match side {
         1 => Self::Members,
         2 => Self::Profile,
         _ => Self::Nothing,
      }
   }
}

/// A side panel's render, `(self, window, ..) -> ..`, forwarded whole: six
/// argument registers in, two back.
type RenderFn = unsafe extern "C" fn(usize, usize, usize, usize, usize, usize) -> Returned;

#[repr(C)]
struct Returned(usize, usize);

/// A side panel whose render is hooked.
struct Panel {
   side:     Side,
   render:   OnceLock<RenderFn>,
   /// Whether it rendered since the frames were last built.
   rendered: AtomicBool,
}

impl Panel {
   const fn new(side: Side) -> Self {
      Self {
         side,
         render: OnceLock::new(),
         rendered: AtomicBool::new(false),
      }
   }

   fn hooked(&self) -> bool {
      self.render.get().is_some()
   }

   /// Runs its render and notes it, redrawing the frames when the panel just
   /// showed.
   ///
   /// # Safety
   ///
   /// The arguments are the render's own registers.
   unsafe fn run(&self, args: [usize; 6]) -> Returned {
      let render = *self.render.wait();
      // SAFETY: the render's own argument registers, per the caller.
      let returned = unsafe { render(args[0], args[1], args[2], args[3], args[4], args[5]) };
      if !self.rendered.swap(true, Ordering::AcqRel)
         && LIT.load(Ordering::Acquire) != 0
         && Side::from_u8(DRAWN.load(Ordering::Acquire)) != self.side
      {
         crate::modal::force_redraw();
      }
      returned
   }
}

static MEMBERS: Panel = Panel::new(Side::Members);
static PROFILE: Panel = Panel::new(Side::Profile);
/// The [`Side`] the frames last built framed.
static DRAWN: AtomicU8 = AtomicU8::new(Side::Nothing as u8);
/// Wakes the thread that redraws the frames once the framed panel stops
/// rendering.
static WATCH: OnceLock<mpsc::SyncSender<()>> = OnceLock::new();

/// Whether the frames can be drawn on this build.
pub fn ready() -> bool {
   cfg!(target_os = "linux") && crate::modal::hooked() && crate::sidebar::ready()
}

/// Hooks the side panels' renders, from [`crate::prepare`], before Discord's
/// threads run. Linux x86-64 only: the frames are Linux only, and the detours
/// forward System V's argument and return registers. Without the member
/// list's, the members' frame is always drawn at the member list's width.
pub fn install(image: &Image<'static>, ix: &crate::located::LazyIndex<'_>) {
   if !cfg!(all(target_os = "linux", target_arch = "x86_64")) {
      return;
   }
   hook_panel(
      image,
      &MEMBERS,
      crate::located::MEMBER_LIST.get(ix),
      members_detour as *const () as usize,
   );
   hook_panel(
      image,
      &PROFILE,
      crate::located::DM_PROFILE.get(ix),
      profile_detour as *const () as usize,
   );
}

fn hook_panel(
   image: &Image<'static>,
   panel: &Panel,
   render: phoenix_sigs::Found<usize>,
   detour: usize,
) {
   let render = match render {
      Ok(render) => render,
      Err(err) => {
         log::warn!("pane frames: {err}, {:?} is not followed", panel.side);
         return;
      },
   };
   // SAFETY: runs from `prepare` before Discord's threads; the detour forwards
   // every argument register and both return registers to the original.
   let original = unsafe { crate::hook::<RenderFn>(image, render, detour, "pane frames") };
   if let Some(original) = original {
      let _ = panel.render.set(original);
      log::info!("pane frames: hooked the {:?} render @ {render:#x}", panel.side);
   }
}

unsafe extern "C" fn members_detour(
   arg0: usize,
   arg1: usize,
   arg2: usize,
   arg3: usize,
   arg4: usize,
   arg5: usize,
) -> Returned {
   // SAFETY: the render's own argument registers.
   unsafe { MEMBERS.run([arg0, arg1, arg2, arg3, arg4, arg5]) }
}

unsafe extern "C" fn profile_detour(
   arg0: usize,
   arg1: usize,
   arg2: usize,
   arg3: usize,
   arg4: usize,
   arg5: usize,
) -> Returned {
   // SAFETY: the render's own argument registers.
   unsafe { PROFILE.run([arg0, arg1, arg2, arg3, arg4, arg5]) }
}

/// The panel that rendered since the last call, the member list first, or
/// the member list where its render is not hooked.
fn side_shown() -> Side {
   let members = MEMBERS.rendered.swap(false, Ordering::AcqRel);
   let profile = PROFILE.rendered.swap(false, Ordering::AcqRel);
   if members || !MEMBERS.hooked() {
      Side::Members
   } else if profile {
      Side::Profile
   } else {
      Side::Nothing
   }
}

/// Redraws the frames [`HIDDEN_AFTER`] after one that framed a side panel if
/// that panel has not rendered since, as when it was hidden: nothing else
/// redraws the window then.
fn watch_hidden() {
   let sender = WATCH.get_or_init(|| {
      let (sender, woken) = mpsc::sync_channel::<()>(1);
      let spawned = std::thread::Builder::new()
         .name("sunbird-pane-frames".into())
         .spawn(move || {
            while woken.recv().is_ok() {
               std::thread::sleep(HIDDEN_AFTER);
               let panel = match Side::from_u8(DRAWN.load(Ordering::Acquire)) {
                  Side::Members => &MEMBERS,
                  Side::Profile => &PROFILE,
                  Side::Nothing => continue,
               };
               if LIT.load(Ordering::Acquire) != 0
                  && panel.hooked()
                  && !panel.rendered.load(Ordering::Acquire)
               {
                  crate::modal::force_redraw();
               }
            }
         });
      if let Err(err) = spawned {
         log::warn!("pane frames: no watch thread: {err}");
      }
      sender
   });
   // Full means a wake is already pending, which checks after this frame too.
   let _ = sender.try_send(());
}

/// Shows the frames with pane `lit` lit, or hides them for `None`.
pub fn show(lit: Option<u8>) {
   let lit = lit.unwrap_or(0);
   if LIT.swap(lit, Ordering::AcqRel) != lit {
      crate::modal::force_redraw();
   }
}

/// One frame: its number, its name, and where it lies as distances from the
/// window's edges at 100% zoom (`None` for an edge it does not hold, where
/// its width does).
#[derive(Clone, Copy, Debug, PartialEq)]
struct Frame {
   number: u8,
   name:   &'static str,
   left:   Option<f32>,
   right:  Option<f32>,
   width:  Option<f32>,
}

/// The frames, for a rail and a sidebar (rail, border and channel column)
/// that wide: the servers on the rail, the channels beside it, the members
/// around the `side` panel at the right and the messages between. A
/// collapsed sidebar leaves the channels' frame out, and no side panel the
/// members' frame, the messages then reaching the window's right.
fn frames(rail: f32, sidebar: f32, side: Side) -> Vec<Frame> {
   let members_width = side.width();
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
      right:  Some(members_width),
      width:  None,
   });
   if side != Side::Nothing {
      out.push(Frame {
         number: 4,
         name:   "members",
         left:   None,
         right:  Some(0.0),
         width:  Some(members_width),
      });
   }
   out
}

/// The frame as drawn: [`GAP`] in from its pane's left, right and bottom
/// edges. The top stays, as the label above it needs the room.
fn inset(frame: &Frame) -> Frame {
   Frame {
      left: frame.left.map(|left| left + GAP),
      right: frame.right.map(|right| right + GAP),
      width: frame.width.map(|width| 2.0f32.mul_add(-GAP, width).max(0.0)),
      ..*frame
   }
}

/// A length of `px` at 100% zoom, which follows Discord's zoom.
fn zoomed(px: f32) -> u64 {
   gpui_rems(px / REM)
}

/// About how wide one character of a label is drawn, in a terminal's font
/// (0.6 em).
const LABEL_CHAR: f32 = 9.6;

/// A frame's label, as lazygit writes it: `[1] servers`, or only `[1]` in a
/// frame too narrow for its name (the server rail).
fn label(frame: &Frame) -> String {
   let full = format!("[{}] {}", frame.number, frame.name);
   let room = frame.width.map_or(f32::INFINITY, |width| width - 2.0 * LABEL_LEFT);
   #[expect(clippy::cast_precision_loss, reason = "a label is a few characters")]
   let needed = full.chars().count() as f32 * LABEL_CHAR + 8.0;
   if needed <= room { full } else { format!("[{}]", frame.number) }
}

/// The colors of a frame's border and label, as system24 draws its panels:
/// a faint border with its dimmest text for the label, both in the accent
/// when lit.
fn frame_colors(pal: &SunbirdPalette, lit: bool) -> (Color, Color) {
   if lit {
      (pal.accent, pal.accent)
   } else {
      (pal.border, pal.text_muted.mix(pal.bg_code, LABEL_DIM))
   }
}

fn frame_div(frame: &Frame, lit: bool, bottom: f32) -> Option<RawDiv> {
   let pal = sunbird_palette();
   let (color, text) = frame_colors(&pal, lit);
   let frame = &inset(frame);
   let mut div = gpui::raw_div()?;
   gpui::style_div(&mut div, |s| {
      s.set(s.at.position, POSITION_ABSOLUTE);
      s.length(s.at.inset[0], zoomed(TITLE_BAR + LABEL_LINE / 2.0));
      s.length(s.at.inset[2], gpui_px(bottom + GAP));
      if let Some(left) = frame.left {
         s.length(s.at.inset[3], zoomed(left));
      }
      if let Some(right) = frame.right {
         s.length(s.at.inset[1], zoomed(right));
      }
      if let Some(width) = frame.width {
         s.length(s.at.size[0], zoomed(width));
      }
      s.lengths(&s.at.border_widths, gpui_px(BORDER));
      // GPUI paints a border over the children, so it would strike through
      // the label: the top edge is a child of its own, under the label.
      s.length(s.at.border_widths[0], gpui_px(0.0));
      s.hsla(s.at.border_color, color_to_hsla(color, None));
   });
   let mut top = gpui::raw_div()?;
   gpui::style_div(&mut top, |s| {
      s.set(s.at.position, POSITION_ABSOLUTE);
      s.length(s.at.inset[0], gpui_px(0.0));
      s.length(s.at.inset[1], gpui_px(-BORDER));
      s.length(s.at.inset[3], gpui_px(-BORDER));
      s.length(s.at.size[1], gpui_px(BORDER));
      s.solid_background(color_to_hsla(color, None));
   });
   let div = gpui::push_div(div, top);
   let mut tag = gpui::h_row(0.0, false)?;
   gpui::style_div(&mut tag, |s| {
      s.set(s.at.position, POSITION_ABSOLUTE);
      s.length(s.at.inset[0], gpui_px((BORDER - LABEL_LINE) / 2.0));
      s.length(s.at.inset[3], gpui_px(LABEL_LEFT - BORDER));
      s.pad_xy(4.0, 0.0);
      s.length(s.at.font_size, gpui_px(LABEL_PX));
      s.length(s.at.line_height, gpui_px(LABEL_LINE));
      s.hsla(s.at.text_color, argb_to_hsla(color_to_argb(text)));
      s.solid_background(color_to_hsla(pal.bg_code, None));
      if let Some(field) = s.at.font_weight {
         // `Some(FontWeight(weight))`, laid out as `Some(f32)`.
         s.float(field, LABEL_WEIGHT);
      }
   });
   let mut any = gpui::str_to_any(&label(frame))?;
   if !gpui::push_any(&mut tag, &mut any) {
      return None;
   }
   Some(gpui::push_div(div, tag))
}

/// Which of a pane's edges a part of it holds, so its padding goes there.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Edges {
   top:    bool,
   sides:  bool,
   bottom: bool,
}

const WHOLE: Edges = Edges {
   top:    true,
   sides:  true,
   bottom: true,
};
/// A header row along a pane's top.
const HEADER: Edges = Edges {
   top:    true,
   sides:  true,
   bottom: false,
};
/// A pane's body under its header row.
const BODY: Edges = Edges {
   top:    false,
   sides:  true,
   bottom: true,
};
const SIDES: Edges = Edges {
   top:    false,
   sides:  true,
   bottom: false,
};
const BOTTOM: Edges = Edges {
   top:    false,
   sides:  false,
   bottom: true,
};

/// The ids Discord names the framed panes' parts with, and the edges each
/// holds (read on 2.0.100825 from every id `Div::id` named, and looked at in
/// vimcord-check's screenshots): the server rail, the channel sidebar, the
/// header row over the messages and the panel at the window's right, the
/// messages (a chat, or the Friends page) and that panel (the member list,
/// or a DM's profile), whose list keeps its own height.
const PANE_IDS: [(&[u8], Edges); 10] = [
   (b"rail", WHOLE),
   (b"sidebar-nav", WHOLE),
   (b"channel-header", HEADER),
   (b"friends-header", HEADER),
   (b"chat-pane", BODY),
   (b"friends-main", BODY),
   (b"side-panel-members", SIDES),
   (b"side-panel-dm-profile", SIDES),
   (b"member-list-aside", BOTTOM),
   (b"dm-profile-aside", BOTTOM),
];

/// The edges the part named `id` holds, `None` for no framed pane's.
fn edges(id: &[u8]) -> Option<Edges> {
   PANE_IDS
      .iter()
      .find(|(pane, _)| *pane == id)
      .map(|&(_, edges)| edges)
}

/// How far a framed pane's content keeps in from its edges, at 100% zoom: a
/// [`GAP`] and a [`BORDER`] at the sides, and at the top the label's line
/// and the border under it, as the label hangs half its line above the
/// frame's top edge. The bottom takes the status bar too, in px as the
/// frame's own bottom is.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Padding {
   top:    f32,
   side:   f32,
   bottom: f32,
}

fn padding(bar: f32) -> Padding {
   Padding {
      top:    LABEL_LINE + BORDER,
      side:   GAP + BORDER,
      bottom: bar + GAP + BORDER,
   }
}

/// How far a part holding `edges` keeps in from the window's right, at 100%
/// zoom, with `side` shown there. A header row runs over the messages and
/// that side panel both, its icons at the row's right ending near the
/// boundary of their frames, where a border cut them: so it keeps off the
/// whole panel too, and the row lies inside the messages' frame.
fn right_padding(edges: Edges, pad: &Padding, side: Side) -> f32 {
   if edges == HEADER { pad.side + side.width() } else { pad.side }
}

/// Pads a pane `Div::id` just named with `id` in by its frame, while the
/// frames are shown, so the pane's content sits inside the frame. From the
/// `Div::id` hook ([`crate::composer`]); `div` holds the div it returned.
pub fn named(id: &[u8], div: *mut RawDiv) {
   if LIT.load(Ordering::Acquire) == 0 {
      return;
   }
   let Some(edges) = edges(id) else {
      return;
   };
   let pad = padding(crate::status_bar::height());
   // SAFETY: `div` holds the live div `Div::id` just returned, which nothing
   // else touches until the hook returns it.
   let div = unsafe { &mut *div };
   gpui::style_div(div, |s| {
      let [top, right, bottom, left] = s.at.padding;
      if edges.top {
         s.length(top, zoomed(pad.top));
      }
      if edges.sides {
         s.length(left, zoomed(pad.side));
         s.length(right, zoomed(right_padding(edges, &pad, Side::from_u8(DRAWN.load(Ordering::Acquire)))));
      }
      if edges.bottom {
         s.length(bottom, gpui_px(pad.bottom));
      }
   });
}

/// The frames, or `None` while no plugin holds them or the sidebar was not
/// laid out yet. No press listener: clicks reach the panes under them.
pub fn build() -> Option<RawDiv> {
   let lit = LIT.load(Ordering::Acquire);
   if lit == 0 {
      return None;
   }
   let (rail, sidebar) = crate::sidebar::laid_out()?;
   let side = side_shown();
   DRAWN.store(side as u8, Ordering::Release);
   if side != Side::Nothing {
      watch_hidden();
   }
   let bottom = crate::status_bar::height();
   let mut layer = gpui::raw_div()?;
   gpui::style_div(&mut layer, |s| {
      s.set(s.at.position, POSITION_ABSOLUTE);
      s.lengths(&s.at.inset, gpui_px(0.0));
   });
   for frame in frames(rail, sidebar, side) {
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
      let shown = frames(75.0, 377.0, Side::Members);
      let numbers = shown.iter().map(|frame| frame.number).collect::<Vec<_>>();
      assert_eq!(numbers, vec![1, 2, 3, 4]);
      assert_eq!(shown[0].width, Some(75.0));
      assert_eq!((shown[1].left, shown[1].width), (Some(75.0), Some(302.0)));
      assert_eq!((shown[2].left, shown[2].right), (Some(377.0), Some(MEMBERS_WIDTH)));
      assert_eq!((shown[3].right, shown[3].width), (Some(0.0), Some(MEMBERS_WIDTH)));
   }

   #[test]
   fn the_members_frame_sits_on_the_member_list_left_border() {
      // Measured at a 1280 px window (1276 px inside sway's borders): the
      // member list's border is the window's x 1011, 265 px from its right.
      let window = 1276.0;
      let shown = frames(75.0, 377.0, Side::Members);
      let members = shown[3];
      assert_eq!(window - members.right.unwrap() - members.width.unwrap(), 1011.0);
   }

   #[test]
   fn a_dm_profile_has_the_members_frame_at_its_width() {
      let shown = frames(75.0, 377.0, Side::Profile);
      assert_eq!(shown.len(), 4);
      assert_eq!(shown[2].right, Some(PROFILE_WIDTH));
      assert_eq!((shown[3].right, shown[3].width), (Some(0.0), Some(PROFILE_WIDTH)));
   }

   #[test]
   fn a_hidden_member_list_has_no_members_frame() {
      let shown = frames(75.0, 377.0, Side::Nothing);
      let numbers = shown.iter().map(|frame| frame.number).collect::<Vec<_>>();
      assert_eq!(numbers, vec![1, 2, 3]);
      // The messages reach the window's right.
      assert_eq!((shown[2].left, shown[2].right), (Some(377.0), Some(0.0)));
   }

   #[test]
   fn a_collapsed_sidebar_has_no_channels_frame() {
      let shown = frames(75.0, 75.0, Side::Members);
      let numbers = shown.iter().map(|frame| frame.number).collect::<Vec<_>>();
      assert_eq!(numbers, vec![1, 3, 4]);
      assert_eq!(shown[1].left, Some(75.0));
   }

   #[test]
   fn edges_are_rems_of_their_size_at_full_zoom() {
      // 32 px is 2rem, so the title bar's 35 px at 110% zoom moves the top.
      assert_eq!(zoomed(TITLE_BAR), gpui_rems(2.0));
      assert_eq!(zoomed(MEMBERS_WIDTH), gpui_rems(16.5625));
   }

   #[test]
   fn labels_carry_the_pane_key() {
      let shown = frames(75.0, 377.0, Side::Members);
      let labels = shown.iter().map(|frame| label(&inset(frame))).collect::<Vec<_>>();
      // The rail is too narrow for its name.
      assert_eq!(labels, ["[1]", "[2] channels", "[3] messages", "[4] members"]);
      let wide = frames(200.0, 500.0, Side::Members);
      assert_eq!(label(&inset(&wide[0])), "[1] servers");
   }

   #[test]
   fn neighbouring_frames_stand_a_gap_apart() {
      let shown = frames(75.0, 377.0, Side::Members).iter().map(inset).collect::<Vec<_>>();
      // The rail's frame keeps off the window's left, and its right edge is
      // two gaps short of the channels' left.
      assert_eq!(shown[0].left, Some(GAP));
      let rail_right = shown[0].left.unwrap() + shown[0].width.unwrap();
      assert_eq!(shown[1].left.unwrap() - rail_right, 2.0 * GAP);
      // The messages' right edge and the members' left edge, from the right.
      let members_left = shown[3].right.unwrap() + shown[3].width.unwrap();
      assert_eq!(shown[2].right.unwrap() - members_left, 2.0 * GAP);
      assert_eq!(shown[3].right, Some(GAP));
   }

   /// A box in window px: left, top, right and bottom edges.
   #[derive(Debug)]
   struct Rect {
      left:   f32,
      top:    f32,
      right:  f32,
      bottom: f32,
   }

   /// Where `frame`'s left and right edges land in a window `window` px wide
   /// at `zoom`, from the edges and width it holds.
   fn across(frame: &Frame, zoom: f32, window: f32) -> (f32, f32) {
      let width = frame.width.map(|width| width * zoom);
      let from_right = |right: f32| right.mul_add(-zoom, window);
      match (frame.left, frame.right) {
         (Some(left), Some(right)) => (left * zoom, from_right(right)),
         (Some(left), None) => (left * zoom, left.mul_add(zoom, width.unwrap())),
         (None, Some(right)) => (from_right(right) - width.unwrap(), from_right(right)),
         (None, None) => unreachable!("a frame holds an edge"),
      }
   }

   /// What lies inside `frame`'s border and under its label, as
   /// [`frame_div`] draws it.
   fn inner_box(frame: &Frame, zoom: f32, window: (f32, f32), bar: f32) -> Rect {
      let (left, right) = across(&inset(frame), zoom, window.0);
      let top = (TITLE_BAR + LABEL_LINE / 2.0) * zoom;
      let label_bottom = top + (BORDER - LABEL_LINE) / 2.0 + LABEL_LINE;
      Rect {
         left:   left + BORDER,
         top:    label_bottom.max(top + BORDER),
         right:  right - BORDER,
         bottom: window.1 - (bar + GAP) - BORDER,
      }
   }

   /// The pane's content box: the pane, from under the title bar to the
   /// window's bottom, less [`padding`].
   fn content_box(frame: &Frame, zoom: f32, window: (f32, f32), bar: f32) -> Rect {
      let (left, right) = across(frame, zoom, window.0);
      let pad = padding(bar);
      Rect {
         left:   pad.side.mul_add(zoom, left),
         top:    (TITLE_BAR + pad.top) * zoom,
         right:  pad.side.mul_add(-zoom, right),
         bottom: window.1 - pad.bottom,
      }
   }

   #[test]
   fn each_pane_content_lies_inside_its_frame() {
      let window = (1276.0, 770.0);
      for zoom in [1.0, 1.1] {
         for bar in [0.0, 20.0] {
            for side in [Side::Members, Side::Profile, Side::Nothing] {
               // Edges at 100% zoom, which the frames and padding scale.
               for frame in frames(73.0, 377.0, side) {
                  let inner = inner_box(&frame, zoom, window, bar);
                  let content = content_box(&frame, zoom, window, bar);
                  let inside = content.left >= inner.left
                     && content.top >= inner.top
                     && content.right <= inner.right
                     && content.bottom <= inner.bottom;
                  assert!(
                     inside,
                     "[{}] at {zoom}: {content:?} not inside {inner:?}",
                     frame.number
                  );
               }
            }
         }
      }
   }

   #[test]
   fn the_header_row_lies_inside_the_messages_frame() {
      // The header row runs from the messages' left to the window's right,
      // over the side panel too, so its icons at its right must keep off
      // the members' frame and the messages' right border.
      let window = (1276.0, 770.0);
      for zoom in [1.0, 1.1] {
         for side in [Side::Members, Side::Profile, Side::Nothing] {
            let shown = frames(73.0, 377.0, side);
            let messages = shown.iter().find(|frame| frame.number == 3).unwrap();
            let inner = inner_box(messages, zoom, window, 0.0);
            let pad = padding(0.0);
            let row_right = right_padding(HEADER, &pad, side).mul_add(-zoom, window.0);
            assert!(
               row_right <= inner.right,
               "{side:?} at {zoom}: the header row's right {row_right} past {}",
               inner.right
            );
            // It still reaches the messages frame's right, but for its padding.
            assert!(inner.right - row_right <= pad.side * zoom, "{side:?} at {zoom}");
            // The other parts keep in by the frame alone.
            assert_eq!(right_padding(BODY, &pad, side), pad.side);
         }
      }
   }

   #[test]
   fn the_rail_icons_fit_its_padded_width() {
      // The rail is 72 px and its 1 px border at 100% zoom, its icons 48 px.
      let inner = 2.0f32.mul_add(-padding(0.0).side, 73.0);
      assert!(inner >= 48.0, "{inner}");
   }

   #[test]
   fn only_the_panes_are_padded() {
      assert_eq!(edges(b"rail"), Some(WHOLE));
      assert_eq!(edges(b"chat-pane"), Some(BODY));
      assert_eq!(edges(b"chat-messages"), None);
      assert_eq!(edges(b"rail-nav"), None);
      // Each pane's edges are padded once: its parts hold different ones.
      for (header, body) in [
         ("channel-header", "chat-pane"),
         ("friends-header", "friends-main"),
      ] {
         let (header, body) = (edges(header.as_bytes()).unwrap(), edges(body.as_bytes()).unwrap());
         assert!(header.top && !body.top && body.bottom && !header.bottom);
      }
      for (outer, list) in [
         ("side-panel-members", "member-list-aside"),
         ("side-panel-dm-profile", "dm-profile-aside"),
      ] {
         let (outer, list) = (edges(outer.as_bytes()).unwrap(), edges(list.as_bytes()).unwrap());
         assert!(outer.sides && !list.sides && list.bottom && !outer.bottom);
      }
   }

   #[test]
   fn an_unlit_frame_is_faint_and_a_lit_one_takes_the_accent() {
      let pal = SunbirdPalette::default();
      assert_eq!(frame_colors(&pal, true), (pal.accent, pal.accent));
      let (border, text) = frame_colors(&pal, false);
      assert_eq!(border, pal.border);
      // The label is dimmer than the muted text, toward the background.
      assert!(text.to_hsla().l < pal.text_muted.to_hsla().l);
      assert!(text.to_hsla().l > pal.bg_code.to_hsla().l);
   }
}
