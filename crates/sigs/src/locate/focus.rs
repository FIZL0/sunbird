//! Phoenix's jump sections, for `ui.focus-list`, which puts the keyboard
//! focus in the server list, the channel list or the member list.
//!
//! F6 and Shift+F6 (`focus_jump_section::JumpNext` and `JumpPrev`) move the
//! focus to the next or previous jump section of the window: the title bar,
//! the server list, the channel or DM list, the account panel, the chat and
//! the member list. Each lands on the section's own focus stop, so in a list
//! it rings a row (the open channel, a server) without opening it; Up and
//! Down then move the ring and Return opens the ringed row.
//!
//! Both end in one function, `(forward: bool, &mut Window, &mut App) ->
//! bool`, in `mana-gpui`'s `focus_jump_section.rs`. It gathers the window's
//! sections (`(out, &Window, &App)`, a vector of 0x38-byte sections or
//! `cap == usize::MAX` for none), asks each in turn whether it holds the focus
//! (through a pointer to `FocusHandle::contains_focused`, `(&section, &Window,
//! &App) -> bool`, a section starting with its focus handle), focuses the one
//! after (or before) it, or the first when none does, and drops the vector.
//!
//! The gathering finds no sections while the window state (`mana-foundation`'s
//! `window_state.rs`) has keyboard navigation off, as it is once the pointer
//! or a closed page moved the focus. `focus_memory.rs` turns it on and off
//! (`(on: bool, &mut Window, &mut App)`): both it and the gathering first read
//! the flag through one getter, which tells the setter from the file's other
//! functions.

use phoenix_hook::image::Format;

use crate::{
   Found,
   index::{
      Index,
      Op,
   },
};

/// Why a build other than Linux reports no jump: only the Linux build has
/// been read, and the runtime calls the gathering on its own.
pub const LINUX_ONLY: &str = "Linux only";

/// The source file of the jump sections, named by the jump's index panics.
pub const SOURCE: &str = "mana-gpui/src/components/focus_jump_section.rs";

/// Smaller functions naming the file are its panic stubs (95 to 153 bytes on
/// the Linux build of 2026-10-15); the jump is 545 bytes there.
const LEAST_BYTES: usize = 0x100;
const MOST_BYTES: usize = 0x800;

/// How far into the jump its sections are gathered: the first call.
const HEAD: usize = 16;

/// The source file of the keyboard navigation setter, named by its panics.
pub const FOCUS_MEMORY: &str = "mana-gpui/src/components/focus_memory.rs";

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct FocusJump {
   /// `(forward: bool, &mut Window, &mut App) -> bool`, what F6 and Shift+F6
   /// run.
   pub jump:     usize,
   /// `(out: &mut Vec<Section>, &Window, &App)`, the window's sections in F6
   /// order; `out`'s capacity is `usize::MAX` when there are none.
   pub sections: usize,
   /// The slot holding `(&Section, &Window, &App) -> bool`, whether the
   /// section holds the focus.
   pub holds:    usize,
   /// `(&mut Vec<Section>)`, which drops the sections.
   pub drop:     usize,
   /// `(on: bool, &mut Window, &mut App)`, which turns the window's keyboard
   /// navigation on or off; the gathering finds nothing while it is off.
   pub keyboard: usize,
}

pub fn focus_jump(ix: &Index<'_>) -> Found<FocusJump> {
   if ix.image.format != Format::Elf {
      return Err(LINUX_ONLY.to_owned());
   }
   let forward = ix.isa.arg(0).ok_or("no first argument register")?;
   let found = ix
      .source(SOURCE)
      .filter(|func| (LEAST_BYTES..=MOST_BYTES).contains(&func.size()))
      .filter(|func| {
         // The jump keeps `forward` for after it gathers the sections.
         func
            .head(HEAD)
            .iter()
            .any(|step| matches!(step.op, Op::Move { src, .. } if src == forward))
      });
   let jump = found.one("focus jump section's jump")?;
   let calls = jump.calls_at();
   let &(_, sections) = calls.first().ok_or("the jump calls nothing")?;
   // The section check is called through a slot the jump loads once, before
   // its loop.
   let holds = jump
      .steps()
      .iter()
      .find_map(|step| {
         match step.op {
            Op::Global { target, store: false } => Some(target),
            _ => None,
         }
      })
      .ok_or("the jump loads no section check")?;
   // The vector is dropped on each way out: the jump's most called callee.
   let mut counts = std::collections::BTreeMap::<usize, usize>::new();
   for &(_, callee) in &calls {
      *counts.entry(callee).or_default() += 1;
   }
   let most = counts.values().copied().max().unwrap_or(0);
   let drops = counts
      .iter()
      .filter(|&(&callee, &count)| count == most && callee != sections)
      .map(|(&callee, _)| callee)
      .collect::<Vec<_>>();
   let drop = crate::one("the jump's drop of its sections", &drops)?;
   // The gathering first reads whether keyboard navigation is on; of
   // focus_memory.rs's functions, only the setter reads it first too.
   let gathering = ix.function(sections).ok_or("the gathering is no function")?;
   let &flag = gathering.calls().first().ok_or("the gathering calls nothing")?;
   let keyboard = ix
      .source(FOCUS_MEMORY)
      .filter(|func| func.calls().first() == Some(&flag))
      .one("keyboard navigation setter")?
      .start;
   Ok(FocusJump {
      jump: jump.start,
      sections,
      holds,
      drop,
      keyboard,
   })
}
