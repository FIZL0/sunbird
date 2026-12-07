//! The chat pane's message commands (reply, edit), which the message menu's
//! items and the row's hover buttons run.

use phoenix_hook::arm64::Insn;

use crate::{
   Found,
   index::{
      Func,
      Index,
      Isa,
      Native,
      Op,
      Step,
      flow::Val,
   },
   locate::regs_of,
   one,
};

/// The menu items' handlers for one command each, and the pane's type.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct PaneCommands {
   /// `fn(pane: &WeakEntity<ChatPaneView>, app: &&mut App, message_id: &u64,
   /// window: &mut Window)`, which upgrades the pane and runs the command
   /// in its update.
   pub reply:     usize,
   pub edit:      usize,
   /// `TypeId::of::<ChatPaneView>()`, which every pane handle carries.
   pub pane_type: [u8; 16],
}

/// `MessageCommand` numbers, as `chat/message_command.rs` matches them.
const REPLY: u64 = 0;
const EDIT: u64 = 1;

/// `chat/message_command.rs` runs a command on the pane. Its one caller is
/// the runner, and the runner's busiest caller the shim every menu item's
/// update callback calls with the command in `edx`:
///
/// ```text
/// callback: ..; pcmpeqb xmm0, [pane TypeId]; ..; mov dl, command; call shim
/// thunk:    jmp callback          (the callback's vtable `call_once`)
/// handler:  ..; lea rax, [vtable]; ..; call update_entity
/// ```
pub fn pane_commands(ix: &Index<'_>) -> Found<PaneCommands> {
   // 2.0.100825 moved the command's body into `app-api/src/chat.rs`; only a
   // helper it calls still panics in `message_command.rs`, so the body is
   // that helper's one caller there.
   let helpers = ix.source("message_command.rs");
   let bodies = helpers
      .iter()
      .filter_map(|func| func.callers().one("").ok())
      .chain(helpers.iter().copied())
      .collect::<Vec<_>>();
   let mut runner = bodies
      .iter()
      .filter_map(|func| func.callers().one("").ok())
      .filter(|runner| runner.callers().iter().count() >= 2)
      .collect::<Vec<_>>();
   runner.sort_unstable_by_key(|func| func.start);
   runner.dedup_by_key(|func| func.start);
   let [runner] = runner.as_slice() else {
      return Err(format!("message command runners: {runner:?}"));
   };
   let shim = runner
      .callers()
      .iter()
      .max_by_key(|func| func.flat_callers().iter().count())
      .copied()
      .ok_or("message command runner has no callers")?;
   let callbacks = shim.flat_callers();
   let callback = |command| {
      let found = callbacks
         .iter()
         .filter(|func| passes(ix, func, shim.start, command))
         .collect::<Vec<_>>();
      match found.as_slice() {
         [func] => Ok(**func),
         funcs => Err(format!("message command {command} callbacks: {funcs:?}")),
      }
   };
   let (reply, edit) = (callback(REPLY)?, callback(EDIT)?);
   let pane_type = pane_type(ix, &edit)?;
   if pane_type != self::pane_type(ix, &reply)? {
      return Err("reply and edit check different pane types".to_owned());
   }
   let (reply, edit) = (handler(ix, &reply)?, handler(ix, &edit)?);
   // The numbers are the enum's order, so the menu's own items confirm them.
   for (id, handler) in [(&b"reply"[..], reply), (b"edit", edit)] {
      if !menu_item_runs(ix, id, handler) {
         return Err(format!(
            "the menu's {:?} item does not run {handler:#x}",
            String::from_utf8_lossy(id)
         ));
      }
   }
   Ok(PaneCommands {
      reply,
      edit,
      pane_type,
   })
}

/// Whether `MessageContextMenu` builds its item with id `id` around a click
/// handler that calls `handler`. The builder makes each item, then names it:
///
/// ```text
/// call item_ctor; ..; lea r8, ["reply"]; mov r9d, 5; call with_id
/// ```
///
/// and the constructor, a few small calls down, loads the click closure's
/// vtable, whose `call` slot calls the handler.
fn menu_item_runs(ix: &Index<'_>, id: &[u8], handler: usize) -> bool {
   let named = |target: usize| ix.image.read(target, id.len()) == Some(id);
   let builders = ix
      .literal(b"MessageContextMenu")
      .filter(|func| func.size() > 0x1000);
   let built_here = builders.iter().any(|builder| {
      // arm64 can set the length in an outlined stub.
      let steps = builder.flat_steps();
      steps.iter().enumerate().any(|(at, step)| {
         let Op::Addr { target, .. } = step.op else {
            return false;
         };
         // x86 loads the length after the address, arm64 may before.
         let length =
            |step: &Step| matches!(step.op, Op::Imm { value, .. } if value == id.len() as u64);
         let sized = steps[at + 1..].iter().take(6).any(length)
            || steps[..at].iter().rev().take(6).any(length);
         if !named(target) || !sized {
            return false;
         }
         let Some(ctor) = steps[..at].iter().rev().take(16).find_map(|step| {
            match step.op {
               Op::Call(callee) => Some(callee),
               _ => None,
            }
         }) else {
            return false;
         };
         ctor_runs(ix, ctor, handler)
      })
   });
   built_here
      || builders
         .iter()
         .any(|builder| action_runs(ix, builder, id, handler))
}

