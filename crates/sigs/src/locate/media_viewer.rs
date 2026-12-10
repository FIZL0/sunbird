//! What opens an avatar in the media viewer, for
//! `phoenix.ui.unlockAvatarViewer`.
//!
//! libdiscord's `avatar_viewer` op, in `ops/media_viewer.rs`, builds a
//! `ViewerStart` holding one `ViewerItem` named `avatar`, with
//! `can_copy_image` and `can_save` off and `hide_media_options` on, where an
//! attachment has them the other way. The runtime hooks the function building
//! it and turns them around once it returns. Where the three flags and the
//! items sit is read from the two types' `Serialize`, which pass each field's
//! address along with its name.
//!
//! A click on an image or video in a message goes another way: the message
//! row calls the app's media viewer `open` with a request, a flag and
//! Discord's window and app. `open` reads the hooks the media viewer crate
//! installs as a global when it starts, and calls the one that opens the
//! viewer. [`message_viewer`] finds `open` from that hooks table.

use phoenix_hook::image::Format;

use crate::{
   Found,
   index::{
      Func,
      Index,
      Isa,
      Op,
      Reg,
      Step,
      Value,
   },
   locate::reactions::LINUX_ONLY,
};

/// The libdiscord file the `avatar_viewer` op panics in.
const OPS: &str = "ops/media_viewer.rs";
/// The avatar item's file name. Windows writes it as a 4-byte and a 2-byte
/// immediate, Linux and macOS copy it from a string literal.
const AVATAR: &[u8] = b"avatar";
const AVAT: u64 = 0x7461_7661;
const AR: u64 = 0x7261;
/// A field only `ViewerItem` names, and one only `ViewerStart` does.
const ITEM_FIELD: &[u8] = b"can_copy_image";
const START_FIELD: &[u8] = b"has_gallery";

/// The function building the avatar's `ViewerStart` and where its flags sit.
#[derive(Clone, Copy, Debug, serde::Serialize, serde::Deserialize)]
pub struct AvatarViewer {
   /// `fn(out: &mut ViewerStart, url, len, animated, options) -> out`.
   pub build:        usize,
   /// Where `ViewerStart` keeps the pointer to its items.
   pub items:        isize,
   /// `ViewerStart::hide_media_options`.
   pub hide_options: isize,
   /// `ViewerItem::can_copy_image`.
   pub copy:         isize,
   /// `ViewerItem::can_save`.
   pub save:         isize,
}

pub fn avatar_viewer(ix: &Index<'_>) -> Found<AvatarViewer> {
   let [copy, save] = fields(ix, ITEM_FIELD, [ITEM_FIELD, b"can_save"])?;
   let [hide_options] = fields(ix, START_FIELD, [b"hide_media_options"])?;
   if save != copy + 1 {
      return Err(format!(
         "ViewerItem keeps can_copy_image at +{copy:#x} and can_save at +{save:#x}"
      ));
   }
   let build = build(ix)?;
   let items = items(ix, &build.flat_steps(), hide_options)?;
   crate::locate::entry_hookable(ix, build.start)?;
   Ok(AvatarViewer {
      build: build.start,
      items,
      hide_options,
      copy,
      save,
   })
}

/// The one function the `avatar_viewer` op calls that names its item
/// `avatar`, which only that op calls.
fn build<'ix>(ix: &'ix Index<'ix>) -> Found<Func<'ix>> {
   let ops = ix.source(OPS);
   let mut found = Vec::<Func<'ix>>::new();
   for op in ops.iter() {
      for callee in op.calls() {
         if found.iter().any(|func| func.start == callee) {
            continue;
         }
         if let Some(func) = ix.function(callee)
            && names_avatar(ix, &func.steps())
         {
            found.push(func);
         }
      }
   }
   let build = match found[..] {
      [one] => one,
      [] => return Err(format!("nothing {OPS} calls names an item \"avatar\"")),
      _ => {
         return Err(format!(
            "{} functions {OPS} calls name an item \"avatar\"",
            found.len()
         ));
      },
   };
   // Another caller would get its items unlocked too.
   let callers = build.callers();
   if callers.len() != 1
      || !callers
         .iter()
         .all(|caller| ops.iter().any(|op| op.start == caller.start))
   {
      return Err(format!(
         "{build:?} has {} callers, not just the avatar_viewer op",
         callers.len()
      ));
   }
   Ok(build)
}

