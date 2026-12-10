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
   for header in [0x4070, 0x4081, 0x91, 0] {
      assert_eq!(find_slot(&image(12, header), BASE), Err(Miss::NoPage), "{header:#x}");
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
