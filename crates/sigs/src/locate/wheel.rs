//! The mouse wheel's distance per line in the message list and the DM list,
//! which `wheel-line-height` makes GPUI's own line height.
//!
//! GPUI's scrolling boxes, like Settings, turn a wheel's lines into pixels
//! with `Window::line_height()`, the root text style's line height in pixels,
//! so they follow Discord's zoom. The message list (`mana-gpui`'s
//! `virtual_list`) and the DM list (its `wheel_glide`) use a fixed 53/3 px per
//! line instead, Chromium's 53 px per
//! notch on Linux, where GPUI reports a notch as 3 lines. They glide when the
//! lines are whole notches (a multiple of 3). Otherwise the list scrolls a
//! fixed `step` px per line at once and the glide leaves the event to GPUI.
//!
//! Both handlers take `(self, &ScrollWheelEvent, phase, &mut Window, &mut
//! App)` and load the 53/3 from one `f64` constant no other code reads.

use phoenix_hook::image::Format;

use crate::{
   Found,
   index::{
      Index,
      Isa,
      Native,
      Op,
      Reg,
      Step,
   },
};

/// Why a build other than Linux reports no wheel handlers: other platforms
/// take another branch of the handlers, with other distances.
pub const LINUX_ONLY: &str = "Linux only";

/// What the handlers scroll per line of a whole notch.
pub const PER_LINE: f64 = 53.0 / 3.0;

#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Wheel {
   /// The message list's handler.
   pub list:        usize,
   /// `wheel_glide`'s handler, the DM list's, when this build has it.
   pub glide:       Option<usize>,
   /// The `f64` [`PER_LINE`] both handlers load.
   pub per_line:    usize,
   /// The list's px per line for lines that are not whole notches, which it
   /// scrolls at once (20 on build 459899112).
   pub step:        Option<f64>,
   /// `Window::line_height(&Window) -> f32`.
   pub line_height: usize,
}

pub fn wheel(ix: &Index<'_>) -> Found<Wheel> {
   if ix.image.format != Format::Elf {
      return Err(LINUX_ONLY.to_owned());
   }
   let mut constants = ix
      .text(&PER_LINE.to_le_bytes())
      .into_iter()
      .filter(|&at| !ix.loaders(at..at + 8).is_empty())
      .collect::<Vec<_>>();
   constants.sort_unstable();
   constants.dedup();
   let per_line = crate::one("53/3 px per wheel line", &constants)?;
   let loaders = || ix.loaders(per_line..per_line + 8);
   let list = loaders()
      .and(&ix.source("virtual_list/scroll.rs"))
      .one("message list wheel handler")?;
   let glide = loaders()
      .and(&ix.source("components/wheel_glide.rs"))
      .one("wheel glide handler")
      .ok()
      .map(|func| func.start);
   let steps = list.steps();
   let f32_at = |at: usize| {
      ix.image
         .read(at, 4)
         .and_then(|bytes| bytes.try_into().ok())
         .map(f32::from_le_bytes)
   };
   let f64_at = |at: usize| {
      ix.image
         .read(at, 8)
         .and_then(|bytes| bytes.try_into().ok())
         .map(f64::from_le_bytes)
   };
   // The notch test divides the lines by 3.0 and rounds them.
   let loads_three =
      |op| matches!(op, Op::Global { target, store: false } if f32_at(target) == Some(3.0));
   let round = steps
      .iter()
      .position(|step| loads_three(step.op))
      .and_then(|at| {
         steps[at..].iter().find_map(|step| {
            match step.op {
               Op::Call(callee) => Some(callee),
               _ => None,
            }
         })
      })
      .ok_or("the wheel handler's notch test did not decode")?;
   // The list multiplies other lines by `-step`, its one negative constant.
   let mut negative = steps
      .iter()
      .filter_map(|step| {
         match step.op {
            Op::Global {
               target,
               store: false,
            } => f64_at(target),
            _ => None,
         }
      })
      .filter(|&value| value < -1.0 && value > -100.0 && value.fract() == 0.0)
      .collect::<Vec<_>>();
   negative.dedup();
   let step = match negative.as_slice() {
      [value] => Some(-value),
      _ => None,
   };
   Ok(Wheel {
      list: list.start,
      glide,
      per_line,
      step,
      line_height: line_height(ix, round)?,
   })
}

