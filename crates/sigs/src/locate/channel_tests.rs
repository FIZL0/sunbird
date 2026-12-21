//! The sidebar handle's inlined gate as Linux 2.0.100825's `Workspace::render`
//! has it, cut to the instructions the locator reads (task B150).

use std::borrow::Cow;

use phoenix_hook::image::{
   DataHits,
   Format,
   Image,
   Segment,
};

use super::field_gate;
use crate::{
   Found,
   index::{
      Index,
      Isa,
      op,
   },
   locate::CodePatch,
};

const BASE: usize = 0x1000;
const PUBLISH: usize = 0x1800;
/// What the render calls after the gate, to fill the handle's slot.
const UPGRADE: usize = 0x1840;
const END: usize = 0x1900;
const X86: Isa = Isa::X86_64 { win64: false };

const JE: u8 = 0x74;
const JA: u8 = 0x77;

/// The render, whose gate is `gate` right after the publish, with the
/// publish's address.
fn render(gate: &[u8]) -> (Vec<u8>, usize) {
   let mut code = vec![
      0x8A, 0x82, 0xBC, 0x01, 0x00, 0x00, // mov al, [rdx+0x1bc]
      0x88, 0x84, 0x24, 0x83, 0x00, 0x00, 0x00, // mov [rsp+0x83], al
      0x48, 0x8B, 0x7C, 0x24, 0x18, // mov rdi, [rsp+0x18]
      0x48, 0x8B, 0x74, 0x24, 0x20, // mov rsi, [rsp+0x20]
   ];
   let publish = BASE + code.len();
   call(&mut code, PUBLISH);
   code.extend(gate);
   code.extend([
      0x48, 0x8D, 0xBC, 0x24, 0x40, 0x13, 0x00, 0x00, // lea rdi, [rsp+0x1340]
      0x48, 0x8B, 0x44, 0x24, 0x18, // mov rax, [rsp+0x18]
      0x48, 0x8D, 0xB0, 0xF0, 0x08, 0x00, 0x00, // lea rsi, [rax+0x8f0]
   ]);
   call(&mut code, UPGRADE);
   code.push(0xC3); // ret
   (code, publish)
}

fn call(code: &mut Vec<u8>, target: usize) {
   code.push(0xE8);
   let next = BASE + code.len() + 4;
   code.extend(i32::try_from(target - next).unwrap().to_le_bytes());
}

/// `cmp byte [rsp+0x83], against`, then `branch` over a 9-byte store and a
/// 2-byte jump.
fn gate(against: u8, branch: u8) -> Vec<u8> {
   vec![
      0x80, 0xBC, 0x24, 0x83, 0x00, 0x00, 0x00, against, // cmp byte [rsp+0x83], against
      branch, 0x0B, // jcc +11
      0x48, 0x83, 0xA4, 0x24, 0x30, 0x0D, 0x00, 0x00, 0x00, // and qword [rsp+0xd30], 0
      0xEB, 0x19, // jmp past the handle
   ]
}

fn found(gate: &[u8]) -> Option<Found<CodePatch>> {
   let (code, publish) = render(gate);
   let end = BASE + code.len();
   let mut bytes = code;
   bytes.resize(END - BASE, 0xCC);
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
   let steps = op::decode(&image, X86, BASE, end);
   field_gate(&Index::new(&image, X86), &steps, publish)
}

#[test]
fn the_inlined_gate_compares_its_flag_with_two() {
   let patch = found(&gate(0, JE))
      .expect("the flag's test is the gate, not the call after it")
      .unwrap();
   // The compare is 5 bytes past the publish call and its immediate is last.
   let (_, publish) = render(&[]);
   assert_eq!(patch.site, publish + 5 + 7);
   assert_eq!(patch.len, 1);
   assert_eq!(patch.shipped[..1], [0]);
   assert_eq!(patch.patched[..1], [2]);
}

#[test]
fn a_flag_branched_on_otherwise_is_refused() {
   assert!(matches!(found(&gate(0, JA)), Some(Err(_))));
}

#[test]
fn a_render_that_tests_no_flag_has_no_inlined_gate() {
   assert!(found(&[]).is_none());
   assert!(found(&gate(1, JE)).is_none());
}
