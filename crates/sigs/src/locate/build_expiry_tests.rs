//! The "not expiring" tails [`super::expiry`] takes from synthetic functions,
//! one for each shape a shipped build had.

use phoenix_hook::image::Image;

use super::*;
use crate::index::test_image::{
   BASE,
   macho,
};

const SYSV: Isa = Isa::X86_64 { win64: false };

/// What [`expiry`] finds in the function `code`, which gets the 14 and 7 day
/// constants after its end: where the tail is written unless it is the entry,
/// the tail and its length, as offsets into `code`, and whether the state goes
/// out through the return slot.
fn rewrite(isa: Isa, code: &[u8]) -> Option<(Option<usize>, usize, usize, bool)> {
   let mut code = code.to_vec();
   if matches!(isa, Isa::Aarch64) {
      for value in [EXPIRY, NAG] {
         // movz x9, #low; movk x9, #high, lsl #16
         let half = |shift: u32| u32::try_from(value >> shift & 0xFFFF).unwrap();
         code.extend((0xD280_0009 | half(0) << 5).to_le_bytes());
         code.extend((0xF2A0_0009 | half(16) << 5).to_le_bytes());
      }
      code.extend(0xD65F_03C0_u32.to_le_bytes());
   } else {
      for value in [EXPIRY, NAG] {
         // mov r11, imm64
         code.extend([0x49, 0xBB]);
         code.extend(value.to_le_bytes());
      }
      code.push(0xC3);
   }
   let image: Image<'static> = macho(code, &[1]);
   let ix = Index::new(&image, isa);
   let func = ix.function(BASE)?;
   let Located { entry, form } = expiry(&ix, &func)?;
   Some((
      (entry.state != BASE).then(|| entry.state - BASE),
      entry.tail - BASE,
      entry.len,
      matches!(form, Form::Sret),
   ))
}

/// Linux 2.0.1 and 2.0.100825 branch to a tail that another arm reaches
/// with the channel in eax, so the tail goes right after the entry's zeroing.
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
   assert_eq!(rewrite(SYSV, &code), Some((Some(0x2), 0x25, 6, true)));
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
   assert_eq!(rewrite(SYSV, &code), Some((Some(0xA), 0xC, 7, true)));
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
   assert_eq!(rewrite(win64, &code), Some((Some(0x6), 0x8, 6, true)));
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
   assert_eq!(rewrite(Isa::Aarch64, &code), Some((None, 0x8, 8, true)));
}

/// The neighbour that returns when the state next changes, zeroing its return
/// register: taking it for the state left Linux builds expired while the log
/// said "build expiry: off", so [`state`] tells the two apart.
#[test]
fn next_change_in_registers_is_the_other_form() {
   let code = [
      0x80, 0x7F, 0x11, 0x00, // cmp byte [rdi+11h], 0
      0x74, 0x03, // je past the return
      0x31, 0xC0, // xor eax, eax
      0xC3, // ret
      0x0F, 0xB6, 0x4F, 0x12, // movzx ecx, byte [rdi+12h]
      0x31, 0xC0, // xor eax, eax
      0xC3,
   ];
   assert_eq!(rewrite(SYSV, &code), Some((None, 0x6, 3, false)));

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
   assert_eq!(rewrite(SYSV, &framed), Some((Some(0x4), 0xA, 4, false)));
}
