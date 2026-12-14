use std::collections::BTreeMap;

use super::*;

/// Words written at addresses; any byte not written is unmapped.
#[derive(Default)]
struct Fake(BTreeMap<usize, u8>);

impl Fake {
   fn put(&mut self, addr: usize, value: u64) {
      for (i, byte) in value.to_le_bytes().into_iter().enumerate() {
         self.0.insert(addr + i, byte);
      }
   }
}

impl Memory for Fake {
   fn read(&self, addr: usize, len: usize) -> Option<Vec<u8>> {
      (addr..addr + len).map(|at| self.0.get(&at).copied()).collect()
   }
}

const BASE: usize = 0x5500_0000_0000;
const ARRAY: usize = 0x5600_0000_1000;
const PAGE: usize = 0x5600_0010_0000;

/// An image where entry `hit` of a 0x90-byte array leads to `PAGE`, whose
/// header reads `header`; the other entries are null, small numbers or lead
/// to objects with no page pointer.
fn image(hit: usize, header: u64) -> Fake {
   let mut fake = Fake::default();
   fake.put(BASE + ROOT, ARRAY as u64);
   fake.put(ARRAY - 8, 0x91);
   for i in 0..17 {
      let value: usize = match i {
         _ if i == hit => 0x5600_0002_0000,
         0 => 0,
         1 => 7,
         _ => 0x5600_0003_0000 + 0x4000 * i,
      };
      fake.put(ARRAY + 8 * i, value as u64);
      if i != hit && value as u64 >= MIN_POINTER {
         // An object whose next pointer leads nowhere readable.
         fake.put(value + ENTRY_NEXT, 0x5700_0000_0000);
      }
   }
   fake.put(0x5600_0002_0000 + ENTRY_NEXT, 0x5600_0004_0000);
   fake.put(0x5600_0004_0000 + PAGE_POINTER, PAGE as u64 + PAGE_POINTER_SKEW);
   fake.put(PAGE - 8, header);
   fake
}

#[test]
fn the_chain_finds_the_slot_through_any_array_entry() {
   for hit in [2, 8, 12, 16] {
      assert_eq!(find_slot(&image(hit, 0x4071), BASE), Ok(PAGE + 0x3fdc), "entry {hit}");
   }
}

#[test]
fn a_page_with_another_header_is_no_hit() {
   for header in [0x4081, 0x4078, 0x4060, 0x91, 0] {
      assert_eq!(find_slot(&image(12, header), BASE), Err(Miss::NoPage), "{header:#x}");
   }
}

#[test]
fn the_page_header_passes_with_its_flag_bits_either_way() {
   // R30 saw one page's header read 0x4071 and 0x4070 within a run: the
   // chunk's PREV_INUSE bit flips, the size stays 0x4070.
   for header in [0x4070, 0x4071, 0x4072, 0x4074, 0x4077] {
      assert_eq!(find_slot(&image(12, header), BASE), Ok(PAGE + 0x3fdc), "{header:#x}");
   }
}

#[test]
fn no_entry_that_passes_is_a_miss() {
   // Entry 99 is past the array, so every entry is a dead end.
   assert_eq!(find_slot(&image(99, 0x4071), BASE), Err(Miss::NoPage));
}

#[test]
fn two_pages_that_pass_are_refused() {
   let mut fake = image(12, 0x4071);
   let other = 0x5600_0020_0000_usize;
   fake.put(0x5600_0005_0000, 0x5600_0006_0000);
   fake.put(ARRAY + 8 * 3, 0x5600_0005_0000 - ENTRY_NEXT as u64);
   fake.put(0x5600_0006_0000 + PAGE_POINTER, other as u64 + PAGE_POINTER_SKEW);
   fake.put(other - 8, 0x4071);
   assert_eq!(find_slot(&fake, BASE), Err(Miss::ManyPages));
}

#[test]
fn entries_naming_the_same_page_twice_pass() {
   let mut fake = image(12, 0x4071);
   fake.put(ARRAY + 8 * 5, 0x5600_0002_0000);
   assert_eq!(find_slot(&fake, BASE), Ok(PAGE + 0x3fdc));
}

#[test]
fn an_unreadable_or_odd_array_is_a_miss() {
   assert_eq!(find_slot(&Fake::default(), BASE), Err(Miss::NoArray));
   // The static on another build: a small number, not a pointer.
   let mut fake = image(12, 0x4071);
   fake.put(BASE + ROOT, 0x42);
   assert_eq!(find_slot(&fake, BASE), Err(Miss::NoArray));
   // A chunk header far too big for R28's array.
   let mut fake = image(12, 0x4071);
   fake.put(ARRAY - 8, 0x10_0001);
   assert_eq!(find_slot(&fake, BASE), Err(Miss::NoArray));
   // The array's header says more than can be read.
   let mut fake = image(12, 0x4071);
   fake.put(ARRAY - 8, 0x201);
   assert_eq!(find_slot(&fake, BASE), Err(Miss::NoArray));
}

#[test]
fn the_check_before_the_write_masks_the_flag_bits_too() {
   assert!(is_page_header(0x4070));
   assert!(is_page_header(0x4071));
   for header in [0x4081, 0x4078, 0x4060, 0x91, 0] {
      assert!(!is_page_header(header), "{header:#x}");
   }
}

#[test]
fn reach_says_how_far_each_entry_got() {
   let reached = reach(&image(12, 0x4070), BASE).unwrap();
   assert_eq!(reached.len(), 17);
   assert_eq!(reached[0], Reach { y: 0, z: None, page_pointer: None, header: None });
   assert_eq!(reached[1], Reach { y: 7, z: None, page_pointer: None, header: None });
   // An object whose next pointer leads nowhere readable: Z only.
   assert_eq!(reached[2], Reach {
      y:            0x5600_0003_8000,
      z:            Some(0x5700_0000_0000),
      page_pointer: None,
      header:       None,
   });
   assert_eq!(reached[12], Reach {
      y:            0x5600_0002_0000,
      z:            Some(0x5600_0004_0000),
      page_pointer: Some(PAGE as u64 + PAGE_POINTER_SKEW),
      header:       Some(0x4070),
   });
   assert_eq!(
      reached[12].to_string(),
      "Y 0x560000020000, Z 0x560000040000, page pointer 0x560000100010, header 0x4070"
   );
   assert_eq!(reached[0].to_string(), "Y 0x0, Z -, page pointer -, header -");
   assert_eq!(reach(&Fake::default(), BASE), Err(Miss::NoArray));
}

#[test]
fn a_row_key_is_the_kind_word_then_the_id_word() {
   // B97's start: Friends read kind 3, id 1; Message Requests kind 1, id 0x60.
   let slot = PAGE + SLOT;
   let mut fake = image(12, 0x4071);
   fake.put(slot - 4, 3 | (1 << 32));
   assert_eq!(key_at(&fake, slot), Some(3 | (1 << 32)));
   assert_eq!(key_id(3 | (1 << 32)), 1);
   fake.put(slot - 4, 1 | (0x60 << 32));
   assert_eq!(key_at(&fake, find_slot(&fake, BASE).unwrap()), Some(1 | (0x60 << 32)));
   assert_eq!(key_id(1 | (0x60 << 32)), 0x60);
}

#[test]
fn a_key_with_no_id_names_no_row() {
   assert_eq!(key_id(3), 0);
   assert_eq!(key_id(0), 0);
   assert_eq!(key_at(&Fake::default(), PAGE + SLOT), None);
}
