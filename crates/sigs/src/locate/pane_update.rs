//! The calls the chat pane's Edit menu item makes to run a closure on the
//! pane, so a closure of ours can run on it too (the reaction picker's host
//! call). Linux only, like the picker's locator.

use crate::{
   Found,
   index::{
      Index,
      Isa,
      Op,
      Step,
   },
};

/// The Edit item's handler (`PaneCommands::edit`) upgrades the pane's weak
/// handle, runs a closure on the pane through `update`, and drops the handle
/// it upgraded:
///
/// ```text
/// call upgrade; ..; call expect("entity released")
/// ..; lea r9, [closure vtable]; ..; call update
/// ..; call release
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct PaneUpdate {
   /// `fn(out: &mut Option<Entity<ChatPaneView>>, pane: &WeakEntity<..>)`.
   pub upgrade: usize,
   /// `fn(app: &mut App, pane: &Entity<..>, location: *const u8, len: usize,
   /// closure: *mut u8, vtable: &FnMut vtable)`. It leases the pane and calls
   /// the vtable's `call_mut` with `(closure, pane: &mut dyn Any, app)`.
   pub update:  usize,
   /// `fn(&mut Entity<..>)`, the drop of the handle `upgrade` gave.
   pub release: usize,
}

/// The pane's update calls in the Edit item's handler `edit`.
pub fn pane_update(ix: &Index<'_>, edit: usize) -> Found<PaneUpdate> {
   if ix.image.format != phoenix_hook::image::Format::Elf {
      return Err(super::LINUX_ONLY.to_owned());
   }
   let handler = ix
      .function(edit)
      .ok_or("the Edit item's handler is no function")?;
   update_calls(ix.isa, &handler.steps(), |at| is_closure_vtable(ix, at))
      .ok_or_else(|| format!("no pane update in the Edit handler {edit:#x}"))
}

/// Whether `at` looks like a closure's vtable: a power-of-two alignment and
/// code in its `call_mut` slot. The panic path's location, also loaded into
/// the sixth argument, holds neither.
fn is_closure_vtable(ix: &Index<'_>, at: usize) -> bool {
   const ALIGN: usize = 0x10;
   const CALL_MUT: usize = 0x20;
   ix.image
      .read_usize(at + ALIGN)
      .is_some_and(|align| align.is_power_of_two() && align <= 16)
      && ix
         .image
         .read_usize(at + CALL_MUT)
         .is_some_and(|call| ix.image.is_code(call))
}

/// The upgrade, update and release `steps` call. The update is the one call
/// whose sixth argument is a closure vtable (`is_vtable`) loaded just before
/// it; the upgrade is the first call ahead of it and the release the first
/// call after it.
fn update_calls(isa: Isa, steps: &[Step], is_vtable: impl Fn(usize) -> bool) -> Option<PaneUpdate> {
   const REACH: usize = 12;
   let vtable_arg = isa.arg(5)?;
   let passes_vtable = |call: usize| {
      steps[..call]
         .iter()
         .rev()
         .take(REACH)
         .find_map(|step| {
            match step.op {
               Op::Addr { reg, target } if reg == vtable_arg => Some(is_vtable(target)),
               // A call clobbers the argument registers.
               Op::Call(_) => Some(false),
               _ if step.writes & (1 << vtable_arg) != 0 => Some(false),
               _ => None,
            }
         })
         .unwrap_or(false)
   };
   let target = |step: &Step| {
      match step.op {
         Op::Call(target) => Some(target),
         _ => None,
      }
   };
   let mut updates = steps
      .iter()
      .enumerate()
      .filter(|&(at, step)| target(step).is_some() && passes_vtable(at));
   let (at, update) = updates.next()?;
   if updates.next().is_some() {
      return None;
   }
   let upgrade = steps[..at].iter().find_map(target)?;
   let release = steps[at + 1..].iter().find_map(target)?;
   let update = target(update)?;
   (upgrade != update && release != update && upgrade != release).then_some(PaneUpdate {
      upgrade,
      update,
      release,
   })
}

#[cfg(test)]
mod tests {
   use std::borrow::Cow;

   use phoenix_hook::image::{
      DataHits,
      Format,
      Image,
      Segment,
   };

   use super::{
      PaneUpdate,
      update_calls,
   };
   use crate::index::{
      Isa,
      Step,
      op,
   };

   const BASE: usize = 0x1000;
   const UPGRADE: usize = 0x1800;
   const EXPECT: usize = 0x1840;
   const UPDATE: usize = 0x1880;
   const RELEASE: usize = 0x18c0;
   const VTABLE: usize = 0x1900;
   /// A panic location, which the panic path loads into the sixth argument.
   const LOCATION: usize = 0x1940;
   const PANIC: usize = 0x1980;
   const END: usize = 0x1a00;
   const X86: Isa = Isa::X86_64 { win64: false };

