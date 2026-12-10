//! The message hover bar's quick reactions, which the `quick-reactions-<n>`
//! tweak raises past Phoenix's three.

use crate::{
   Found,
   index::{
      Func,
      Index,
      Isa,
      Op,
      Step,
      Value,
   },
};

/// How many quick reactions Phoenix ships.
pub const SHIPPED: u8 = 3;
/// The steps the iterator's stores and the collect's call span.
const REACH: usize = 10;

/// The address of the four code bytes that hold the hover bar's quick
/// reaction count, an `imm32` on x86-64 and a `movz` on arm64.
///
/// libdiscord builds the reactions in a function the chat list calls:
/// frecent emojis, backfilled from three defaults when fewer than three are
/// left, then `take(3)` into the list. The take's 3 is written into the
/// iterator's `n` right before the collect, so changing it changes how many
/// emojis the next render keeps. Windows and macOS keep no
/// `composer_shortcodes.rs` location in that function, so it is found among
/// the chat list's callees.
pub fn quick_reaction_take(ix: &Index<'_>) -> Found<usize> {
   let takes = |mut callees: Vec<usize>| {
      callees.sort_unstable();
      callees.dedup();
      callees
         .into_iter()
         .filter_map(|callee| take_site(ix, &ix.func(callee).ok()?))
         .collect::<Vec<_>>()
   };
   let direct = takes(
      ix.source("chat/list.rs")
         .iter()
         .flat_map(Func::calls)
         .collect(),
   );
   if !direct.is_empty() {
      return crate::one("quick reaction take", &direct);
   }
   // Newer builds call the builder two calls down from the chat state.
   let deeper = ix
      .source("chat/state.rs")
      .iter()
      .flat_map(Func::calls)
      .filter_map(|callee| ix.func(callee).ok())
      .flat_map(|func| func.calls())
      .collect::<Vec<_>>();
   let deeper = takes(deeper);
   if !deeper.is_empty() {
      return crate::one("quick reaction take", &deeper);
   }
   // Linux 2.0.100825 reaches it further down from code with no chat
   // location, but keeps the builder's own `composer_shortcodes.rs` one.
   let own = takes(
      ix.source("composer_shortcodes.rs")
         .iter()
         .map(|func| func.start)
         .collect(),
   );
   crate::one("quick reaction take", &own)
}

/// The shortcut entry that opens the reaction picker, in Phoenix's table of
/// default shortcuts.
pub const REACT_SHORTCUT: &[u8] = b"MESSAGE_REACT";
/// The focus context the entry's keys act in: a message row that holds
/// Discord's keyboard focus.
pub const MESSAGE_CONTEXT: &[u8] = b"ChatMessage";
/// More keys than one shortcut entry lists.
const MOST_KEYS: usize = 8;
/// The longest context, name or key read from an entry, like `ChatMessage`.
const LONGEST_TEXT: usize = 32;
/// Why a build other than Linux reports no shortcut: only the Linux table has
/// been read.
pub const LINUX_ONLY: &str = "Linux only";

/// Phoenix's shortcut that opens its reaction picker on the message holding
/// the keyboard focus, as its shortcut table lists it.
///
/// Each entry of the table is laid out `context: &str, name: &str, action:
/// fn() -> Box<dyn Action>, keys: &[&str]`. On Linux 2.0.100825 the
/// `MESSAGE_REACT` entry is `ChatMessage`, `nav::MessageReact` and
/// `["plus", "shift+="]`. The action carries no message: a listener on the
/// workspace runs it on the message row holding Discord's keyboard focus.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct ReactShortcut {
   /// The entry's address in the table.
   pub entry:  usize,
   /// `fn() -> Box<dyn Action>`, which builds `nav::MessageReact`.
   pub action: usize,
   /// The keys bound to it, in GPUI's keystroke spelling.
   pub keys:   Vec<String>,
}

/// The `MESSAGE_REACT` entry of Phoenix's shortcut table: the one entry whose
/// name is exactly that and whose context is a focused message.
pub fn react_shortcut(ix: &Index<'_>) -> Found<ReactShortcut> {
   let image = ix.image;
   if image.format != phoenix_hook::image::Format::Elf {
      return Err(LINUX_ONLY.to_owned());
   }
   let word = |at: usize| image.read_usize(at);
   let text = |at: usize, len: usize| image.read(at, len).map(<[u8]>::to_vec);
   let mut found = image
      .find_data(REACT_SHORTCUT)
      .into_iter()
      .flat_map(|name| image.pointers_to(name))
      .filter_map(|slot| shortcut_entry(slot, &word, &text))
      .collect::<Vec<_>>();
   found.sort_unstable_by_key(|entry| entry.entry);
   found.dedup_by_key(|entry| entry.entry);
   match found.as_slice() {
      [only] => Ok(only.clone()),
      _ => Err(format!("reaction shortcut entries: {}", found.len())),
   }
}