/// Whether `steps` write `avatar` as `avat` and then `ar` right after it, or
/// load the literal to copy it.
fn names_avatar(ix: &Index<'_>, steps: &[Step]) -> bool {
   let copied = steps.iter().any(|step| {
      matches!(step.op, Op::Addr { target, .. }
         if ix.image.read(target, AVATAR.len()) == Some(AVATAR))
   });
   copied
      || steps.windows(2).any(|pair| {
         matches!(
            (pair[0].op, pair[1].op),
            (
               Op::Store { value: Value::Imm(AVAT), base, offset, size: 4 },
               Op::Store { value: Value::Imm(AR), base: next, offset: after, size: 2 },
            ) if next == base && after == offset + 4
         )
      })
}

/// Where the built `ViewerStart` keeps its items: the field the allocation
/// holding them is stored in, on the register that also gets the flags around
/// `hide_media_options` as an immediate and keeps its value between the two
/// stores.
fn items(ix: &Index<'_>, steps: &[Step], hide_options: isize) -> Found<isize> {
   let covers =
      |offset: isize, size: u8| (offset..offset + isize::from(size)).contains(&hide_options);
   let mut starts = steps.iter().enumerate().filter_map(|(at, step)| {
      let Op::Store {
         value,
         base,
         offset,
         size,
      } = step.op
      else {
         return None;
      };
      let immediate = match value {
         Value::Imm(_) => true,
         // arm64 has no store of an immediate, so it goes through a register.
         Value::Reg(reg) => {
            steps[..at]
               .iter()
               .rfind(|step| step.writes & 1 << reg != 0)
               .is_some_and(|step| matches!(step.op, Op::Imm { .. }))
         },
      };
      (immediate && size <= 2 && covers(offset, size)).then_some((at, base))
   });
   let (flags, start) = match (starts.next(), starts.next()) {
      (Some(start), None) => start,
      (None, _) => return Err("nothing writes the ViewerStart's flags".to_owned()),
      (Some(_), Some(_)) => return Err("the ViewerStart's flags are written twice".to_owned()),
   };
   let ret = ix.isa.ret();
   let mut stored = Vec::new();
   for (at, step) in steps.iter().enumerate() {
      let (base, slots) = match step.op {
         Op::Store {
            value: Value::Reg(value),
            base,
            offset,
            size: 8,
         } => (base, [Some((value, offset)), None]),
         Op::StorePair {
            values: [first, second],
            base,
            offset,
            size: 8,
         } => (base, [Some((first, offset)), Some((second, offset + 8))]),
         _ => continue,
      };
      let (first, last) = (at.min(flags), at.max(flags));
      let kept = steps[first + 1..last]
         .iter()
         .all(|step| step.writes & 1 << start == 0);
      if base != start || !kept {
         continue;
      }
      for (value, offset) in slots.into_iter().flatten() {
         if returned(&steps[..at], value, ret) {
            stored.push(offset);
         }
      }
   }
   match stored[..] {
      [items] => Ok(items),
      _ => {
         Err(format!(
            "the ViewerStart gets {} allocations stored, not one",
            stored.len()
         ))
      },
   }
}

/// Whether `reg` holds what a call in `before` returned in `ret`, directly or
/// through moves. A register other than `ret` that a call leaves alone is one
/// the callee saves.
fn returned(before: &[Step], mut reg: Reg, ret: Reg) -> bool {
   for step in before.iter().rev() {
      if matches!(step.op, Op::Call(_)) && reg == ret {
         return true;
      }
      if step.writes & 1 << reg == 0 {
         continue;
      }
      let Op::Move { dst, src } = step.op else {
         return false;
      };
      if dst != reg {
         return false;
      }
      reg = src;
   }
   false
}

