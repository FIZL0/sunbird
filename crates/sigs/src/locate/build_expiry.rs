//! The build-expiry killswitch: `types-foundation`'s `build_expiry` state,
//! the one answer every consumer of the build stamp reads.
//!
//! From the connection that drops the socket once the stamp is 14 days old
//! to the "This build expires in 7 days" nag and the "Build expired"
//! screen.

use crate::{
   Found,
   index::{
      Func,
      Index,
      Isa,
      Native,
      Op,
      Step,
      Value,
      flow::{
         self,
         Val,
      },
   },
   locate::x86_frame,
};

/// 14 days in milliseconds, added to the build stamp for the expiry instant.
const EXPIRY: u64 = 14 * 86_400_000;
/// 7 days in milliseconds, when the nag starts.
const NAG: u64 = 7 * 86_400_000;
/// The release channel the function dispatches on first, `+0x11` or `+0x12`
/// on the newer struct.
const CHANNEL: [isize; 2] = [0x11, 0x12];
/// How far into the function the channel compare sits: x86 tests alpha (3)
/// or ranges over the channels, arm64 walks 1, 2 and 3.
const OPENING: usize = 8;

/// `build_expiry`'s state function and its own "not expiring" tail.
#[derive(Clone, Copy, Debug, serde::Serialize, serde::Deserialize)]
pub struct BuildExpiry {
   /// Where the runtime writes the tail: the function's entry, or the branch
   /// in a straight-line head that zeroes the tag and skips the tail.
   pub state: usize,
   /// Where the tail storing the "not expiring" tag and returning starts. It
   /// reads nothing relative to where it runs, so its bytes work at `state`.
   pub tail:  usize,
   pub len:   usize,
}

/// Finds [`BuildExpiry`] among what the functions panicking in
/// `build_expiry.rs` call, two calls deep.
///
/// The state function opens on a compare of the release channel, holds the
/// 14- and 7-day constants, and ends one arm storing the zero tag through the
/// return slot and returning: that arm is the tail the rewrite copies to its
/// entry, read from the shipped code rather than assumed. x86-64 builds zero
/// the tag on entry and branch past the tail or to it, so there the tail goes
/// over that branch.
///
/// Its neighbour with the same opening and constants, which returns in
/// registers when the state next changes, is not it: rewriting that one leaves
/// the build expired.
pub fn state(ix: &Index<'_>) -> Found<BuildExpiry> {
   let callees = |func: &Func<'_>| {
      func
         .calls()
         .into_iter()
         .filter_map(|callee| ix.function(callee).filter(|func| func.start == callee))
         .collect::<Vec<_>>()
   };
   let mut near = ix
      .source("build_expiry.rs")
      .iter()
      .flat_map(callees)
      .collect::<Vec<_>>();
   near.extend(near.iter().flat_map(callees).collect::<Vec<_>>());
   near.sort_unstable_by_key(|func| func.start);
   near.dedup_by_key(|func| func.start);
   let found = near
      .iter()
      .filter(|func| opens(&func.head(OPENING)))
      .filter_map(|func| expiry(ix, func))
      .collect::<Vec<_>>();
   crate::one("build expiry state", &found)
}

/// A one-byte load of the channel, then a compare on it, or a compare of
/// the channel in place.
fn opens(head: &[Step]) -> bool {
   if head.iter().any(
      |step| matches!(step.op, Op::CmpMem { offset, size: 1, .. } if CHANNEL.contains(&offset)),
   ) {
      return true;
   }
   let Some(load) = head.iter().position(|step| {
      matches!(step.op, Op::Load { offset, size: 1, .. } if CHANNEL.contains(&offset))
   }) else {
      return false;
   };
   head[load..]
      .iter()
      .any(|step| matches!(step.op, Op::Cmp { .. }))
}

fn expiry(ix: &Index<'_>, func: &Func<'_>) -> Option<BuildExpiry> {
   let steps = func.steps();
   // x86 adds the 14 days to a register and compares with the 7; arm64 builds
   // both with `mov` and `movk`.
   let holds = |want: u64| {
      steps.iter().any(|step| {
         match step.op {
            Op::Imm { value, .. } | Op::Cmp { value, .. } => value == want,
            Op::Offset { offset, .. } => u64::try_from(offset).is_ok_and(|offset| offset == want),
            _ => false,
         }
      })
   };
   if !holds(EXPIRY) || !holds(NAG) {
      return None;
   }
   // macOS x86-64 keeps frame pointers, so its tail pops rbp.
   let framed = matches!(ix.isa, Isa::X86_64 { .. }) && x86_frame(ix, &steps) > 0;
   let (site, tail, len) = rewrite(ix.isa, &steps, framed)?;
   Some(BuildExpiry {
      state: site.unwrap_or(func.start),
      tail,
      len,
   })
}