/// `Window::dispatch_event(&mut Window, &PlatformInput, &mut App) ->
/// DispatchEventResult`, as `(window, event, app)`, GPUI's window-level input
/// dispatch.
///
/// Given a `PlatformInput::ScrollWheel` it hit-tests the event's position and
/// runs the handlers with their own live `self`, as for a real wheel. It is
/// the one function of `window.rs` that reads the
/// `PlatformInput` tag in its first few instructions and then switches over
/// its 15 variants (`cmp tag, 14`). Apart from [`wheel`], as builds without
/// the 53/3 handlers (1123's) still have it.
pub fn dispatch(ix: &Index<'_>) -> Found<usize> {
   if ix.image.format != Format::Elf {
      return Err(LINUX_ONLY.to_owned());
   }
   let event = ix.isa.arg(1).ok_or("no argument register 1")?;
   ix.source("gpui-pre/src/window.rs")
      .filter(|func| {
         func.size() > 4096
            && tag_load(&func.head(24), event).is_some()
            && func
               .steps()
               .iter()
               .any(|step| matches!(step.op, Op::Cmp { value: 14, .. }))
      })
      .one("window input dispatch")
      .map(|func| func.start)
}

/// Where `head` first loads the input's tag, a `u32` at the start of what the
/// argument register `event` points to, and the register it loads it into.
/// Discord 2.0.101321 copies the pointer to another register first.
fn tag_load(head: &[Step], event: Reg) -> Option<(usize, Reg)> {
   let mut pointers = vec![event];
   for (at, step) in head.iter().enumerate() {
      match step.op {
         Op::Load {
            reg,
            base,
            offset: 0,
            size: 4,
         } if pointers.contains(&base) => return Some((at, reg)),
         op => follow_copies(&mut pointers, op),
      }
   }
   None
}

/// Keeps `copies`, the registers that hold one value, up to date past `op`:
/// a move from one adds a register, and any other write drops one.
fn follow_copies(copies: &mut Vec<Reg>, op: Op) {
   match op {
      Op::Move { dst, src } if copies.contains(&src) => copies.push(dst),
      Op::Move { dst: reg, .. }
      | Op::Load { reg, .. }
      | Op::LoadIndexed { reg, .. }
      | Op::Addr { reg, .. }
      | Op::Offset { reg, .. }
      | Op::Imm { reg, .. } => copies.retain(|&copy| copy != reg),
      _ => {},
   }
}

/// The names [`scroll_tag`] takes for `PlatformInput::ScrollWheel`'s.
const SCROLL_NAMES: [&[u8]; 2] = [b"scroll", b"scroll_wheel"];

/// The most variants [`scroll_tag`] reads names for.
const MOST_VARIANTS: usize = 32;

/// The instructions at the dispatch's start [`scroll_tag`] reads: 2.0.101321
/// loads the names' tables at the 36th and 38th.
const HEAD_STEPS: usize = 44;

