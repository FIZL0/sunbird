//! The emoji check where Linux 2.0.100825 inlines it into its caller.

use phoenix_hook::pattern::Pattern;

use crate::{
   Found,
   index::{
      Index,
      Isa,
      Op,
      Step,
   },
   locate::{
      EmojiCheck,
      stack_arity,
   },
};

/// `movzx r, byte [ctx + intention]; mov al, 3; mov r2, r; or r2, 2; cmp r2,
/// 14`, the check's opening wherever it sits.
const OPENING: Pattern = Pattern::new("0F B6 ?? ?? B0 03 89 ?? 83 ?? 02 83 ?? 0E");

/// The one function holding the check's opening past its start.
///
/// It answers the check's reason itself. Its context is the argument the
/// opening's byte load reads through: the function copies that argument into
/// a register before any other write to either. It reads no stack argument,
/// so a detour forwarding every argument register forwards all it takes.
pub fn emoji_wrapper(ix: &Index<'_>) -> Found<EmojiCheck> {
   if ix.isa != (Isa::X86_64 { win64: false }) {
      return Err("the inlined emoji check is System V x86-64 code".to_owned());
   }
   let args = (0..6).filter_map(|n| ix.isa.arg(n)).collect::<Vec<_>>();
   let mut found = Vec::new();
   for hit in ix.image.scan(OPENING) {
      let Some(func) = ix.function(hit).filter(|func| func.start != hit) else {
         continue;
      };
      let steps = func.steps();
      // A REX prefix may open the `movzx` one byte before the pattern.
      let Some(at) = steps
         .iter()
         .position(|step| step.at == hit || step.at + 1 == hit && step.len == 5)
      else {
         continue;
      };
      let Op::Load {
         base,
         offset,
         size: 1,
         ..
      } = steps[at].op
      else {
         continue;
      };
      // The last write to the base before the load copies an argument that
      // nothing wrote before.
      let Some(copy) = steps[..at]
         .iter()
         .rposition(|step| step.writes & 1 << base != 0)
      else {
         continue;
      };
      let Op::Move { dst, src } = steps[copy].op else {
         continue;
      };
      let Some(context) = args.iter().position(|&arg| arg == src) else {
         continue;
      };
      if dst != base || steps[..copy].iter().any(|step| step.writes & 1 << src != 0) {
         continue;
      }
      let Ok(intention) = usize::try_from(offset) else {
         continue;
      };
      if stack_arity(ix, &func).is_some() || !returns_three(&steps, at) {
         continue;
      }
      found.push((func.start, intention, context));
   }
   found.sort_unstable();
   found.dedup();
   let (func, intention, context) = crate::one("inlined emoji check", &found)?;
   Ok(EmojiCheck {
      func,
      intention,
      context,
   })
}

/// Whether the opening at `steps[at]` hands its `3` straight back: the branch
/// after the compare with 14 lands on steps that reach `ret` without writing
/// `rax`, calling or branching, so the function answers the check's `u8`.
fn returns_three(steps: &[Step], at: usize) -> bool {
   const OPENING: usize = 6;
   const EPILOGUE: usize = 10;
   let Some(target) = steps.iter().skip(at).take(OPENING).find_map(|step| {
      match step.op {
         Op::Branch(target) => Some(target),
         _ => None,
      }
   }) else {
      return false;
   };
   let Some(from) = steps.iter().position(|step| step.at == target) else {
      return false;
   };
   for step in steps[from..].iter().take(EPILOGUE) {
      match step.op {
         Op::Ret => return true,
         Op::Call(_) | Op::Jump(_) | Op::Branch(_) => return false,
         _ if step.writes & 1 != 0 => return false,
         _ => {},
      }
   }
   false
}
