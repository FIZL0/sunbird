//! What opens an image or video of a message in the media viewer.
//!
//! A click on one calls the app's media viewer `open` with a request, a flag
//! and Discord's window and app. `open` reads the hooks the media viewer crate
//! installs as a global when it starts, and calls the one that opens the
//! viewer. [`message_viewer`] finds `open` from that hooks table. (An avatar
//! opens another way: see `media_viewer`.)

use phoenix_hook::image::Format;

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
/// argument and then load the pointer at `slot` of that place. The place is
/// followed when the stack pointer moves: from 2.0.101652 another hook's thunk
/// makes room for its stack arguments first, and then loads its own argument
/// from where the first slot was.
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
      let mut start = start;
      for step in steps[at + 1..]
         .iter()
         .take(REACH)
         .take_while(|step| !matches!(step.op, Op::Call(_)))
      {
         if matches!(step.op, Op::Load { base: from, offset, size: 8, .. }
            if from == base && offset == start + slot)
         {
            return true;
         }
         if step.writes & (1 << base) != 0 {
            return false;
         }
         // `writes` leaves the stack pointer out, and a `sub` or `push` moves
         // it away from the place.
         if let Some((moved, by)) = step.writeback
            && moved == base
         {
            start -= by;
         }
      }
      false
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
      SHOW_SLOT,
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
         guard_dispatch:  None,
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
   fn show_is_told_from_a_thunk_reading_its_own_argument() {
      // Linux 2.0.101652's `show`, 0x12b8b0bc: `lea rdi, [rsp + 0x20]`,
      // `mov rsi, rcx`, `call reader`, `mov r8, [rsp + 0x20]`,
      // `test r8, r8`.
      let mut show = vec![0x48, 0x8D, 0x7C, 0x24, 0x20, 0x48, 0x89, 0xCE];
      show.extend(call_after(show.len()));
      show.extend([0x4C, 0x8B, 0x44, 0x24, 0x20, 0x4D, 0x85, 0xC0]);
      // Its thunk at 0x12b895ae, which calls the hook at +0x28: `lea rdi,
      // [rsp + 0x10]`, `call reader`, `cmp qword [rsp + 0x10], 0`, `je`,
      // `sub rsp, 8`, five register moves, `mov r9, [rsp + 0x10]`. That last
      // load is the argument it kept at `[rsp + 8]` before the `sub`.
      let mut thunk = vec![0x48, 0x8D, 0x7C, 0x24, 0x10];
      thunk.extend(call_after(thunk.len()));
      thunk.extend([0x48, 0x83, 0x7C, 0x24, 0x10, 0x00, 0x74, 0x50]);
      thunk.extend([0x48, 0x83, 0xEC, 0x08]);
      thunk.extend([0x4C, 0x89, 0xE7, 0x48, 0x89, 0xEE, 0x4C, 0x89, 0xEA]);
      thunk.extend([0x4C, 0x89, 0xF9, 0x4D, 0x89, 0xF0]);
      thunk.extend([0x4C, 0x8B, 0x4C, 0x24, 0x10]);
      let found = [("thunk", thunk), ("show", show)]
         .into_iter()
         .filter(|(_, code)| reads_slot(X86, &steps_of(code), CALLEE, SHOW_SLOT))
         .map(|(name, _)| name)
         .collect::<Vec<_>>();
      assert_eq!(found, ["show"]);
   }

   #[test]
   fn the_place_is_followed_when_the_stack_pointer_moves() {
      // `lea rdi, [rsp + 0x10]`, `call reader`, `sub rsp, 8`, `push rbx`,
      // `mov r9, [rsp + 0x20]`: the place is 0x10 further up by then.
      let mut code = vec![0x48, 0x8D, 0x7C, 0x24, 0x10];
      code.extend(call_after(code.len()));
      code.extend([0x48, 0x83, 0xEC, 0x08, 0x53, 0x4C, 0x8B, 0x4C, 0x24, 0x20]);
      let steps = steps_of(&code);
      assert!(reads_slot(X86, &steps, CALLEE, 0));
      assert!(!reads_slot(X86, &steps, CALLEE, 0x10));
   }

   #[test]
   fn the_copy_may_start_inside_the_frame() {
      let lea_rdi_rsp_8 = [0x48, 0x8D, 0x7C, 0x24, 0x08];
      let steps = steps_of(&open_code(&lea_rdi_rsp_8, 0x48));
      assert!(reads_slot(X86, &steps, CALLEE, 0x40));
      assert!(!reads_slot(X86, &steps, CALLEE, 0x48));
   }
}
