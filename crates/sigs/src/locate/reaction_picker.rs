//! Phoenix's own reaction picker, which `react-to-message` opens on the
//! message of the caller's choice.

use crate::{
   Found,
   index::{
      Index,
      Isa,
      Op,
      Step,
   },
   locate::LINUX_ONLY,
};

/// The reaction picker's own analytics, which name the picker it reports on.
pub const PICKER_TELEMETRY: &str = "telemetry/expression_picker.rs";
/// The picker name only the message reaction picker's analytics load.
pub const REACTION_PICKER: &[u8] = b"message_reaction_emoji_picker";
/// The expression picker kind that is the reaction picker on one message.
pub const REACTION_KIND: u64 = 1;

/// The calls that open Phoenix's reaction picker on one chosen message.
///
/// On Linux 2.0.100825 the hover bar's Add Reaction button calls `at_point`
/// on the chat view it belongs to, which calls `toggle` with
/// [`REACTION_KIND`] and the message's id. For that kind `toggle` calls an
/// app-api hook (a function pointer it looks up, so no static call reaches
/// it), and that hook is `open`: it makes the message the picker's target
/// and logs `reaction_picker_opened`. Seen live: the button ran `at_point`,
/// `toggle` and `open` with the same chat view and the hovered message's id,
/// and the `MessageCommand` runner did not run.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct ReactionPicker {
   /// `fn(chat: &mut ChatView, message_id: u64, cx)`: opens the picker on the
   /// message where it was last placed.
   pub open:     usize,
   /// `fn(chat, kind, message_id, ..)`, the picker switch every expression
   /// picker opens through, with its anchor point in `xmm0` and `xmm1`.
   pub toggle:   usize,
   /// `fn(chat, message_id, _, _, anchor: &Bounds<Pixels>, ..)`: the hover
   /// bar's method, which places the picker at the button and opens it.
   pub at_point: usize,
}

/// The reaction picker's openers, found from its analytics.
///
/// `open` is the one caller of the analytics that load [`REACTION_PICKER`],
/// `toggle` the other caller of the picker-opened analytics both reach, and
/// `at_point` the one caller of `toggle` that passes [`REACTION_KIND`].
pub fn reaction_picker(ix: &Index<'_>) -> Found<ReactionPicker> {
   if ix.image.format != phoenix_hook::image::Format::Elf {
      return Err(LINUX_ONLY.to_owned());
   }
   let telemetry = ix
      .source(PICKER_TELEMETRY)
      .and(&ix.literal(REACTION_PICKER))
      .one("reaction picker analytics")?;
   let open = telemetry.callers().one("reaction picker opener")?;
   let opened = picker_opened(&open.calls(), &telemetry.calls(), |callee| {
      ix.function(callee).map(|func| func.callers().len())
   })?;
   let toggle = ix
      .function(opened)
      .ok_or("picker opened analytics is no function")?
      .callers()
      .filter(|func| func.start != open.start && func.start != telemetry.start)
      .one("expression picker switch")?;
   let at_point = toggle
      .callers()
      .filter(|func| kind_passed(ix.isa, &func.flat_steps(), toggle.start) == Some(REACTION_KIND))
      .one("reaction picker at a point")?;
   Ok(ReactionPicker {
      open: open.start,
      toggle: toggle.start,
      at_point: at_point.start,
   })
}

/// The picker-opened analytics: the one function both `open` and the
/// reaction picker's telemetry call that few others call. Both also call the
/// panic and unwind helpers, which most code calls. `callers` counts a
/// function's callers.
fn picker_opened(
   open_calls: &[usize],
   telemetry_calls: &[usize],
   callers: impl Fn(usize) -> Option<usize>,
) -> Found<usize> {
   const FEW_CALLERS: usize = 8;
   let mut shared = open_calls
      .iter()
      .copied()
      .filter(|callee| telemetry_calls.contains(callee))
      .filter(|&callee| callers(callee).is_some_and(|count| count <= FEW_CALLERS))
      .collect::<Vec<_>>();
   shared.sort_unstable();
   shared.dedup();
   crate::one("picker opened analytics", &shared)
}