/// The offsets the `Serialize` loading `anchor` passes with each of `names`:
/// the field's address is set up as the fourth argument between the calls
/// around the load of its name as the second, and kept until the call.
fn fields<const N: usize>(ix: &Index<'_>, anchor: &[u8], names: [&[u8]; N]) -> Found<[isize; N]> {
   let what = String::from_utf8_lossy(anchor);
   let mut sites = Vec::new();
   for hit in ix.text(anchor) {
      sites.extend(ix.loads_of(hit..hit + 1).into_iter().map(|(site, _)| site));
   }
   let mut funcs = sites.iter().filter_map(|&site| ix.function(site));
   let serialize = match (funcs.next(), funcs.next()) {
      (Some(func), None) => func,
      (None, _) => return Err(format!("nothing loads {what}")),
      (Some(_), Some(_)) => return Err(format!("{} sites load {what}", sites.len())),
   };
   let (Some(name_reg), Some(field_reg)) = (ix.isa.arg(1), ix.isa.arg(3)) else {
      return Err("no argument registers".to_owned());
   };
   let steps = serialize.steps();
   let mut offsets = [0; N];
   for (slot, name) in offsets.iter_mut().zip(names) {
      let shown = String::from_utf8_lossy(name);
      let loaded = steps.iter().position(|step| {
         matches!(step.op, Op::Addr { reg, target } if reg == name_reg
            && ix.image.read(target, name.len()) == Some(name))
      });
      let Some(loaded) = loaded else {
         return Err(format!("{serialize:?} doesn't name {shown}"));
      };
      let is_call = |step: &Step| matches!(step.op, Op::Call(_));
      let from = steps[..loaded]
         .iter()
         .rposition(is_call)
         .map_or(0, |call| call + 1);
      let to = steps[loaded..]
         .iter()
         .position(is_call)
         .map_or(steps.len(), |call| loaded + call);
      let mut found = (from..to).filter_map(|at| {
         match steps[at].op {
            Op::Offset { reg, offset, .. } if reg == field_reg => Some((at, offset)),
            _ => None,
         }
      });
      let (Some((set, offset)), None) = (found.next(), found.next()) else {
         return Err(format!(
            "{serialize:?} passes no single address with {shown}"
         ));
      };
      if steps[set + 1..to]
         .iter()
         .any(|step| step.writes & 1 << field_reg != 0)
      {
         return Err(format!(
            "{serialize:?} changes the address it passes with {shown}"
         ));
      }
      *slot = offset;
   }
   Ok(offsets)
}

/// The media viewer crate's start, which installs the app's hooks.
const VIEWER_START: &str = "discord-desktop-media-viewer/src/lib.rs";
/// The file of the hook that opens the viewer.
const VIEWER_OPEN: &str = "discord-desktop-media-viewer/src/viewer/open.rs";
/// How many pointers of a table passed at the start are read for that hook.
const TABLE_WORDS: usize = 16;

/// What a click on an image or video in a message calls to open the media
/// viewer.
///
/// Seen live on Linux 2.0.100825: the message row called `open`
/// twice per click, with the flag 1 and then 0, and `open` called `hook`
/// with the same four arguments. Those prepare the viewer; on the release the
/// row called `show`, which opened it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct MessageViewer {
   /// `fn(request: &mut MediaViewerRequest, flag: bool, window: &mut Window,
   /// cx: &mut App)`. It moves the 0x60-byte request out of the pointer, and
   /// drops it when no hooks are installed. A message's media is request
   /// kind `0x8000_0000_0000_0000` in its first word, a 0x18-byte media
   /// reference at +0x8, the channel id at +0x20, the message id at +0x28 and
   /// no message at +0x30.
   pub open: usize,
   /// The media viewer's hook that `open` calls.
   pub hook: usize,
   /// Where the hooks table keeps `hook`.
   pub slot: isize,
   /// `fn(request: &mut MediaViewerRequest, items: &mut Vec<_>, window:
   /// &mut Window, cx: &mut App) -> bool`, which opens the viewer: the row
   /// calls it on the click's release, with the same request as `open` and
   /// the message's gallery items (0x80 bytes each), or an empty `Vec` when
   /// the media is not among them. It moves both out of their pointers and
   /// returns whether the viewer opened. It calls the hooks' first slot.
   pub show: usize,
}