/// `PlatformInput::ScrollWheel`'s tag, the `u32` at the input's start, which
/// [`dispatch`] (at `dispatch`) switches on, so a wheel input can be built
/// with no real one to copy.
///
/// The tag is a niche, so it differs per build. The dispatch's head turns it
/// into the variant's index (`sub tag, first`, with the field-holding
/// variant's index taken below `first`) and looks the variant's name up in
/// two tables, its lengths (bytes) and its pointers: `key_down`, `key_up`,
/// ... `scroll` ... (build 459899112: `first` 7, `scroll` 8th, tag `0xf`).
/// The tag is `first` plus `scroll`'s index. 2.0.101321 switches on the index
/// through a jump table before it looks the name up, so the tables are the
/// one pair of neighbouring addresses that names a scroll.
pub fn scroll_tag(ix: &Index<'_>, dispatch: usize) -> Found<u32> {
   if ix.image.format != Format::Elf {
      return Err(LINUX_ONLY.to_owned());
   }
   if !matches!(ix.isa, Isa::X86_64 { .. }) {
      return Err("x86-64 only".to_owned());
   }
   let event = ix.isa.arg(1).ok_or("no argument register 1")?;
   let func = ix
      .function(dispatch)
      .ok_or("the window input dispatch is no function")?;
   let head = func.head(HEAD_STEPS);
   let (load, tag) = tag_load(&head, event).ok_or("the dispatch reads no input tag")?;
   let rest = &head[load + 1..];
   let mut tags = vec![tag];
   let first = rest
      .iter()
      .take(4)
      .find_map(|step| {
         let first = tags.iter().find_map(|&tag| sub_from(ix, step, tag));
         follow_copies(&mut tags, step.op);
         first
      })
      .ok_or("the dispatch takes no first niche from the input tag")?;
   let addresses = rest
      .iter()
      .filter_map(|step| {
         match step.op {
            Op::Addr { target, .. } => Some(target),
            _ => None,
         }
      })
      .collect::<Vec<_>>();
   if addresses.len() < 2 {
      return Err("the dispatch looks up no variant names".to_owned());
   }
   let name = |lengths: usize, pointers: usize, index: usize| {
      let len = *ix.image.read(lengths + index, 1)?.first()?;
      let at = ix.image.read_usize(pointers + index * 8)?;
      ix.image.read(at, usize::from(len))
   };
   let mut found = addresses
      .windows(2)
      .flat_map(|pair| (0..MOST_VARIANTS).map(|index| (pair[0], pair[1], index)))
      .filter(|&(lengths, pointers, index)| {
         name(lengths, pointers, index).is_some_and(|name| SCROLL_NAMES.contains(&name))
      })
      .map(|(_, _, index)| index)
      .collect::<Vec<_>>();
   // The same tables loaded twice name the one scroll twice.
   found.sort_unstable();
   found.dedup();
   let index = crate::one("the scroll input's name", &found)?;
   u32::try_from(index)
      .ok()
      .and_then(|index| first.checked_add(index))
      .ok_or_else(|| "the scroll input's tag overflows".to_owned())
}

/// `first` from `sub tag, first` in `step`.
fn sub_from(ix: &Index<'_>, step: &Step, tag: Reg) -> Option<u32> {
   if !matches!(step.native, Native::X86(iced_x86::Mnemonic::Sub)) {
      return None;
   }
   let code = ix.image.read(step.at, usize::from(step.len))?;
   let insn =
      iced_x86::Decoder::with_ip(64, code, step.at as u64, iced_x86::DecoderOptions::NONE).decode();
   let reg = insn.op0_register().full_register();
   let immediate = matches!(
      insn.op1_kind(),
      iced_x86::OpKind::Immediate8to32 | iced_x86::OpKind::Immediate32 | iced_x86::OpKind::Immediate8
   );
   (insn.op0_kind() == iced_x86::OpKind::Register
      && reg.is_gpr64()
      && usize::from(tag) == reg.number()
      && immediate)
      .then(|| u32::try_from(insn.immediate(1)).ok())
      .flatten()
}

/// `Window::line_height`: it reads the rem size off a `SmallVec` of overrides
/// (`cmp len, 9` for its eight inline slots) and tail calls `round` on
/// `TextStyle::line_height_in_pixels`.
fn line_height(ix: &Index<'_>, round: usize) -> Found<usize> {
   let mut found = ix
      .call_sites(round)
      .into_iter()
      .filter_map(|site| ix.function(site))
      .filter(|func| {
         let steps = func.steps();
         steps.iter().any(|step| step.op == Op::Jump(round))
            && steps
               .iter()
               .any(|step| matches!(step.op, Op::Cmp { value: 9, .. }))
      })
      .map(|func| func.start)
      .collect::<Vec<_>>();
   found.sort_unstable();
   found.dedup();
   crate::one("Window::line_height", &found)
}

#[cfg(test)]
#[path = "wheel_tests.rs"]
mod tests;