/// The shortcut entry whose name pointer sits at `slot`, when it is
/// `MESSAGE_REACT` in the focused message's context. `word` reads a pointer
/// or a length, `text` a string's bytes.
fn shortcut_entry(
   slot: usize,
   word: &impl Fn(usize) -> Option<usize>,
   text: &impl Fn(usize, usize) -> Option<Vec<u8>>,
) -> Option<ReactShortcut> {
   const WORD: usize = 8;
   let string = |at: usize| -> Option<Vec<u8>> {
      let len = word(at + WORD)?;
      if len == 0 || len > LONGEST_TEXT {
         return None;
      }
      text(word(at)?, len)
   };
   if string(slot)? != REACT_SHORTCUT {
      return None;
   }
   let entry = slot.checked_sub(2 * WORD)?;
   if string(entry)? != MESSAGE_CONTEXT {
      return None;
   }
   let action = word(slot + 2 * WORD).filter(|&action| action != 0)?;
   let keys_at = word(slot + 3 * WORD)?;
   let count = word(slot + 4 * WORD).filter(|count| (1..=MOST_KEYS).contains(count))?;
   let keys = (0..count)
      .map(|index| {
         let key = string(keys_at + index * 2 * WORD)?;
         String::from_utf8(key).ok()
      })
      .collect::<Option<Vec<_>>>()?;
   Some(ReactShortcut {
      entry,
      action,
      keys,
   })
}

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

/// The count the take's code bytes hold.
#[must_use]
pub fn count(isa: Isa, code: [u8; 4]) -> Option<u8> {
   if isa != Isa::Aarch64 {
      return (code[1..] == [0, 0, 0]).then_some(code[0]);
   }
   let word = u32::from_le_bytes(code);
   // `movz` with no shift, either register width.
   if word & 0x7FE0_0000 != 0x5280_0000 {
      return None;
   }
   u8::try_from((word >> 5) & 0xFFFF).ok()
}

/// `code` with its count replaced by `count`.
#[must_use]
pub fn with_count(isa: Isa, code: [u8; 4], count: u8) -> [u8; 4] {
   if isa != Isa::Aarch64 {
      return u32::from(count).to_le_bytes();
   }
   let word = u32::from_le_bytes(code) & !(0xFFFF << 5);
   (word | u32::from(count) << 5).to_le_bytes()
}

/// The count's address in `func`'s only `take(3)`, when it also tests the
/// frecent count against 3 before the backfill.
fn take_site(ix: &Index<'_>, func: &Func<'_>) -> Option<usize> {
   let steps = func.steps();
   let tests = steps
      .windows(2)
      .filter(|pair| {
         matches!(pair[0].op, Op::Cmp { value, .. } if value == u64::from(SHIPPED))
            && matches!(pair[1].op, Op::Branch(_))
      })
      .count();
   if tests != 1 {
      return None;
   }
   let takes = (0..steps.len())
      .filter_map(|at| {
         let near = &steps[at.saturating_sub(REACH)..(at + REACH).min(steps.len())];
         take_store(ix.isa, near, at.min(REACH))
      })
      .collect::<Vec<_>>();
   let [take] = takes[..] else {
      return None;
   };
   let code = ix.image.read(take, 4)?.try_into().ok()?;
   (count(ix.isa, code) == Some(SHIPPED)).then_some(take)
}

/// The count's address when `steps[at]` writes `take(3)`'s `n`: an 8-byte
/// store of 3, directly or through a register, into the iterator the collect
/// right after takes. The stores just before lay the iterator out from its
/// start, with `n` as its last field.
fn take_store(isa: Isa, steps: &[Step], at: usize) -> Option<usize> {
   let three = u64::from(SHIPPED);
   let (store, code) = match steps[at].op {
      Op::Store {
         value: Value::Imm(value),
         ..
      } if value == three => {
         // `REX.W C7 /0 disp8 imm32`, the immediate in the last four bytes.
         (
            at,
            steps[at].at + usize::from(steps[at].len).checked_sub(4)?,
         )
      },
      Op::Imm { reg, value } if value == three => {
         let stored = steps[at + 1..].iter().position(|step| {
            match step.op {
               Op::Store {
                  value: Value::Reg(from),
                  ..
               } => from == reg,
               Op::StorePair { values, .. } => values[1] == reg,
               _ => false,
            }
         })?;
         if steps[at + 1..at + 1 + stored]
            .iter()
            .any(|step| step.writes & (1 << reg) != 0)
         {
            return None;
         }
         (at + 1 + stored, steps[at].at)
      },
      _ => return None,
   };
   // PE arm64 pairs the count with the iterator field before it, `stp x8,
   // x11`.
   let (base, field) = match steps[store].op {
      Op::Store {
         base,
         offset,
         size: 8,
         ..
      } => (base, offset),
      Op::StorePair {
         base,
         offset,
         size: 8,
         ..
      } => (base, offset + 8),
      _ => return None,
   };
   let call = store
      + steps[store..]
         .iter()
         .position(|step| matches!(step.op, Op::Call(_)))?;
   if steps[store + 1..call]
      .iter()
      .any(|step| step.writes & (1 << base) != 0)
   {
      return None;
   }
   // x86-64 stores through the argument register. arm64 points the argument
   // at the iterator, before or after the stores.
   let arg = isa.slot_arg(0)?;
   let start = if base == arg {
      0
   } else {
      let last = steps[..call]
         .iter()
         .rev()
         .find(|step| step.writes & (1 << arg) != 0)?;
      match last.op {
         Op::Offset {
            reg,
            base: from,
            offset,
         } if reg == arg && from == base => offset,
         _ => return None,
      }
   };
   if field <= start {
      return None;
   }
   // PE arm64 lays the iterator out between loading the count and storing
   // it, next to unrelated drop flags.
   let mut laid_out = steps[at..store].iter().any(|step| {
      matches!(step.op, Op::Store { base: to, offset, .. } | Op::StorePair { base: to, offset, .. }
         if to == base && offset == start)
   });
   for step in steps[..at].iter().rev() {
      let offset = match step.op {
         Op::Store {
            base: to, offset, ..
         }
         | Op::StorePair {
            base: to, offset, ..
         } if to == base => offset,
         _ => break,
      };
      if offset < start || offset >= field {
         return None;
      }
      laid_out |= offset == start;
   }
   laid_out.then_some(code)
}