/// Where the hooks table keeps the function `show` calls.
const SHOW_SLOT: isize = 0;

/// The app's media viewer `open` and the hook it calls.
///
/// The media viewer's start passes a table to a global's setter that holds a
/// function from [`VIEWER_OPEN`]: that is the hook. `open` is the one function
/// that calls a reader of the global and then loads the hook's slot from the
/// copy the reader wrote.
pub fn message_viewer(ix: &Index<'_>) -> Found<MessageViewer> {
   if ix.image.format != Format::Elf {
      return Err(LINUX_ONLY.to_owned());
   }
   let hooks = ix.source(VIEWER_OPEN);
   let is_hook = |addr: usize| hooks.iter().any(|func| func.start == addr);
   let width = ix.image.pointer_width;
   let mut installs = Vec::new();
   let passed = ix
      .source(VIEWER_START)
      .iter()
      .flat_map(|start| tables_passed(ix.isa, &start.steps()))
      .collect::<Vec<_>>();
   for &(setter, table) in &passed {
      // A table ends where the next one passed starts.
      let end = passed
         .iter()
         .map(|&(_, other)| other)
         .filter(|&other| other > table)
         .min()
         .unwrap_or(usize::MAX);
      if let Some((slot, hook)) =
         hook_slot(|at| ix.image.read_usize(at), table..end, width, is_hook)
      {
         installs.push((setter, slot, hook));
      }
   }
   installs.sort_unstable();
   installs.dedup();
   let [(setter, slot, hook)] = installs[..] else {
      return Err(format!(
         "{} hooks tables hold a function from {VIEWER_OPEN}: {installs:x?}",
         installs.len()
      ));
   };
   let global = ix
      .func(setter)?
      .flat_steps()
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
      .ok_or_else(|| format!("the hooks setter {setter:#x} loads no type id"))?;
   let readers = ix
      .loaders(global..global + 1)
      .filter(|func| func.start != setter)
      .callers();
   let open = readers
      .callers()
      .filter(|func| {
         let steps = func.steps();
         readers
            .iter()
            .any(|reader| reads_slot(ix.isa, &steps, reader.start, slot))
      })
      .one("media viewer open")?;
   // The hooks' first slot is the one every reader also tests for the hooks
   // being installed, but only `show` loads it to call it.
   let show = readers
      .callers()
      .filter(|func| {
         let steps = func.steps();
         func.start != open.start
            && readers
               .iter()
               .any(|reader| reads_slot(ix.isa, &steps, reader.start, SHOW_SLOT))
      })
      .one("media viewer show")?;
   Ok(MessageViewer {
      open: open.start,
      hook,
      slot,
      show: show.start,
   })
}

/// Each call in `steps` with the address its second argument was last set to
/// before it, as `(callee, address)`.
fn tables_passed(isa: Isa, steps: &[Step]) -> Vec<(usize, usize)> {
   let Some(arg) = isa.arg(1) else {
      return Vec::new();
   };
   let mut passed = Vec::new();
   for (at, step) in steps.iter().enumerate() {
      let Op::Call(callee) = step.op else {
         continue;
      };
      let set = steps[..at]
         .iter()
         .rev()
         .take_while(|step| !matches!(step.op, Op::Call(_)))
         .find(|step| step.writes & (1 << arg) != 0);
      if let Some(Step {
         op: Op::Addr { reg, target },
         ..
      }) = set
         && *reg == arg
      {
         passed.push((callee, *target));
      }
   }
   passed
}