/// Whether the item constructor `ctor`, a few small calls down, loads a
/// click closure vtable whose `call` slot calls `handler`.
fn ctor_runs(ix: &Index<'_>, ctor: usize, handler: usize) -> bool {
   const SLOTS: [usize; 3] = [0x18, 0x20, 0x28];
   const DEPTH: usize = 3;
   const SMALL: usize = 0x200;
   let mut frontier = vec![ctor];
   for _ in 0..DEPTH {
      let funcs = frontier
         .iter()
         .filter_map(|&addr| ix.function(addr))
         .filter(|func| func.size() <= SMALL)
         .collect::<Vec<_>>();
      let calls_handler = funcs.iter().flat_map(Func::steps).any(|step| {
         let Op::Addr { target, .. } = step.op else {
            return false;
         };
         SLOTS.iter().any(|slot| {
            ix.image
               .read_usize(target + slot)
               .and_then(|call| ix.function(call))
               .is_some_and(|call| call.calls().contains(&handler))
         })
      });
      if calls_handler {
         return true;
      }
      frontier = funcs.iter().flat_map(Func::calls).collect();
   }
   false
}

/// [`menu_item_runs`] for 2.0.100825, whose builder hands the message's
/// actions to an items function that builds each by its kind:
///
/// ```text
/// mov esi, kind; call label_of; ..; call item_ctor; ..
/// mov edi, kind; call id_of; ..; call with_id
/// ```
///
/// `id_of` is a jump table whose case for each kind returns its id, so the
/// id names the kind, and the kind the constructor called after its label.
fn action_runs(ix: &Index<'_>, builder: &Func<'_>, id: &[u8], handler: usize) -> bool {
   const ITEMS: usize = 0x800;
   let Some(kind_arg) = ix.isa.arg(1) else {
      return false;
   };
   let items = builder
      .calls()
      .into_iter()
      .filter_map(|callee| ix.function(callee))
      .filter(|func| func.size() > ITEMS)
      .collect::<Vec<_>>();
   items.iter().any(|items| {
      let Some(kind) = items
         .calls()
         .into_iter()
         .filter_map(|callee| ix.function(callee))
         .find_map(|id_of| case_naming(ix, &id_of, id))
      else {
         return false;
      };
      let steps = items.flat_steps();
      let regs = regs_of(ix, &steps);
      let call_sites = steps
         .iter()
         .enumerate()
         .filter_map(|(at, step)| {
            match step.op {
               Op::Call(callee) => Some((at, callee)),
               _ => None,
            }
         })
         .collect::<Vec<_>>();
      call_sites.windows(2).any(|pair| {
         let [(at, _), (_, ctor)] = *pair else {
            return false;
         };
         regs[at][usize::from(kind_arg)] == Val::Imm(kind) && ctor_runs(ix, ctor, handler)
      })
   })
}

/// The kind whose case in the x86 jump table `id_of` returns `id`:
///
/// ```text
/// movzx eax, dil; lea rcx, [table]; movsxd rax, [rcx+rax*4]; add rax, rcx; jmp rax
/// case: push len; pop rdx; lea rax, [id]; ret
/// ```
fn case_naming(ix: &Index<'_>, id_of: &Func<'_>, id: &[u8]) -> Option<u64> {
   const CASES: usize = 64;
   const SMALL: usize = 0x400;
   if !matches!(ix.isa, Isa::X86_64 { .. }) || id_of.size() > SMALL {
      return None;
   }
   let steps = id_of.steps();
   let table = steps.iter().take(4).find_map(|step| {
      match step.op {
         Op::Addr { target, .. } => Some(target),
         _ => None,
      }
   })?;
   let named = |case: usize| {
      let Some(at) = steps.iter().position(|step| step.at == case) else {
         return false;
      };
      let body = &steps[at..steps.len().min(at + 4)];
      let sized = body
         .iter()
         .any(|step| matches!(step.op, Op::Imm { value, .. } if value == id.len() as u64));
      let names = body.iter().any(|step| {
         matches!(step.op, Op::Addr { target, .. } if ix.image.read(target, id.len()) == Some(id))
      });
      sized && names
   };
   (0..CASES).find_map(|kind| {
      let offset = isize::try_from(ix.image.read_u32(table + 4 * kind)?.cast_signed()).ok()?;
      let case = table.checked_add_signed(offset)?;
      ((id_of.start..id_of.end).contains(&case) && named(case)).then_some(kind as u64)
   })
}