#[cfg(test)]
mod tests {
   use std::{
      borrow::Cow,
      collections::HashMap,
   };

   use phoenix_hook::image::{
      DataHits,
      Format,
      Image,
      Segment,
   };

   use super::{
      MESSAGE_CONTEXT,
      REACT_SHORTCUT,
      REACTION_KIND,
      ReactShortcut,
      kind_passed,
      picker_opened,
      shortcut_entry,
   };
   use crate::index::{
      Isa,
      Step,
      op,
   };

   /// Strings at their own addresses, words at theirs.
   #[derive(Default)]
   struct Memory {
      words:   HashMap<usize, usize>,
      strings: HashMap<usize, Vec<u8>>,
   }

   impl Memory {
      fn word(&self, at: usize) -> Option<usize> {
         self.words.get(&at).copied()
      }

      fn text(&self, at: usize, len: usize) -> Option<Vec<u8>> {
         // Only a read of the string's own length finds it, so a wrong
         // length word fails as it would on the image.
         self.strings.get(&at).filter(|text| text.len() == len).cloned()
      }

      fn put_str(&mut self, slot: usize, at: usize, text: &[u8]) {
         self.words.insert(slot, at);
         self.words.insert(slot + 8, text.len());
         self.strings.insert(at, text.to_vec());
      }
   }

   const ENTRY: usize = 0x1809_d310;
   const ACTION: usize = 0xf53_ec77;
   const KEYS: usize = 0x1809_bde8;

   /// The `MESSAGE_REACT` entry as Linux 2.0.100825 lays it out: the
   /// context, the name, the action's constructor and its two keys.
   fn linux_entry(name: &[u8], context: &[u8], keys: &[&[u8]]) -> Memory {
      let mut memory = Memory::default();
      memory.put_str(ENTRY, 0x29d_5a5a, context);
      memory.put_str(ENTRY + 0x10, 0x29d_5a85, name);
      memory.words.insert(ENTRY + 0x20, ACTION);
      memory.words.insert(ENTRY + 0x28, KEYS);
      memory.words.insert(ENTRY + 0x30, keys.len());
      for (index, key) in keys.iter().enumerate() {
         memory.put_str(KEYS + index * 0x10, 0x262_ed78 + index * 0x100, key);
      }
      memory
   }

   fn read(memory: &Memory) -> Option<ReactShortcut> {
      shortcut_entry(ENTRY + 0x10, &|at| memory.word(at), &|at, len| {
         memory.text(at, len)
      })
   }

   #[test]
   fn the_linux_entry_reads_its_keys_and_action() {
      let memory = linux_entry(REACT_SHORTCUT, MESSAGE_CONTEXT, &[b"plus", b"shift+="]);
      assert_eq!(
         read(&memory),
         Some(ReactShortcut {
            entry:  ENTRY,
            action: ACTION,
            keys:   vec!["plus".to_owned(), "shift+=".to_owned()],
         })
      );
   }

   #[test]
   fn a_longer_name_sharing_the_prefix_is_not_the_entry() {
      // `MESSAGE_REACTION_ADD` and the like start with the same bytes.
      let memory = linux_entry(b"MESSAGE_REACTION", MESSAGE_CONTEXT, &[b"plus"]);
      assert_eq!(read(&memory), None);
   }

   #[test]
   fn another_context_is_not_the_entry() {
      let memory = linux_entry(REACT_SHORTCUT, b"ChatMessageList", &[b"plus"]);
      assert_eq!(read(&memory), None);
   }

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

   #[test]
   fn an_entry_without_keys_or_with_too_many_is_refused() {
      assert_eq!(read(&linux_entry(REACT_SHORTCUT, MESSAGE_CONTEXT, &[])), None);
      let many: Vec<&[u8]> = vec![b"plus"; 9];
      assert_eq!(read(&linux_entry(REACT_SHORTCUT, MESSAGE_CONTEXT, &many)), None);
   }
}