/// The site to write the tail at, `None` for the function's entry, then the
/// tail and its length.
fn rewrite(isa: Isa, steps: &[Step], framed: bool) -> Option<(Option<usize>, usize, usize)> {
   let slot = isa.slot()?;
   let zero = isa.zero();
   let mut tails = Vec::new();
   flow::walk(isa, steps, |at, step, regs| {
      let zeroes = match step.op {
         Op::Store {
            value,
            base,
            offset: 0,
            size: 4,
         } if base == slot => {
            match value {
               Value::Imm(value) => value == 0,
               Value::Reg(reg) => zero == Some(reg) || regs[usize::from(reg)] == Val::Imm(0),
            }
         },
         _ => false,
      };
      if zeroes {
         tails.push(at);
      }
   });
   tails
      .into_iter()
      .find_map(|at| tail(steps, at, slot, zero, framed))
      .or_else(|| shared_tail(steps, slot, framed))
}

/// The tail the function's first branch goes to with the tag's register
/// zeroed, when other arms reach it holding something else, as on Linux
/// x86-64. It is written over that branch.
fn shared_tail(
   steps: &[Step],
   slot: u8,
   framed: bool,
) -> Option<(Option<usize>, usize, usize)> {
   let first = steps.iter().position(|step| leaves(step.op))?;
   let Op::Branch(target) = steps[first].op else {
      return None;
   };
   let at = steps.iter().position(|step| step.at == target)?;
   let Op::Store {
      value: Value::Reg(stored),
      base,
      offset: 0,
      size: 4,
   } = steps[at].op
   else {
      return None;
   };
   let set = steps[..first]
      .iter()
      .rev()
      .find(|step| step.writes & 1 << stored != 0)?;
   if base != slot || set.op != (Op::Imm { reg: stored, value: 0 }) {
      return None;
   }
   let end = returns(steps, at, slot, framed)?;
   Some((Some(steps[first].at), target, end - target))
}

/// Whether control may leave the straight line at `op`.
const fn leaves(op: Op) -> bool {
   matches!(op, Op::Branch(_) | Op::Jump(_) | Op::Call(_) | Op::Ret)
}

/// Where the function's return after the store at `steps[at]` ends, with
/// nothing in between but moving the slot into the return register and, when
/// `framed`, popping rbp.
fn returns(steps: &[Step], at: usize, slot: u8, framed: bool) -> Option<usize> {
   const RBP: u8 = 5;
   let mut after = steps.get(at + 1..)?.iter().peekable();
   after.next_if(|step| matches!(step.op, Op::Move { dst: 0, src } if src == slot));
   if framed {
      after.next_if(|step| {
         matches!(step.native, Native::X86(iced_x86::Mnemonic::Pop)) && step.writes & 1 << RBP != 0
      })?;
   }
   let ret = after.next().filter(|step| step.op == Op::Ret)?;
   Some(ret.at + usize::from(ret.len))
}

