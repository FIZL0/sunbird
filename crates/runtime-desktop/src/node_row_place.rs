//! Where the message cursor's row is drawn on builds that draw chat rows
//! without `MessageRow::render` (Linux 2.0.100825,
//! [`crate::message_cursor::highlights`]), for `ui.align-message`.
//!
//! Such rows are never wrapped, so [`crate::row_place`] gets no div from
//! [`crate::message_cursor`]. Instead the body builder's detour adds a keyed
//! component to the row's node, the way [`crate::favorite_media`] adds a
//! poster's star, and the component draws an empty div laid over the whole
//! row: absolute, so the row's own layout and spacing are left as they were.
//! That div tracks [`crate::row_place`]'s handle.

use std::ffi::c_void;

use phoenix_sigs::locate::favorite_media::POSTER_ELEMENT_CAP;

use crate::gpui::{
   self,
   RawAnyElement,
   RcFnVtbl,
   Scratch,
};

type ComponentFn = unsafe extern "C" fn(
   *mut u8,
   *const u8,
   usize,
   *mut gpui::RcInner,
   *const RcFnVtbl,
   usize,
) -> *mut u8;
type PushFn = unsafe extern "C" fn(usize, *mut u8) -> usize;

const POSITION_ABSOLUTE: u8 = 1;

/// `Rc<dyn Fn(&mut Window, &mut App) -> AnyElement>`'s vtable for a closure
/// over the row's message id.
static PLACE_VTABLE: RcFnVtbl = RcFnVtbl::for_u64(call_place as *const c_void);
/// The same for a div that only listens for double clicks.
static OVER_VTABLE: RcFnVtbl = RcFnVtbl::for_u64(call_over as *const c_void);

/// Whether rows' nodes can take the component.
pub fn ready() -> bool {
   crate::row_place::found() && can_add()
}

/// Whether rows' nodes can take the component, which then lays a div over
/// the row: for double clicks too, which need no row place
/// ([`crate::double_click::listen`]).
pub fn can_add() -> bool {
   gpui::located() && crate::favorite_media::poster().is_some_and(|poster| poster.element_size > 0)
}

/// Adds the component that lays a div over message `message`'s row to
/// `node`, the row's node from the body builder, and returns the node to
/// hand on. `node` itself when the component cannot be added. With `place`
/// the div notes where the row is drawn (the cursor's row alone: one handle
/// serves one row), and while a plugin asks for double clicks it listens
/// for them.
///
/// # Safety
///
/// `node` is the node the body builder just returned, owned by its caller.
pub unsafe fn add(node: usize, message: u64, place: bool) -> usize {
   if node == 0 || message == 0 || !can_add() {
      return node;
   }
   let Some(poster) = crate::favorite_media::poster() else {
      return node;
   };
   let Some(rc) = gpui::alloc_rc_u64(message) else {
      return node;
   };
   let (vtable, kind) = if place {
      (&PLACE_VTABLE, "place")
   } else {
      (&OVER_VTABLE, "over")
   };
   // A keyed component made before a plugin asked for double clicks is
   // never taken for one that listens.
   let listens = if crate::double_click::active() { "-clicks" } else { "" };
   let key = format!("sunbird-row-{kind}{listens}-{message}");
   let mut element = Scratch::<POSTER_ELEMENT_CAP>::zeroed();
   // SAFETY: the poster locator checked these three calls: a fresh node, the
   // keyed component taking the Rc (Discord frees it) and that node as its
   // fallback, written into `element` (at most POSTER_ELEMENT_CAP bytes), and
   // the push moving the component into a node and returning it.
   unsafe {
      let fallback =
         std::mem::transmute::<usize, unsafe extern "C" fn() -> usize>(poster.node_new)();
      std::mem::transmute::<usize, ComponentFn>(poster.component)(
         element.as_mut_ptr(),
         key.as_ptr(),
         key.len(),
         rc,
         vtable,
         fallback,
      );
      std::mem::transmute::<usize, PushFn>(poster.push)(node, element.as_mut_ptr())
   }
}

/// `Fn::call(&self, (&mut Window, &mut App)) -> AnyElement`: an empty div
/// over the whole row that tracks the row place handle.
unsafe extern "C" fn call_place(
   out: *mut RawAnyElement,
   data: *const u64,
   _window: usize,
   _app: usize,
) -> *mut RawAnyElement {
   // SAFETY: the caller's.
   unsafe { over_row(out, data, true) }
}

/// [`call_place`] for a row that is not the cursor's: the div only listens.
unsafe extern "C" fn call_over(
   out: *mut RawAnyElement,
   data: *const u64,
   _window: usize,
   _app: usize,
) -> *mut RawAnyElement {
   // SAFETY: the caller's.
   unsafe { over_row(out, data, false) }
}

/// The empty div over the whole row, tracking the row place handle with
/// `place`, and listening for double clicks while a plugin asks for them.
///
/// # Safety
///
/// `out` is Discord's `AnyElement` return slot, and `data` the component's
/// `Rc` holding the message id.
unsafe fn over_row(out: *mut RawAnyElement, data: *const u64, place: bool) -> *mut RawAnyElement {
   // SAFETY: the Rc holds the message id until its drop.
   let message = unsafe { data.read() };
   let element = gpui::raw_div().and_then(|mut div| {
      gpui::style_div(&mut div, |s| {
         s.set(s.at.position, POSITION_ABSOLUTE);
         s.lengths(&s.at.inset, gpui::gpui_px(0.0));
      });
      if place {
         crate::row_place::track(&mut div, message);
      }
      crate::double_click::listen(&mut div, message);
      gpui::div_any(div)
   });
   // Discord needs an element back.
   if let Some(element) = element.or_else(|| gpui::div_any(gpui::raw_div()?)) {
      // SAFETY: `out` is Discord's AnyElement return slot.
      unsafe { out.write(element) };
   }
   out
}
