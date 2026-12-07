//! The text caret's blink, for `phoenix.ui.hide("composer.caret")`, which
//! keeps the caret of every text box out of sight.
//!
//! `gpui-base`'s `BlinkCursor` keeps a `visible: bool`, which the text box
//! reads to paint its caret. Every 500 ms its timer clears the paused flag,
//! flips `visible` with an in-place `xor byte [this + d], 1`, notifies, and
//! calls the function that schedules the next blink (which also loads the
//! panic locations of `input/base/blink_cursor.rs`, and stores `1` to the
//! same byte when the window is gone). Rewriting that `xor` to `and byte
//! [this + d], 0` turns each blink into a hide: the caret is gone within one
//! blink and stays gone, and the shipped `xor` blinks it again. Typing still
//! shows it for a moment, as Discord's pause sets `visible` elsewhere. One
//! function blinks every text box, so they all go together.
//!
//! Linux only: only the Linux build has been read, where the timer is
//! `0x15107760` on the build of 2026-11-23.

use phoenix_hook::image::Format;

use crate::{
   Found,
   index::{
      Index,
      Isa,
      Op,
      Value,
   },
   locate::CodePatch,
};

/// Why a build other than Linux reports no caret blink.
pub const LINUX_ONLY: &str = "Linux only";

/// The source file whose panic locations the blink scheduler loads.
const BLINK_SOURCE: &str = "input/base/blink_cursor.rs";

/// The patch turning the blink's `xor byte [this + d], 1` into `and byte
/// [this + d], 0`.
pub fn caret_blink(ix: &Index<'_>) -> Found<CodePatch> {
   if ix.image.format != Format::Elf || !matches!(ix.isa, Isa::X86_64 { .. }) {
      return Err(LINUX_ONLY.to_owned());
   }
   let mut found = Vec::new();
   for scheduler in ix.source(BLINK_SOURCE).iter() {
      // The scheduler shows the caret (`1`) at the same field when there is no window.
      let shows = scheduler
         .steps()
         .iter()
         .filter_map(|step| {
            match step.op {
               Op::Store {
                  value: Value::Imm(1),
                  offset,
                  size: 1,
                  ..
               } => Some(offset),
               _ => None,
            }
         })
         .collect::<Vec<_>>();
      for caller in scheduler.callers().iter() {
         for step in caller.steps() {
            let Some(bytes) = ix.image.read(step.at, usize::from(step.len)) else {
               continue;
            };
            let Some((at, field, patched)) = clear_patch(bytes) else {
               continue;
            };
            if shows.contains(&isize::from(field)) {
               found.push((step.at + at, patched));
            }
         }
      }
   }
   found.sort_unstable();
   found.dedup();
   let [(site, patched)] = found[..] else {
      return Err(format!(
         "{} blink toggles beside {BLINK_SOURCE}'s scheduler, not one",
         found.len()
      ));
   };
   if site % 8 > 8 - patched.len() {
      return Err(format!("the caret blink at {site:#x} crosses a word"));
   }
   CodePatch::at(ix, site, &patched)
}

/// The rewrite of an x86 `xor byte [reg + disp8], 1` to `and byte [reg +
/// disp8], 0`.
///
/// Returns where its `ModRM` byte starts, the field's offset, and the bytes
/// from there. Only the `ModRM` and immediate bytes change, so a thread runs
/// the old or the new instruction whole when the three are written in one
/// word.
#[must_use]
pub fn clear_patch(insn: &[u8]) -> Option<(usize, i8, [u8; 3])> {
   let at = match insn {
      // A REX prefix without W, for r8 to r15.
      [rex, 0x80, _, _, 0x01] if rex & 0xF8 == 0x40 => 2,
      [0x80, _, _, 0x01] => 1,
      _ => return None,
   };
   let modrm = insn[at];
   // mod 01 (disp8), reg 6 (xor), and no SIB byte.
   if modrm & 0xC0 != 0x40 || (modrm >> 3) & 7 != 6 || modrm & 7 == 4 {
      return None;
   }
   let disp = insn[at + 1];
   Some((at, i8::from_le_bytes([disp]), [(modrm & !0x38) | (4 << 3), disp, 0x00]))
}

#[cfg(test)]
mod tests {
   use super::clear_patch;

   #[test]
   fn rewrites_the_blink_xor_to_a_clear() {
      // xor byte ptr [r14+58h],1, as the Linux build's blink has it.
      assert_eq!(
         clear_patch(&[0x41, 0x80, 0x76, 0x58, 0x01]),
         Some((2, 0x58, [0x66, 0x58, 0x00]))
      );
      // xor byte ptr [rbx+59h],1, no REX.
      assert_eq!(clear_patch(&[0x80, 0x73, 0x59, 0x01]), Some((1, 0x59, [0x63, 0x59, 0x00])));
   }

   #[test]
   fn leaves_other_instructions_alone() {
      // xor byte ptr [r14+58h],2
      assert_eq!(clear_patch(&[0x41, 0x80, 0x76, 0x58, 0x02]), None);
      // and byte ptr [r14+58h],1
      assert_eq!(clear_patch(&[0x41, 0x80, 0x66, 0x58, 0x01]), None);
      // xor byte ptr [rsp+58h],1 takes a SIB byte.
      assert_eq!(clear_patch(&[0x80, 0x74, 0x24, 0x58, 0x01]), None);
      // A REX.W prefix makes it no byte op.
      assert_eq!(clear_patch(&[0x49, 0x80, 0x76, 0x58, 0x01]), None);
   }
}