/// The one pointer of the first [`TABLE_WORDS`] words of `table` that
/// `is_hook`, as `(offset, function)`.
fn hook_slot(
   read: impl Fn(usize) -> Option<usize>,
   table: std::ops::Range<usize>,
   width: usize,
   is_hook: impl Fn(usize) -> bool,
) -> Option<(isize, usize)> {
   let mut found = (0..TABLE_WORDS).filter_map(|word| {
      let offset = word * width;
      let at = table.start.checked_add(offset)?;
      if at.checked_add(width)? > table.end {
         return None;
      }
      let func = read(at).filter(|&func| is_hook(func))?;
      Some((isize::try_from(offset).ok()?, func))
   });
   match (found.next(), found.next()) {
      (Some(one), None) => Some(one),
      _ => None,
   }
}

/// Whether `steps` call `reader` with a place to write into as the first
/// argument and then load the pointer at `slot` of that place.
fn reads_slot(isa: Isa, steps: &[Step], reader: usize, slot: isize) -> bool {
   const REACH: usize = 12;
   let Some(arg) = isa.arg(0) else {
      return false;
   };
   steps.iter().enumerate().any(|(at, step)| {
      if step.op != Op::Call(reader) {
         return false;
      }
      let set = steps[..at]
         .iter()
         .rev()
         .take_while(|step| !matches!(step.op, Op::Call(_)))
         .find(|step| step.writes & (1 << arg) != 0);
      let (base, start) = match set.map(|step| step.op) {
         Some(Op::Move { dst, src }) if dst == arg => (src, 0),
         Some(Op::Offset { reg, base, offset }) if reg == arg => (base, offset),
         _ => return false,
      };
      steps[at + 1..]
         .iter()
         .take(REACH)
         .take_while(|step| !matches!(step.op, Op::Call(_)))
         .any(|step| {
            matches!(step.op, Op::Load { base: from, offset, size: 8, .. }
               if from == base && offset == start + slot)
         })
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
      hook_slot,
      reads_slot,
      tables_passed,
   };
   use crate::index::{
      Isa,
      Step,
      op,
   };

   const X86: Isa = Isa::X86_64 { win64: false };
   const BASE: usize = 0x1000;
   /// The function called, past the code.
   const CALLEE: usize = 0x2000;

   /// `code` decoded as x86-64 at [`BASE`], in an image padded with `int3`
   /// past [`CALLEE`] so calls to it land in code.
   fn steps_of(code: &[u8]) -> Vec<Step> {
      let mut bytes = code.to_vec();
      bytes.resize(CALLEE + 0x10 - BASE, 0xCC);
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

   /// `call CALLEE` placed after `before` bytes of code.
   fn call_after(before: usize) -> Vec<u8> {
      let next = BASE + before + 5;
      let rel = i32::try_from(CALLEE.cast_signed() - next.cast_signed()).unwrap();
      [&[0xE8][..], &rel.to_le_bytes()[..]].concat()
   }

   /// `lea reg, [rip + d]` placed after `before` bytes, loading `target`.
   fn lea_after(before: usize, modrm: u8, target: usize) -> Vec<u8> {
      let next = BASE + before + 7;
      let rel = i32::try_from(target.cast_signed() - next.cast_signed()).unwrap();
      [&[0x48, 0x8D, modrm][..], &rel.to_le_bytes()[..]].concat()
   }

   const TABLE: usize = 0x1800;

   #[test]
   fn the_start_passes_its_table_to_the_setter() {
      // As Linux 2.0.100825's media viewer start opens: `mov rbx, rdi`,
      // `lea rsi, [table]`, `lea rdx, [location]`, `call setter`.
      let mut code = vec![0x53, 0x48, 0x89, 0xFB];
      code.extend(lea_after(code.len(), 0x35, TABLE));
      code.extend(lea_after(code.len(), 0x15, 0x1900));
      code.extend(call_after(code.len()));
      assert_eq!(tables_passed(X86, &steps_of(&code)), [(CALLEE, TABLE)]);
   }

   #[test]
   fn a_second_argument_changed_after_the_table_is_no_table() {
      let mut code = lea_after(0, 0x35, TABLE);
      code.extend([0x48, 0x89, 0xDE]); // mov rsi, rbx
      code.extend(call_after(code.len()));
      assert_eq!(tables_passed(X86, &steps_of(&code)), []);
   }

   const HOOK: usize = 0xee3_86c8;

   /// The table's words, and nothing readable past its last.
   fn table_read(at: usize) -> Option<usize> {
      match at - TABLE {
         0x40 => Some(HOOK),
         0x48 => Some(0x1234),
         0x50.. => None,
         _ => Some(0),
      }
   }

   #[test]
   fn the_hook_is_found_in_its_slot() {
      let is_hook = |func| func == HOOK;
      assert_eq!(
         hook_slot(table_read, TABLE..TABLE + 0x48, 8, is_hook),
         Some((0x40, HOOK))
      );
      // A table that ends before the slot belongs to the next table.
      assert_eq!(hook_slot(table_read, TABLE..TABLE + 0x40, 8, is_hook), None);
      // Two hooks in one table are refused, not guessed.
      let two = |func| func == HOOK || func == 0x1234;
      assert_eq!(hook_slot(table_read, TABLE..TABLE + 0x50, 8, two), None);
   }

   /// Linux 2.0.100825's `open` from where it reads the hooks: `mov rdi,
   /// rsp`, `mov rsi, rcx`, `call reader`, `cmp qword [rsp], 0`, `je`, `mov
   /// r8, [rsp + slot]`.
   fn open_code(first: &[u8], slot: u8) -> Vec<u8> {
      let mut code = first.to_vec();
      code.extend([0x48, 0x89, 0xCE]);
      code.extend(call_after(code.len()));
      code.extend([0x48, 0x83, 0x3C, 0x24, 0x00, 0x74, 0x33, 0x4C, 0x8B, 0x44, 0x24, slot]);
      code
   }

   #[test]
   fn open_loads_the_hook_from_what_the_reader_wrote() {
      let mov_rdi_rsp = [0x48, 0x89, 0xE7];
      let steps = steps_of(&open_code(&mov_rdi_rsp, 0x40));
      assert!(reads_slot(X86, &steps, CALLEE, 0x40));
      // Another hook's thunk loads another slot.
      assert!(!reads_slot(X86, &steps, CALLEE, 0x30));
      assert!(!reads_slot(X86, &steps, CALLEE + 1, 0x40));
   }

   #[test]
   fn show_loads_the_first_slot_where_open_only_tests_it() {
      // Linux 2.0.100825's `show`: `lea rdi, [rsp + 0x20]`, `mov rsi, rcx`,
      // `call reader`, `mov r8, [rsp + 0x20]`, `test r8, r8`.
      let mut show = vec![0x48, 0x8D, 0x7C, 0x24, 0x20, 0x48, 0x89, 0xCE];
      show.extend(call_after(show.len()));
      show.extend([0x4C, 0x8B, 0x44, 0x24, 0x20, 0x4D, 0x85, 0xC0]);
      assert!(reads_slot(X86, &steps_of(&show), CALLEE, 0));
      // `open` tests the first slot with `cmp qword [rsp], 0`, which loads
      // nothing.
      let open = open_code(&[0x48, 0x89, 0xE7], 0x40);
      assert!(!reads_slot(X86, &steps_of(&open), CALLEE, 0));
   }

   #[test]
   fn the_copy_may_start_inside_the_frame() {
      let lea_rdi_rsp_8 = [0x48, 0x8D, 0x7C, 0x24, 0x08];
      let steps = steps_of(&open_code(&lea_rdi_rsp_8, 0x48));
      assert!(reads_slot(X86, &steps, CALLEE, 0x40));
      assert!(!reads_slot(X86, &steps, CALLEE, 0x48));
   }
}