/// The tail around the zero store at `steps[at]`: the zeroing of its register
/// right before it unless it stores the zero register, then nothing but
/// moving the slot into the return register until the return. With a branch
/// right before it and no other control flow ahead of that, the entry falls
/// through to it with the register zeroed, so the tail is written over the
/// branch, the site returned first.
fn tail(
   steps: &[Step],
   at: usize,
   slot: u8,
   zero: Option<u8>,
   framed: bool,
) -> Option<(Option<usize>, usize, usize)> {
   let straight = |head: &[Step]| !head.iter().any(|step| leaves(step.op));
   let (site, start) = match (at.checked_sub(1).map(|before| steps[before].op), steps[at].op) {
      (_, Op::Store { value: Value::Imm(0), .. }) => (None, at),
      (_, Op::Store { value: Value::Reg(stored), .. }) if zero == Some(stored) => (None, at),
      (Some(Op::Imm { reg, value: 0 }), Op::Store { value: Value::Reg(stored), .. })
         if reg == stored =>
      {
         (None, at - 1)
      },
      // `rewrite` only passes stores of a register holding zero.
      (Some(Op::Branch(_)), Op::Store { .. }) if straight(&steps[..at - 1]) => {
         (Some(steps[at - 1].at), at)
      },
      _ => return None,
   };
   // Without a site the tail runs at the entry, ahead of the frame's push.
   if framed && site.is_none() {
      return None;
   }
   let end = returns(steps, at, slot, framed)?;
   Some((site, steps[start].at, end - steps[start].at))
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

   use super::rewrite;
   use crate::index::{
      Isa,
      op,
   };

   const BASE: usize = 0x1000;
   const SYSV: Isa = Isa::X86_64 { win64: false };

   /// [`rewrite`] on `code`, its addresses as offsets into it.
   fn rewritten(isa: Isa, code: &[u8], framed: bool) -> Option<(Option<usize>, usize, usize)> {
      let image = Image {
         path:            String::new(),
         format:          Format::Elf,
         build_id:        None,
         segments:        vec![Segment {
            addr:       BASE,
            bytes:      Cow::Owned(code.to_vec()),
            executable: true,
            writable:   false,
         }],
         eh_frame_hdr:    None,
         arm_exidx:       None,
         pdata:           None,
         pointer_width:   8,
         function_starts: None,
         data_hits:       DataHits::default(),
      };
      let steps = op::decode(&image, isa, BASE, BASE + code.len());
      rewrite(isa, &steps, framed)
         .map(|(site, tail, len)| (site.map(|site| site - BASE), tail - BASE, len))
   }

   /// Linux 2.0.1 and 2.0.100825 branch to a tail that another arm reaches
   /// with the channel in eax.
   #[test]
   fn linux_tail_shared_with_another_arm() {
      let code = [
         0x31, 0xC0, // xor eax, eax
         0x80, 0x7E, 0x11, 0x00, // cmp byte [rsi+11h], 0
         0x75, 0x1D, // jne tail
         0x0F, 0xB6, 0x4E, 0x12, // movzx ecx, byte [rsi+12h]
         0x48, 0x83, 0xF9, 0x03, // cmp rcx, 3
         0x77, 0x19, // ja past the tail
         0x4C, 0x8D, 0x05, 0, 0, 0, 0, // lea r8, [table]
         0x4D, 0x63, 0x0C, 0x88, // movsxd r9, [r8+rcx*4]
         0x4D, 0x01, 0xC1, // add r9, r8
         0x41, 0xFF, 0xE1, // jmp r9
         0x89, 0xC8, // mov eax, ecx
         0x89, 0x07, // tail: mov [rdi], eax
         0x48, 0x89, 0xF8, // mov rax, rdi
         0xC3, // ret
         0xC3,
      ];
      assert_eq!(rewritten(SYSV, &code, false), Some((Some(0x6), 0x25, 6)));
   }

   /// macOS x86-64 falls into a tail that pops its frame.
   #[test]
   fn macos_tail_pops_the_frame() {
      let code = [
         0x55, // push rbp
         0x48, 0x89, 0xE5, // mov rbp, rsp
         0x31, 0xC0, // xor eax, eax
         0x80, 0x7E, 0x11, 0x00, // cmp byte [rsi+11h], 0
         0x74, 0x07, // je past the tail
         0x89, 0x07, // mov [rdi], eax
         0x48, 0x89, 0xF8, // mov rax, rdi
         0x5D, // pop rbp
         0xC3, // ret
         0x0F, 0xB6, 0x4E, 0x12, // movzx ecx, byte [rsi+12h]
         0xC3,
      ];
      assert_eq!(rewritten(SYSV, &code, true), Some((Some(0xA), 0xC, 7)));
   }

   #[test]
   fn windows_tail_goes_over_the_branch() {
      let code = [
         0x31, 0xC0, // xor eax, eax
         0x80, 0x7A, 0x11, 0x00, // cmp byte [rdx+11h], 0
         0x74, 0x06, // je past the tail
         0x89, 0x01, // mov [rcx], eax
         0x48, 0x89, 0xC8, // mov rax, rcx
         0xC3, // ret
         0xC3,
      ];
      let win64 = Isa::X86_64 { win64: true };
      assert_eq!(rewritten(win64, &code, false), Some((Some(0x6), 0x8, 6)));
   }

   #[test]
   fn arm64_tail_goes_to_the_entry() {
      let code = [
         0x3940_4409_u32, // ldrb w9, [x0, #0x11]
         0x3600_0069,     // tbz w9, #0, past the tail
         0xB900_011F,     // str wzr, [x8]
         0xD65F_03C0,     // ret
         0xD65F_03C0,
      ]
      .map(u32::to_le_bytes)
      .concat();
      assert_eq!(rewritten(Isa::Aarch64, &code, false), Some((None, 0x8, 8)));
   }

   /// The neighbour that returns when the state next changes: rewriting it
   /// left Linux builds expired while the log said "build expiry: off".
   #[test]
   fn next_change_in_registers_is_not_the_state() {
      let code = [
         0x80, 0x7F, 0x11, 0x00, // cmp byte [rdi+11h], 0
         0x74, 0x03, // je past the return
         0x31, 0xC0, // xor eax, eax
         0xC3, // ret
         0x0F, 0xB6, 0x4F, 0x12, // movzx ecx, byte [rdi+12h]
         0x31, 0xC0, // xor eax, eax
         0xC3,
      ];
      assert_eq!(rewritten(SYSV, &code, false), None);

      // The same on macOS x86-64, in a frame.
      let framed = [
         0x55, // push rbp
         0x48, 0x89, 0xE5, // mov rbp, rsp
         0x80, 0x7F, 0x11, 0x00, // cmp byte [rdi+11h], 0
         0x74, 0x04, // je past the return
         0x31, 0xC0, // xor eax, eax
         0x5D, // pop rbp
         0xC3, // ret
         0x0F, 0xB6, 0x4F, 0x12, // movzx ecx, byte [rdi+12h]
         0x31, 0xC0, // xor eax, eax
         0x5D, // pop rbp
         0xC3,
      ];
      assert_eq!(rewritten(SYSV, &framed, true), None);
   }
}