/// Whether `func` calls `shim` with `command` in the second argument. A
/// short arm64 shim is inlined into the flattened steps, which then reach
/// its first instruction in place of the call.
fn passes(ix: &Index<'_>, func: &Func<'_>, shim: usize, command: u64) -> bool {
   let Some(arg) = ix.isa.arg(1) else {
      return false;
   };
   let steps = func.flat_steps();
   steps.iter().enumerate().any(|(at, step)| {
      (step.op == Op::Call(shim) || step.at == shim)
         && steps[..at].iter().rev().take(6).find_map(|step| {
            match step.op {
               Op::Imm { reg, value } if reg == arg => Some(value == command),
               _ if step.writes & (1 << arg) != 0 => Some(false),
               _ => None,
            }
         }) == Some(true)
   })
}

/// The 16 bytes the callback compares the pane's type with.
fn pane_type(ix: &Index<'_>, callback: &Func<'_>) -> Found<[u8; 16]> {
   if ix.isa == Isa::Aarch64 {
      return built_type(ix, callback);
   }
   let target = callback
      .steps()
      .iter()
      .find_map(|step| {
         match step.op {
            Op::Global {
               target,
               store: false,
            } => Some(target),
            _ => None,
         }
      })
      .ok_or("pane command callback reads no type")?;
   ix.image
      .read(target, 16)
      .and_then(|bytes| bytes.try_into().ok())
      .ok_or_else(|| "pane type unreadable".to_owned())
}

/// The handler loading the closure vtable whose `call_mut` is `callback`
/// (its `call_once` is a jump to it).
fn handler(ix: &Index<'_>, callback: &Func<'_>) -> Found<usize> {
   const CALL_MUT: usize = 0x20;
   let vtables = ix
      .image
      .pointers_to(callback.start)
      .into_iter()
      .filter_map(|slot| slot.checked_sub(CALL_MUT))
      .filter(|&vtable| {
         ix.image
            .read_usize(vtable + 0x10)
            .is_some_and(|align| align.is_power_of_two() && align <= 16)
      })
      .collect::<Vec<_>>();
   let vtable = match vtables.as_slice() {
      [vtable] => *vtable,
      vtables => return Err(format!("pane command vtables: {vtables:x?}")),
   };
   ix.loaders(vtable..vtable + 1)
      .one("pane command handler")
      .map(|func| func.start)
}

/// The pane type an arm64 callback builds as two `movz` + three `movk`
/// halves. The compare doesn't order them, so the order is the one whose 16
/// bytes the image also keeps as data.
fn built_type(ix: &Index<'_>, callback: &Func<'_>) -> Found<[u8; 16]> {
   let mut regs = [(0u64, 0u8); 32];
   let mut halves = Vec::new();
   for step in callback.flat_steps() {
      match step.native {
         Native::Arm64(Insn::MovZ {
            rd,
            imm,
            wide: true,
         }) => regs[usize::from(rd)] = (imm, 1),
         Native::Arm64(Insn::MovK {
            rd,
            imm,
            shift,
            wide: true,
         }) => {
            let (value, set) = &mut regs[usize::from(rd)];
            *value = *value & !(0xFFFF << shift) | u64::from(imm) << shift;
            *set += 1;
            if *set == 4 {
               halves.push(*value);
            }
         },
         _ => {
            for (reg, slot) in regs.iter_mut().enumerate() {
               if step.writes & 1 << reg != 0 {
                  *slot = (0, 0);
               }
            }
         },
      }
   }
   let mut types = Vec::new();
   for &low in &halves {
      for &high in halves.iter().filter(|&&high| high != low) {
         let mut bytes = [0; 16];
         bytes[..8].copy_from_slice(&low.to_le_bytes());
         bytes[8..].copy_from_slice(&high.to_le_bytes());
         if !ix.text(&bytes).is_empty() {
            types.push(bytes);
         }
      }
   }
   types.sort_unstable();
   types.dedup();
   one("pane type", &types)
}