/// The constant `steps` pass as the second argument of their first call to
/// `callee`, when the last write to that register before it is one.
fn kind_passed(isa: Isa, steps: &[Step], callee: usize) -> Option<u64> {
   const REACH: usize = 12;
   let arg = isa.arg(1)?;
   let call = steps.iter().position(|step| step.op == Op::Call(callee))?;
   steps[..call]
      .iter()
      .rev()
      .take(REACH)
      .find_map(|step| {
         match step.op {
            Op::Imm { reg, value } if reg == arg => Some(Some(value)),
            _ if step.writes & (1 << arg) != 0 => Some(None),
            _ => None,
         }
      })
      .flatten()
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
      REACTION_KIND,
      kind_passed,
      picker_opened,
   };
   use crate::index::{
      Isa,
      Step,
      op,
   };

   const BASE: usize = 0x1000;
   const TOGGLE: usize = 0x2000;

   /// `steps` decoded from x86-64 `code` at [`BASE`], in an image padded
   /// with `int3` past [`TOGGLE`] so calls to it land in code.
   fn steps_of(code: &[u8]) -> Vec<Step> {
      let mut bytes = code.to_vec();
      bytes.resize(TOGGLE + 0x10 - BASE, 0xCC);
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

   const X86: Isa = Isa::X86_64 { win64: false };

   /// `code` followed by `call TOGGLE`.
   fn calling_toggle(code: &[u8]) -> Vec<u8> {
      let next = BASE + code.len() + 5;
      let rel = i32::try_from(TOGGLE.cast_signed() - next.cast_signed()).unwrap();
      [code, &[0xE8], &rel.to_le_bytes()[..]].concat()
   }

   #[test]
   fn the_hover_bar_method_passes_the_reaction_kind() {
      // As Linux 2.0.100825's hover bar method calls the picker switch.
      let code = calling_toggle(&[
         0x6A, 0x01, // push 1
         0x5E, // pop rsi
         0x4C, 0x89, 0xFF, // mov rdi, r15
         0x48, 0x89, 0xEA, // mov rdx, rbp
         0x4C, 0x89, 0xE9, // mov rcx, r13
      ]);
      assert_eq!(kind_passed(X86, &steps_of(&code), TOGGLE), Some(REACTION_KIND));
   }

   #[test]
   fn a_kind_passed_through_a_register_is_not_known() {
      // The 18-byte wrapper hands its own second argument on.
      let code = calling_toggle(&[
         0x49, 0x89, 0xC9, // mov r9, rcx
         0x31, 0xC9, // xor ecx, ecx
      ]);
      assert_eq!(kind_passed(X86, &steps_of(&code), TOGGLE), None);
      // A constant overwritten before the call is not the one passed.
      let code = calling_toggle(&[
         0x6A, 0x01, // push 1
         0x5E, // pop rsi
         0x48, 0x89, 0xDE, // mov rsi, rbx
      ]);
      assert_eq!(kind_passed(X86, &steps_of(&code), TOGGLE), None);
   }

   /// The callees of `open` and of the reaction telemetry on Linux
   /// 2.0.100825, and how many callers each shared one has.
   const OPEN_CALLS: [usize; 9] = [
      0xcef_6243,
      0xfbf_398e,
      0xf9f_a56d,
      0x1526_22c0,
      0x151f_2ea0,
      0xa8f_4380,
      0xcce_ede0,
      0x17d2_6dd0,
      0x17d1_8b7b,
   ];
   const TELEMETRY_CALLS: [usize; 6] = [
      0x151f_2ea0,
      0x153c_3b50,
      0x1738_0cf0,
      0x1526_0f70,
      0x17d2_6dd0,
      0x17d1_8b7b,
   ];

   fn linux_callers(callee: usize) -> Option<usize> {
      let count = match callee {
         0x151f_2ea0 => 3,
         // The unwind and panic helpers.
         0x17d2_6dd0 | 0x17d1_8b7b => 40_000,
         // A function the index does not know.
         0xcce_ede0 => return None,
         _ => 1,
      };
      Some(count)
   }

   #[test]
   fn the_picker_opened_analytics_is_the_shared_callee_few_call() {
      assert_eq!(
         picker_opened(&OPEN_CALLS, &TELEMETRY_CALLS, linux_callers),
         Ok(0x151f_2ea0)
      );
   }

   #[test]
   fn shared_helpers_alone_are_no_analytics() {
      let telemetry = [0x17d2_6dd0, 0x17d1_8b7b];
      assert!(picker_opened(&OPEN_CALLS, &telemetry, linux_callers).is_err());
      // Two shared callees with few callers are refused, not guessed.
      let telemetry = [0x151f_2ea0, 0xcef_6243];
      assert!(picker_opened(&OPEN_CALLS, &telemetry, linux_callers).is_err());
   }

   #[test]
   fn another_kind_is_read_as_itself() {
      let code = calling_toggle(&[
         0xBE, 0x03, 0x00, 0x00, 0x00, // mov esi, 3
      ]);
      assert_eq!(kind_passed(X86, &steps_of(&code), TOGGLE), Some(3));
      assert_eq!(kind_passed(X86, &steps_of(&code), TOGGLE + 0x10), None);
   }
}
