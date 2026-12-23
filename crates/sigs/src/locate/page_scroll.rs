//! The page scroll of `mana-gpui`'s virtual lists and the Reduced Motion
//! reads of its callers, for `no-page-glide`, which makes Page Up and Page
//! Down jump in place of a glide.
//!
//! Page Up and Page Down in the message list (Phoenix's `SCROLL_UP` and
//! `SCROLL_DOWN`, the `nav::ScrollChatUp` and `nav::ScrollChatDown` actions)
//! and in the other virtual lists end in one function, `(&list, &handle,
//! animate: bool, &mut Window, &mut App, direction: f64) -> f64`. It moves the
//! target 0.9 viewports (an `f32` 0.9, widened) in `direction` and clamps it.
//! With `animate` it starts a glide of about 450 ms toward it, else it sets
//! the offset at once. Each caller asks Reduced Motion (`(&App) -> bool`) just
//! before and passes its opposite as `animate`.
//!
//! The chat pane's caller uses Reduced Motion's answer for more than
//! `animate`: with it off it records the list's position as pending scroll
//! state, with it on it settles the list after the page. So the tweak answers
//! true at each caller's Reduced Motion call, and the callers take Discord's
//! own Reduced Motion path whole, not a jump with glide-time bookkeeping.
//!
//! The page scroll is the one small function that loads that 0.9: the other
//! two loaders on the Linux build of 2026-11-23 run past 1000 bytes. Linux
//! only: the `f64` comes after five integer arguments, which the System V and
//! Windows conventions place differently, and only the Linux build has been read.

use phoenix_hook::image::Format;

use crate::{
   Found,
   index::{
      Func,
      Index,
      Op,
      Reg,
   },
   locate::LINUX_ONLY,
};

/// The share of the viewport a page scrolls, as the function loads it.
pub const PAGE: f64 = 0.9_f32 as f64;

/// The share of the viewport a page scrolls, as the Linux development build
/// 2.0.100825's [`page_target`] loads it.
const PAGE_F64: f64 = 0.9;

/// A [`page_target`] is one sum and a clamp (37 bytes on 2.0.100825).
const TARGET_BYTES: usize = 0x40;

/// The page scroll reads the list's offset and viewport through functions of
/// this file, which [`page_target`]'s other callers do not.
const VIRTUAL_LIST_STATE: &str = "virtual_list/state.rs";

/// The page scroll is a few hundred bytes (298 on the 2026-11-23 build).
const MOST_BYTES: usize = 0x200;

/// How far ahead of the page scroll call a caller asks Reduced Motion (0x6a
/// bytes in the chat pane on the 2026-11-23 build, 0x227 on the Linux build
/// 2.0.101652, less in the others).
const ASK_REACH: usize = 0x300;

/// A caller this small is a stub jumping on to the page scroll (6 bytes on
/// the 2026-12-02 build), not a caller asking Reduced Motion.
const STUB_BYTES: usize = 0x10;

#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct PageScroll {
   /// The page scroll function.
   pub func:           usize,
   /// Reduced Motion's check, `(&App) -> bool`.
   pub reduced_motion: usize,
   /// In each caller of the page scroll, the call to [`Self::reduced_motion`]
   /// whose answer becomes `animate`, in address order.
   pub asks:           Vec<usize>,
   /// The list's bounds reader the page scroll calls first, `(&mut
   /// Bounds<Pixels>, &handle)`: the list's visible area in the window,
   /// `x`, `y`, `width`, `height` as `f32`s, the height being the viewport a
   /// page is 0.9 of. `None` where the first call is not such a small read.
   pub bounds:         Option<usize>,
}

/// A bounds reader is a borrow check and one 16-byte copy (47 bytes on
/// 2.0.100825).
const BOUNDS_BYTES: usize = 0x40;

pub fn page_scroll(ix: &Index<'_>) -> Found<PageScroll> {
   if ix.image.format != Format::Elf {
      return Err(LINUX_ONLY.to_owned());
   }
   let func = func(ix)?;
   let mut sites = callers(ix, func);
   sites.sort_unstable();
   sites.dedup();
   if sites.is_empty() {
      return Err("the page scroll has no callers".to_owned());
   }
   // Each caller's calls in the reach before its page scroll call.
   let mut before = Vec::with_capacity(sites.len());
   for &site in &sites {
      let caller = ix
         .function(site)
         .ok_or_else(|| format!("no function around page scroll call {site:#x}"))?;
      let calls = caller
         .calls_at()
         .into_iter()
         .filter(|&(at, _)| at < site && site - at <= ASK_REACH)
         .collect::<Vec<_>>();
      before.push(calls);
   }
   // Reduced Motion is the one callee every caller calls there.
   let mut shared = before
      .first()
      .map(|calls| calls.iter().map(|&(_, callee)| callee).collect::<Vec<_>>())
      .unwrap_or_default();
   shared.retain(|callee| before.iter().all(|calls| calls.iter().any(|(_, c)| c == callee)));
   shared.sort_unstable();
   shared.dedup();
   let reduced_motion = crate::one("Reduced Motion check before every page scroll", &shared)?;
   let asks = before
      .iter()
      .zip(&sites)
      .map(|(calls, site)| {
         // The last ask before the page scroll is the one it passes on.
         calls
            .iter()
            .rev()
            .find(|&&(_, callee)| callee == reduced_motion)
            .map(|&(at, _)| at)
            .ok_or_else(|| format!("no Reduced Motion call before page scroll call {site:#x}"))
      })
      .collect::<Found<Vec<_>>>()?;
   Ok(PageScroll {
      func,
      reduced_motion,
      asks,
      bounds: bounds(ix, func),
   })
}