   fn is_vtable(at: usize) -> bool {
      at == VTABLE
   }

   /// Assembles `parts`, where a call or `lea r9` names its target, at
   /// [`BASE`].
   enum Part {
      Code(&'static [u8]),
      Call(usize),
      LeaR9(usize),
   }

   fn assemble(parts: &[Part]) -> Vec<u8> {
      let mut code = Vec::new();
      for part in parts {
         let (opcode, target): (&[u8], usize) = match part {
            Part::Code(bytes) => {
               code.extend_from_slice(bytes);
               continue;
            },
            Part::Call(target) => (&[0xE8], *target),
            Part::LeaR9(target) => (&[0x4C, 0x8D, 0x0D], *target),
         };
         let next = BASE + code.len() + opcode.len() + 4;
         let rel = i32::try_from(target.cast_signed() - next.cast_signed()).unwrap();
         code.extend_from_slice(opcode);
         code.extend_from_slice(&rel.to_le_bytes());
      }
      code
   }

   /// `code` decoded at [`BASE`], in an image padded with `int3` past every
   /// target so the calls land in code.
   fn steps_of(code: &[u8]) -> Vec<Step> {
      let mut bytes = code.to_vec();
      bytes.resize(END - BASE, 0xCC);
      let image = Image {
         path:            String::new(),
         format:          Format::Elf,
         build_id:        None,
         segments:        vec![Segment {
            addr:       BASE,
            bytes:      Cow::Owned(bytes),
            executable: true,
            writable:   false,
         }],
         eh_frame_hdr:    None,
         arm_exidx:       None,
         pdata:           None,
         pointer_width:   8,
         guard_dispatch:  None,
         function_starts: None,
         data_hits:       DataHits::default(),
      };
      op::decode(&image, X86, BASE, BASE + code.len())
   }

   #[test]
   fn the_edit_handler_names_its_update_calls() {
      // As Linux 2.0.100825's Edit handler runs its closure on the pane.
      let code = assemble(&[
         Part::Code(&[0x48, 0x89, 0xFE]), // mov rsi, rdi
         Part::Call(UPGRADE),
         Part::Code(&[0x6A, 0x0F, 0x59]), // push 15; pop rcx
         Part::Call(EXPECT),
         Part::Code(&[0x4D, 0x8B, 0x24, 0x24]), // mov r12, [r12]
         Part::LeaR9(VTABLE),
         Part::Code(&[0x6A, 0x2E, 0x59]), // push 0x2e; pop rcx
         Part::Code(&[0x4C, 0x89, 0xE7]), // mov rdi, r12
         Part::Call(UPDATE),
         Part::Code(&[0x48, 0x8D, 0x7C, 0x24, 0x10]), // lea rdi, [rsp+0x10]
         Part::Call(RELEASE),
         Part::Code(&[0xC3]), // ret
         // The cold path: `expect` found the pane released.
         Part::LeaR9(LOCATION),
         Part::Code(&[0x6A, 0x2E, 0x41, 0x58]), // push 0x2e; pop r8
         Part::Call(PANIC),
         Part::Code(&[0x0F, 0x0B]), // ud2
      ]);
      assert_eq!(
         update_calls(X86, &steps_of(&code), is_vtable),
         Some(PaneUpdate {
            upgrade: UPGRADE,
            update:  UPDATE,
            release: RELEASE,
         })
      );
   }

   #[test]
   fn a_vtable_overwritten_before_the_call_is_no_update() {
      let code = assemble(&[
         Part::Call(UPGRADE),
         Part::LeaR9(VTABLE),
         Part::Code(&[0x4D, 0x89, 0xE1]), // mov r9, r12
         Part::Call(UPDATE),
         Part::Call(RELEASE),
         Part::Code(&[0xC3]),
      ]);
      assert_eq!(update_calls(X86, &steps_of(&code), is_vtable), None);
   }

   #[test]
   fn two_calls_passing_a_vtable_are_not_known() {
      let code = assemble(&[
         Part::Call(UPGRADE),
         Part::LeaR9(VTABLE),
         Part::Call(UPDATE),
         Part::LeaR9(VTABLE),
         Part::Call(EXPECT),
         Part::Call(RELEASE),
         Part::Code(&[0xC3]),
      ]);
      assert_eq!(update_calls(X86, &steps_of(&code), is_vtable), None);
   }
}
