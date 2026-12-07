//! The message box's caret, for `phoenix.ui.hide("composer.caret")`, which
//! keeps it out of sight.
//!
//! The message box is a `mana-rich-text` editor. Its caret paint draws the
//! caret only while the editor's shown-phase byte, which its blink timer
//! flips every 500 ms, is `1` (`cmp byte [state + d], 1`, then a branch past
//! the caret). The same function compares that byte again for its "caret is
//! in its shown phase and focused but was not painted" diagnostic, and takes
//! its address for the "caret paint changed" event. Rewriting the first
//! compare's immediate to `2`, which the byte never holds, paints the caret
//! as if in its hidden phase on every frame; the shipped `1` blinks it again.
//! One byte, so a thread runs the old or the new compare whole.
//!
//! Linux only: only the Linux build has been read, where the paint is
//! `0x143370b0` on the build of 2026-11-23 and `0xb840610` on 2.0.1, which
//! moved the diagnostic into a function of its own. (`gpui-base`'s `BlinkCursor`,
//! which other text boxes blink with, does not drive this caret.)

use phoenix_hook::image::Format;

use crate::{
   Found,
   index::{
      Index,
      Isa,
      Op,
      Step,
   },
   locate::CodePatch,
};

/// Why a build other than Linux reports no caret paint.
pub const LINUX_ONLY: &str = "Linux only";

/// The diagnostic the caret paint loads, pooled without a NUL.
const NOT_PAINTED: &[u8] = b"caret is in its shown phase and focused but was not painted";

/// The patch turning the caret paint's shown-phase compare into one that
/// never matches.
pub fn caret_paint(ix: &Index<'_>) -> Found<CodePatch> {
   if ix.image.format != Format::Elf || !matches!(ix.isa, Isa::X86_64 { .. }) {
      return Err(LINUX_ONLY.to_owned());
   }
   let mut paints = ix
      .text(NOT_PAINTED)
      .into_iter()
      .flat_map(|text| ix.loads_of(text..text + 1))
      .filter_map(|(site, _)| ix.function(site).map(|func| func.start))
      .collect::<Vec<_>>();
   paints.sort_unstable();
   paints.dedup();
   let [paint] = paints[..] else {
      return Err(format!("{} functions load the caret diagnostic, not one", paints.len()));
   };
   let func = ix.func(paint)?;
   let steps = func.steps();
   // The fields whose address the diagnostic takes for its trace events.
   let traced = steps
      .iter()
      .filter_map(|step| {
         match step.op {
            Op::Offset { offset, .. } => Some(offset),
            _ => None,
         }
      })
      .collect::<Vec<_>>();
   let compares = phase_compares(&steps, |offset| traced.contains(&offset));
   let Some(&(phase, first)) = compares.first() else {
      return Err(format!("the caret paint at {paint:#x} tests no traced byte for 1"));
   };
   if compares.iter().any(|&(offset, _)| offset != phase) {
      return Err(format!(
         "the caret paint at {paint:#x} tests {} different traced bytes for 1",
         compares.len()
      ));
   }
   // 2026-11-23 inlines the diagnostic into the paint, which tests the byte
   // again for it. 2.0.1 calls the diagnostic as a function of its own,
   // which tests the byte once, and the paint is the one caller testing the
   // same byte for 1 before drawing.
   let gate = if compares.len() >= 2 {
      first
   } else {
      let gates = func
         .callers()
         .iter()
         .flat_map(|caller| phase_compares(&caller.steps(), |offset| offset == phase))
         .map(|(_, step)| step)
         .collect::<Vec<_>>();
      let [gate] = gates[..] else {
         return Err(format!(
            "the caret diagnostic at {paint:#x} tests its byte once, and its callers test it \
             {} times, not once",
            gates.len()
         ));
      };
      gate
   };
   let site = phase_imm(ix, gate.at, usize::from(gate.len))
      .ok_or_else(|| format!("the caret compare at {:#x} is no cmp byte, 1", gate.at))?;
   CodePatch::at(ix, site, &[HIDDEN_PHASE])
}

/// Each `cmp byte [reg + offset], 1` in `steps` whose offset `keep` takes.
fn phase_compares(steps: &[Step], keep: impl Fn(isize) -> bool) -> Vec<(isize, Step)> {
   steps
      .iter()
      .filter_map(|step| {
         match step.op {
            Op::CmpMem {
               offset,
               size: 1,
               value: 1,
               ..
            } if keep(offset) => Some((offset, *step)),
            _ => None,
         }
      })
      .collect()
}

/// The shown-phase byte never holds this.
const HIDDEN_PHASE: u8 = 2;

/// Where the immediate `1` of an x86 `cmp byte [reg + disp], 1` at `at` sits.
fn phase_imm(ix: &Index<'_>, at: usize, len: usize) -> Option<usize> {
   imm_of(ix.image.read(at, len)?).map(|offset| at + offset)
}

/// The offset of the immediate `1` in an x86 `cmp byte [reg + disp], 1`
/// (`80 /7 ib`, maybe after a REX prefix without W).
#[must_use]
pub fn imm_of(insn: &[u8]) -> Option<usize> {
   let opcode = match insn {
      [rex, 0x80, ..] if rex & 0xF8 == 0x40 => 1,
      [0x80, ..] => 0,
      _ => return None,
   };
   let modrm = *insn.get(opcode + 1)?;
   let disp = match modrm >> 6 {
      1 => 1,
      2 => 4,
      _ => return None,
   };
   // reg 7 is cmp; rm 4 would add a SIB byte.
   if (modrm >> 3) & 7 != 7 || modrm & 7 == 4 {
      return None;
   }
   let imm = opcode + 2 + disp;
   (insn.len() == imm + 1 && insn[imm] == 1).then_some(imm)
}

#[cfg(test)]
mod tests {
   use super::imm_of;

   #[test]
   fn finds_the_compare_immediate() {
      // cmp byte ptr [r15+4B2h],1, as the Linux build's caret paint has it.
      assert_eq!(imm_of(&[0x41, 0x80, 0xBF, 0xB2, 0x04, 0x00, 0x00, 0x01]), Some(7));
      // cmp byte ptr [rbx+58h],1, no REX.
      assert_eq!(imm_of(&[0x80, 0x7B, 0x58, 0x01]), Some(3));
   }

   #[test]
   fn leaves_other_instructions_alone() {
      // cmp byte ptr [r15+4B2h],2
      assert_eq!(imm_of(&[0x41, 0x80, 0xBF, 0xB2, 0x04, 0x00, 0x00, 0x02]), None);
      // xor byte ptr [r14+58h],1
      assert_eq!(imm_of(&[0x41, 0x80, 0x76, 0x58, 0x01]), None);
      // cmp byte ptr [rsp+58h],1 takes a SIB byte.
      assert_eq!(imm_of(&[0x80, 0x7C, 0x24, 0x58, 0x01]), None);
      // A REX.W prefix makes it no byte compare.
      assert_eq!(imm_of(&[0x49, 0x80, 0xBF, 0xB2, 0x04, 0x00, 0x00, 0x01]), None);
   }
}
