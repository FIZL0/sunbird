//! The window dispatch's head as two Discord builds have it, cut to the
//! instructions the locators read (task B134).

use std::borrow::Cow;

use phoenix_hook::image::{
   DataHits,
   Format,
   FunctionStarts,
   Image,
   Segment,
};

use super::{
   scroll_tag,
   tag_load,
};
use crate::index::{
   Index,
   Isa,
   op,
};

const CODE: usize = 0x1000;
/// The variants' name lengths, then the pointers to the names, then the
/// names, and a jump table of offsets.
const LENGTHS: usize = 0x2000;
const POINTERS: usize = 0x2040;
const NAMES: usize = 0x2100;
const JUMPS: usize = 0x2200;
/// The function table: one start, [`CODE`], a byte past [`TEXT`].
const STARTS: usize = 0x2280;
const TEXT: usize = CODE - 1;
const X86: Isa = Isa::X86_64 { win64: false };
const NAMED: [&str; 4] = ["key_down", "key_up", "mouse_move", "scroll"];

/// `lea` of `target` with the opcode bytes `lea`, at the end of `code`.
fn lea(code: &mut Vec<u8>, lea: [u8; 3], target: usize) {
   code.extend(lea);
   let next = CODE + code.len() + 4;
   code.extend(i32::try_from(target - next).unwrap().to_le_bytes());
}

/// g66c2368: the tag is read through the argument register itself, and the
/// names' tables come first.
fn direct() -> Vec<u8> {
   let mut code = vec![
      0x8B, 0x06, // mov eax, [rsi]
      0x83, 0xE8, 0x07, // sub eax, 7
      0xB9, 0x0D, 0x00, 0x00, 0x00, // mov ecx, 0xd
      0x0F, 0x43, 0xC8, // cmovae ecx, eax
   ];
   lea(&mut code, [0x48, 0x8D, 0x05], LENGTHS); // lea rax, [lengths]
   code.extend([0x0F, 0xB6, 0x1C, 0x01]); // movzx ebx, byte ptr [rcx+rax]
   lea(&mut code, [0x48, 0x8D, 0x05], POINTERS); // lea rax, [pointers]
   code.extend([0x4C, 0x8B, 0x34, 0xC8]); // mov r14, [rax+rcx*8]
   code.push(0xC3); // ret
   code
}

/// 2.0.101321: the input's pointer and the tag are copied first, and a jump
/// table comes before the names' tables.
fn copied() -> Vec<u8> {
   let mut code = vec![
      0x48, 0x89, 0xF3, // mov rbx, rsi
      0x49, 0x89, 0xFE, // mov r14, rdi
      0x8B, 0x03, // mov eax, [rbx]
      0x89, 0xC1, // mov ecx, eax
      0x83, 0xE9, 0x07, // sub ecx, 7
      0xBE, 0x0D, 0x00, 0x00, 0x00, // mov esi, 0xd
      0x0F, 0x43, 0xF1, // cmovae esi, ecx
   ];
   lea(&mut code, [0x48, 0x8D, 0x3D], JUMPS); // lea rdi, [jumps]
   code.extend([0x48, 0x63, 0x34, 0xB7]); // movsxd rsi, [rdi+rsi*4]
   lea(&mut code, [0x48, 0x8D, 0x0D], LENGTHS); // lea rcx, [lengths]
   code.extend([0x0F, 0xB6, 0x1C, 0x08]); // movzx ebx, byte ptr [rax+rcx]
   lea(&mut code, [0x48, 0x8D, 0x0D], POINTERS); // lea rcx, [pointers]
   code.extend([0x4C, 0x8B, 0x34, 0xC1]); // mov r14, [rcx+rax*8]
   code.push(0xC3); // ret
   code
}

fn image(code: Vec<u8>) -> Image<'static> {
   let mut data = vec![0_u8; 0x300];
   let mut at = NAMES;
   for (index, name) in NAMED.iter().enumerate() {
      data[LENGTHS - 0x2000 + index] = u8::try_from(name.len()).unwrap();
      let pointer = POINTERS - 0x2000 + index * 8;
      data[pointer..pointer + 8].copy_from_slice(&(at as u64).to_le_bytes());
      data[at - 0x2000..at - 0x2000 + name.len()].copy_from_slice(name.as_bytes());
      at += name.len();
   }
   for index in 0..15 {
      let jump = JUMPS - 0x2000 + index * 4;
      data[jump..jump + 4].copy_from_slice(&(-0x1200_i32).to_le_bytes());
   }
   data[STARTS - 0x2000] = 1;
   let segment = |addr, bytes, executable| {
      Segment {
         addr,
         bytes: Cow::Owned(bytes),
         executable,
         writable: false,
      }
   };
   Image {
      path:            String::new(),
      format:          Format::Elf,
      build_id:        None,
      segments:        vec![segment(CODE, code, true), segment(0x2000, data, false)],
      eh_frame_hdr:    None,
      arm_exidx:       None,
      pdata:           None,
      pointer_width:   8,
      function_starts: Some(FunctionStarts::new(STARTS, 2, TEXT)),
      data_hits:       DataHits::default(),
   }
}

#[test]
fn the_scroll_tag_is_read_through_the_argument_register() {
   let image = image(direct());
   assert_eq!(scroll_tag(&Index::new(&image, X86), CODE), Ok(10));
}

#[test]
fn the_scroll_tag_is_read_through_copies_and_past_a_jump_table() {
   let image = image(copied());
   assert_eq!(scroll_tag(&Index::new(&image, X86), CODE), Ok(10));
}

#[test]
fn a_copy_that_was_overwritten_reads_no_tag() {
   let code = vec![
      0x48, 0x89, 0xF3, // mov rbx, rsi
      0x48, 0x89, 0xFB, // mov rbx, rdi
      0x8B, 0x03, // mov eax, [rbx]
      0xC3, // ret
   ];
   let end = CODE + code.len();
   let image = image(code);
   assert_eq!(tag_load(&op::decode(&image, X86, CODE, end), 6), None);
}

#[test]
fn a_tag_copy_that_was_overwritten_gives_no_first_niche() {
   let mut code = vec![
      0x8B, 0x06, // mov eax, [rsi]
      0x89, 0xC1, // mov ecx, eax
      0xB9, 0x0D, 0x00, 0x00, 0x00, // mov ecx, 0xd
      0x83, 0xE9, 0x07, // sub ecx, 7
   ];
   lea(&mut code, [0x48, 0x8D, 0x05], LENGTHS); // lea rax, [lengths]
   lea(&mut code, [0x48, 0x8D, 0x05], POINTERS); // lea rax, [pointers]
   code.push(0xC3); // ret
   let image = image(code);
   assert!(scroll_tag(&Index::new(&image, X86), CODE).is_err());
}

#[test]
fn the_names_tables_loaded_twice_still_give_one_tag() {
   let mut code = direct();
   code.pop();
   lea(&mut code, [0x48, 0x8D, 0x05], LENGTHS); // lea rax, [lengths]
   lea(&mut code, [0x48, 0x8D, 0x05], POINTERS); // lea rax, [pointers]
   code.push(0xC3); // ret
   let image = image(code);
   assert_eq!(scroll_tag(&Index::new(&image, X86), CODE), Ok(10));
}