/// The page scroll's first call, when it is a small leaf: the read of the
/// list's bounds, whose height the page target scales.
fn bounds(ix: &Index<'_>, func: usize) -> Option<usize> {
   let (_, callee) = ix.function(func)?.calls_at().into_iter().min_by_key(|&(at, _)| at)?;
   ix.function(callee)
      .filter(|reader| reader.size() <= BOUNDS_BYTES && reader.start == callee)
      .map(|_| callee)
}

/// The calls to the page scroll, with each stub that only jumps on to it
/// (`jmp [rip + slot]`, 6 bytes) replaced by the calls to that stub: the
/// Linux build of 2026-12-02 reaches it through one from four of its five
/// callers, and the Reduced Motion ask sits in those callers.
fn callers(ix: &Index<'_>, func: usize) -> Vec<usize> {
   ix.call_sites(func)
      .into_iter()
      .flat_map(|site| {
         let stub = ix
            .function(site)
            .is_some_and(|stub| stub.start == site && stub.size() <= STUB_BYTES);
         if stub { ix.call_sites(site) } else { vec![site] }
      })
      .collect()
}

/// The page scroll: the one small loader of [`PAGE`], or caller of a
/// [`page_target`], that keeps its `animate` argument for after its calls and
/// reads the virtual list's state.
fn func(ix: &Index<'_>) -> Found<usize> {
   let animate = ix.isa.arg(2).ok_or("no third argument register")?;
   let state = ix
      .source(VIRTUAL_LIST_STATE)
      .iter()
      .map(|func| func.start)
      .collect::<Vec<_>>();
   let mut found = ix
      .text(&PAGE.to_le_bytes())
      .into_iter()
      .flat_map(|at| ix.loaders(at..at + 8).iter().copied().collect::<Vec<_>>())
      .chain(page_target(ix).iter().flat_map(|helper| helper.callers().into_iter()))
      .filter(|func| func.size() < MOST_BYTES)
      .filter(|func| func.calls().iter().any(|callee| state.binary_search(callee).is_ok()))
      .filter(|func| keeps_animate(func, animate))
      .map(|func| func.start)
      .collect::<Vec<_>>();
   found.sort_unstable();
   found.dedup();
   crate::one("virtual list page scroll", &found)
}

/// Whether `func` saves its third argument in its first steps and later tests
/// the register it saved it to: the page scroll's branch on `animate`. On the
/// Linux build 2.0.101652 another small page target caller takes a handle
/// third and `animate` fourth, and saves the handle without testing it.
fn keeps_animate(func: &Func<'_>, animate: Reg) -> bool {
   let steps = func.steps();
   steps
      .iter()
      .take(16)
      .filter_map(|step| match step.op {
         Op::Move { dst, src } if src == animate => Some(dst),
         _ => None,
      })
      .any(|kept| steps.iter().any(|step| matches!(step.op, Op::Test { lhs, .. } if lhs == kept)))
}

/// The helpers that work out a page's target, `(offset, viewport, max,
/// direction) -> f64`: `offset + viewport * direction * 0.9`, clamped to
/// `0..=max`. The Linux development build 2.0.100825 moves that sum out of the
/// page scroll into one (37 bytes) and multiplies by an `f64` 0.9, not by a
/// widened `f32`. Each is a leaf no bigger than [`TARGET_BYTES`] loading
/// [`PAGE_F64`].
fn page_target<'ix>(ix: &'ix Index<'_>) -> Vec<Func<'ix>> {
   let mut helpers = ix
      .text(&PAGE_F64.to_le_bytes())
      .into_iter()
      .flat_map(|at| ix.loaders(at..at + 8).into_iter().collect::<Vec<_>>())
      .filter(|func| func.size() <= TARGET_BYTES && func.calls().is_empty())
      .collect::<Vec<_>>();
   helpers.sort_unstable_by_key(|func| func.start);
   helpers.dedup_by_key(|func| func.start);
   helpers
}
