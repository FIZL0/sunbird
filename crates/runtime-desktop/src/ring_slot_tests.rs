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

/// The layout the tests' fake images are built for: R28's build.
const L: Layout = G66C2368;
const CHAIN: Chain = G66C2368.chain.unwrap();
const SLOT: usize = L.slot;
const SIGNATURE_AT: usize = G66C2368.signature.unwrap().0;
const SIGNATURE: u64 = G66C2368.signature.unwrap().1;

const BASE: usize = 0x5500_0000_0000;
const ARRAY: usize = 0x5600_0000_1000;
const PAGE: usize = 0x5600_0010_0000;

/// An image where entry `hit` of a 0x90-byte array leads to `PAGE`, whose
/// header reads `header`; the other entries are null, small numbers or lead
/// to objects with no page pointer.
fn image(hit: usize, header: u64) -> Fake {
   let mut fake = Fake::default();
   fake.put(BASE + CHAIN.root, ARRAY as u64);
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
         fake.put(value + CHAIN.entry_next, 0x5700_0000_0000);
      }
   }
   fake.put(0x5600_0002_0000 + CHAIN.entry_next, 0x5600_0004_0000);
   fake.put(0x5600_0004_0000 + CHAIN.page_pointer, PAGE as u64 + PAGE_POINTER_SKEW);
   fake.put(PAGE - 8, header);
   fake
}

#[test]
fn the_chain_finds_the_slot_through_any_array_entry() {
   for hit in [2, 8, 12, 16] {
      assert_eq!(find_slot(&image(hit, 0x4071), &L, BASE), Ok(PAGE + 0x3fdc), "entry {hit}");
   }
}

#[test]
fn a_page_with_another_header_is_no_hit() {
   for header in [0x4081, 0x4078, 0x4060, 0x91, 0] {
      assert_eq!(find_slot(&image(12, header), &L, BASE), Err(Miss::NoPage), "{header:#x}");
   }
}

#[test]
fn the_page_header_passes_with_its_flag_bits_either_way() {
   // R30 saw one page's header read 0x4071 and 0x4070 within a run: the
   // chunk's PREV_INUSE bit flips, the size stays 0x4070.
   for header in [0x4070, 0x4071, 0x4072, 0x4074, 0x4077] {
      assert_eq!(find_slot(&image(12, header), &L, BASE), Ok(PAGE + 0x3fdc), "{header:#x}");
   }
}

#[test]
fn no_entry_that_passes_is_a_miss() {
   // Entry 99 is past the array, so every entry is a dead end.
   assert_eq!(find_slot(&image(99, 0x4071), &L, BASE), Err(Miss::NoPage));
}

#[test]
fn two_pages_that_pass_are_refused() {
   let mut fake = image(12, 0x4071);
   let other = 0x5600_0020_0000_usize;
   fake.put(0x5600_0005_0000, 0x5600_0006_0000);
   fake.put(ARRAY + 8 * 3, 0x5600_0005_0000 - CHAIN.entry_next as u64);
   fake.put(0x5600_0006_0000 + CHAIN.page_pointer, other as u64 + PAGE_POINTER_SKEW);
   fake.put(other - 8, 0x4071);
   assert_eq!(find_slot(&fake, &L, BASE), Err(Miss::ManyPages));
}

#[test]
fn entries_naming_the_same_page_twice_pass() {
   let mut fake = image(12, 0x4071);
   fake.put(ARRAY + 8 * 5, 0x5600_0002_0000);
   assert_eq!(find_slot(&fake, &L, BASE), Ok(PAGE + 0x3fdc));
}

#[test]
fn an_unreadable_or_odd_array_is_a_miss() {
   assert_eq!(find_slot(&Fake::default(), &L, BASE), Err(Miss::NoArray));
   // The static on another build: a small number, not a pointer.
   let mut fake = image(12, 0x4071);
   fake.put(BASE + CHAIN.root, 0x42);
   assert_eq!(find_slot(&fake, &L, BASE), Err(Miss::NoArray));
   // A chunk header far too big for R28's array.
   let mut fake = image(12, 0x4071);
   fake.put(ARRAY - 8, 0x10_0001);
   assert_eq!(find_slot(&fake, &L, BASE), Err(Miss::NoArray));
   // The array's header says more than can be read.
   let mut fake = image(12, 0x4071);
   fake.put(ARRAY - 8, 0x201);
   assert_eq!(find_slot(&fake, &L, BASE), Err(Miss::NoArray));
}

#[test]
fn the_check_before_the_write_masks_the_flag_bits_too() {
   assert!(is_page_header(0x4070, L.page_size));
   assert!(is_page_header(0x4071, L.page_size));
   for header in [0x4081, 0x4078, 0x4060, 0x91, 0] {
      assert!(!is_page_header(header, L.page_size), "{header:#x}");
   }
}

#[test]
fn reach_says_how_far_each_entry_got() {
   let reached = reach(&image(12, 0x4070), &L, BASE).unwrap();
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
   assert_eq!(reach(&Fake::default(), &L, BASE), Err(Miss::NoArray));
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
   assert_eq!(key_at(&fake, find_slot(&fake, &L, BASE).unwrap()), Some(1 | (0x60 << 32)));
   assert_eq!(key_id(1 | (0x60 << 32)), 0x60);
}

#[test]
fn a_key_with_no_id_names_no_row() {
   assert_eq!(key_id(3), 0);
   assert_eq!(key_id(0), 0);
   assert_eq!(key_at(&Fake::default(), PAGE + SLOT), None);
}

const HEAP: usize = 0x5600_1000_0000;
const HEAP_LEN: usize = 0x2_0000;

/// The key B108's held start read on its page: kind 3, id 0xa0.
const KEY: u64 = 3 | (0xa0 << 32);

/// The header of the chunk after a page in use, as read live (B191).
const NEXT: u64 = 0x181;

/// Puts `next` as the header of the chunk after the page of `layout` at `page`.
fn put_next(fake: &mut Fake, layout: &Layout, page: usize, next: u64) {
   fake.put(page + usize::try_from(layout.page_size).unwrap() - 8, next);
}

/// A zeroed heap holding, at each of `pages` (offset from `HEAP`, header,
/// the key at the slot, whether it holds the signature), a chunk in use.
fn heap(fake: &mut Fake, pages: &[(usize, u64, u64, bool)]) {
   for at in (HEAP..HEAP + HEAP_LEN).step_by(8) {
      fake.put(at, 0);
   }
   for &(offset, header, key, signed) in pages {
      let page = HEAP + offset;
      fake.put(page - 8, header);
      fake.put(page + SLOT - KIND_BEFORE_ID, key);
      put_next(fake, &L, page, NEXT);
      if signed {
         fake.put(page + SIGNATURE_AT, SIGNATURE);
      }
   }
}

#[test]
fn the_heap_scan_finds_the_one_page_with_a_key_in_its_slot() {
   // B108's held start: the page has no signature, and a 0x4075 header (data
   // inside another chunk: the main arena never sets bit 2) sits before it.
   let mut fake = Fake::default();
   heap(&mut fake, &[(0x10, 0x4075, KEY, false), (0x4090, 0x4071, KEY, false)]);
   assert_eq!(scan_heap(&fake, &L, HEAP..HEAP + HEAP_LEN), Ok(HEAP + 0x4090));
   // Run 1's: one signed page.
   let mut fake = Fake::default();
   heap(&mut fake, &[(0x4090, 0x4070, 0x1d | (0x35 << 32), true)]);
   assert_eq!(scan_heap(&fake, &L, HEAP..HEAP + HEAP_LEN), Ok(HEAP + 0x4090));
}

#[test]
fn a_chunk_of_the_size_with_no_key_is_not_the_page() {
   for key in [0, 3, 2 | (0xa0 << 32), 0xa0 << 32, 0x10_0000_0000_0003, 0x1_0000 | (0xa0 << 32), u64::MAX] {
      let mut fake = Fake::default();
      heap(&mut fake, &[(0x4090, 0x4071, key, true)]);
      assert_eq!(scan_heap(&fake, &L, HEAP..HEAP + HEAP_LEN), Err(Miss::NoPage), "{key:#x}");
   }
}

#[test]
fn the_heap_scan_needs_a_main_arena_header_of_the_size() {
   for header in [0x4080, 0x4072, 0x4074, 0x4075, 0x4060] {
      let mut fake = Fake::default();
      heap(&mut fake, &[(0x4090, header, KEY, true)]);
      assert_eq!(scan_heap(&fake, &L, HEAP..HEAP + HEAP_LEN), Err(Miss::NoPage), "{header:#x}");
   }
   // A page that is not 16-aligned is not a malloc chunk.
   let mut fake = Fake::default();
   heap(&mut fake, &[(0x18, 0x4071, KEY, true)]);
   assert_eq!(scan_heap(&fake, &L, HEAP..HEAP + HEAP_LEN), Err(Miss::NoPage));
}

#[test]
fn between_two_pages_the_signed_one_is_taken() {
   let mut fake = Fake::default();
   heap(&mut fake, &[(0x10, 0x4071, KEY, false), (0x8110, 0x4071, KEY, true)]);
   assert_eq!(scan_heap(&fake, &L, HEAP..HEAP + HEAP_LEN), Ok(HEAP + 0x8110));
}

#[test]
fn two_pages_signed_alike_are_refused() {
   for signed in [false, true] {
      let mut fake = Fake::default();
      heap(&mut fake, &[(0x10, 0x4071, KEY, signed), (0x8110, 0x4071, KEY, signed)]);
      assert_eq!(scan_heap(&fake, &L, HEAP..HEAP + HEAP_LEN), Err(Miss::ManyPages), "{signed}");
   }
}

/// B191: words another chunk's data held where the page's header and slot
/// would be, beside the page itself, none of them signed. Each pair is a key
/// and the word where the next chunk's header would be; those not with `KEY`
/// were read live.
#[test]
fn a_look_alike_inside_another_chunk_is_not_the_page() {
   for (key, next) in [
      (0x55dd_0000_0010, 0x48a2_b649_0000_0010),
      (0x140_0000_000d, 0x2cd_0000_0003),
      (0x103_0000_0000, 4),
      // Half a pointer, and a word that can be a header.
      (0x55a1_0000_0000, 0x21),
      (KEY, 0),
      (KEY, 1),
      (KEY, 0x11),
      (KEY, 0xff42_89c1_ff42_89c1),
   ] {
      let mut fake = Fake::default();
      heap(&mut fake, &[(0x10, 0x4071, 0x16 << 32 | 0x19, false), (0x8110, 0x4071, key, false)]);
      put_next(&mut fake, &L, HEAP + 0x8110, next);
      assert_eq!(scan_heap(&fake, &L, HEAP..HEAP + HEAP_LEN), Ok(HEAP + 0x10), "{key:#x} {next:#x}");
   }
}

/// The next chunk's headers read live after the page (B191), and the rest of
/// the heap as one free chunk.
#[test]
fn the_page_is_found_whatever_chunk_is_after_it() {
   for next in [0x61, 0x91, 0xf1, 0x181, 0x2e1, 0x441, 0x210_0001] {
      let mut fake = Fake::default();
      heap(&mut fake, &[(0x10, 0x4071, KEY, false)]);
      put_next(&mut fake, &L, HEAP + 0x10, next);
      assert_eq!(scan_heap(&fake, &L, HEAP..HEAP + HEAP_LEN), Ok(HEAP + 0x10), "{next:#x}");
   }
}

#[test]
fn a_heap_part_that_cannot_be_read_is_skipped() {
   let mut fake = Fake::default();
   heap(&mut fake, &[(0x4090, 0x4071, KEY, false)]);
   // The range starts a step before the mapped heap: that step reads as
   // nothing, and the scan goes on to the next.
   assert_eq!(scan_heap(&fake, &L, HEAP - SCAN_STEP..HEAP + HEAP_LEN), Ok(HEAP + 0x4090));
   assert_eq!(scan_heap(&Fake::default(), &L, HEAP..HEAP + HEAP_LEN), Err(Miss::NoPage));
}

#[test]
fn a_chain_a_miss_falls_back_to_the_heap_scan() {
   // T79's starts: no array entry reaches the page (entry 99 is past the
   // array), but the page is in the heap.
   let mut fake = image(99, 0x4071);
   heap(&mut fake, &[(0x4090, 0x4070, KEY, false)]);
   assert_eq!(
      find_page(&fake, &L, BASE, Some(HEAP..HEAP + HEAP_LEN)),
      Ok(Found::Scan { chain: Miss::NoPage, page: HEAP + 0x4090 })
   );
   assert_eq!(find_page(&fake, &L, BASE, None), Err((Miss::NoPage, Miss::NoHeap)));
   let mut fake = image(99, 0x4071);
   heap(&mut fake, &[]);
   assert_eq!(
      find_page(&fake, &L, BASE, Some(HEAP..HEAP + HEAP_LEN)),
      Err((Miss::NoPage, Miss::NoPage))
   );
}

#[test]
fn a_chain_a_hit_needs_no_scan() {
   assert_eq!(find_page(&image(8, 0x4071), &L, BASE, None), Ok(Found::Chain(PAGE)));
}

#[test]
fn a_kept_page_is_used_only_while_it_checks_out() {
   let mut fake = Fake::default();
   heap(&mut fake, &[(0x4090, 0x4071, KEY, false)]);
   assert!(is_ring_page(&fake, &L, HEAP + 0x4090));
   // Freed and reused: the slot holds no key, or the size changed.
   fake.put(HEAP + 0x4090 + SLOT - KIND_BEFORE_ID, 0);
   assert!(!is_ring_page(&fake, &L, HEAP + 0x4090));
   fake.put(HEAP + 0x4090 + SLOT - KIND_BEFORE_ID, KEY);
   fake.put(HEAP + 0x4090 - 8, 0x5071);
   assert!(!is_ring_page(&fake, &L, HEAP + 0x4090));
   // Freed, its words still there: the next chunk says so.
   fake.put(HEAP + 0x4090 - 8, 0x4071);
   assert!(is_ring_page(&fake, &L, HEAP + 0x4090));
   put_next(&mut fake, &L, HEAP + 0x4090, NEXT & !1);
   assert!(!is_ring_page(&fake, &L, HEAP + 0x4090));
   assert!(!is_ring_page(&Fake::default(), &L, HEAP + 0x4090));
}

#[test]
fn the_heap_range_is_read_from_the_maps_line() {
   let maps = "55db00000000-55db00001000 r--p 00000000 00:1f 123 /opt/discord-phoenix\n\
               55dbd9957000-55dbdc2ac000 rw-p 00000000 00:00 0                          [heap]\n\
               7ff460000000-7ff460f9b000 rw-p 00000000 00:00 0 \n";
   assert_eq!(heap_in_maps(maps), Some(0x55db_d995_7000..0x55db_dc2a_c000));
   assert_eq!(heap_in_maps("7ff460000000-7ff460f9b000 rw-p 00000000 00:00 0\n"), None);
}

/// T84: the scan over this process's own memory, a buffer the size of the
/// largest `[heap]` B108 saw (53 MB) with the page near its end, finds the
/// page, and says how long it took. Run it with `--release --nocapture` for
/// the time a release build takes; no bound is asserted, as a loaded machine
/// would break one.
#[cfg(target_os = "linux")]
#[test]
fn the_heap_scan_finds_the_page_in_53_mb_of_live_memory() {
   const LEN: usize = 53 << 20;
   // u128 keeps the buffer 16-aligned, as malloc's chunks are.
   let mut words = vec![0u128; LEN / 16];
   // Not zeros: a real heap's words are mixed, and an untouched zeroed
   // buffer could be pages the kernel never mapped.
   let mut x = 0x9e37_79b9_7f4a_7c15u64;
   for word in &mut words {
      x ^= x << 13;
      x ^= x >> 7;
      x ^= x << 17;
      *word = u128::from(x) | (u128::from(x.rotate_left(29)) << 64);
   }
   let start = words.as_ptr() as usize;
   let page = start + LEN - 0x8000;
   let set = |words: &mut [u128], addr: usize, value: u64| {
      let i = (addr - start) / 16;
      let shift = 8 * ((addr - start) % 16);
      words[i] = (words[i] & !(u128::from(u64::MAX) << shift)) | (u128::from(value) << shift);
   };
   set(&mut words, page - 8, 0x4071);
   set(&mut words, page + SLOT - KIND_BEFORE_ID, KEY);
   set(&mut words, page + 0x4070 - 8, NEXT);
   let heap = start..start + LEN;
   let started = std::time::Instant::now();
   let found = scan_heap(&Live, &L, heap);
   let took = started.elapsed();
   println!("T84: heap scan over {} MB took {:.1} ms", LEN >> 20, took.as_secs_f64() * 1000.0);
   assert_eq!(found, Ok(page));
   std::hint::black_box(&words);
}

/// A build ID no [`Layout`] has.
const UNKNOWN_BUILD: &str = "abababababababababababababababababababab";

/// B124: the build ID picks the build's own layout; an unknown build gets
/// none (B132).
#[test]
fn the_build_id_picks_the_layout() {
   // The hex is what `BuildId`'s Display gives, which `live_slot` passes.
   let installed = phoenix_hook::image::BuildId::from_bytes(&[
      0xd6, 0x31, 0x69, 0xef, 0xf1, 0x2b, 0xb3, 0xb2, 0xd5, 0x58, 0xd4, 0x31, 0x23, 0x08, 0x59, 0xba, 0x1d, 0x53,
      0x91, 0xa4,
   ])
   .unwrap()
   .to_string();
   assert_eq!(layouts_for(Some(&installed)), vec![G66C2368]);
   assert_eq!(layouts_for(Some(GD033504.build)), vec![GD033504]);
   for unknown in [None, Some(UNKNOWN_BUILD)] {
      assert_eq!(layouts_for(unknown), vec![], "{unknown:?}");
   }
}

/// A zeroed heap holding one 2.0.1 page: a 0x3e70 chunk at `HEAP + 0x4090`
/// with the key B124's probe read (kind 1, id 0xca) at its slot.
fn heap_2_0_1(fake: &mut Fake) -> usize {
   heap(fake, &[]);
   let page = HEAP + 0x4090;
   fake.put(page - 8, 0x3e71);
   fake.put(page + 0x3de4 - KIND_BEFORE_ID, 1 | (0xca << 32));
   put_next(fake, &GD033504, page, NEXT);
   page
}

#[test]
fn the_heap_scan_finds_a_2_0_1_page_under_its_own_layout_only() {
   let mut fake = Fake::default();
   let page = heap_2_0_1(&mut fake);
   assert_eq!(scan_heap(&fake, &GD033504, HEAP..HEAP + HEAP_LEN), Ok(page));
   assert_eq!(scan_heap(&fake, &G66C2368, HEAP..HEAP + HEAP_LEN), Err(Miss::NoPage));
   assert!(is_ring_page(&fake, &GD033504, page));
   assert!(!is_ring_page(&fake, &G66C2368, page));
}

#[test]
fn a_build_with_no_chain_goes_straight_to_the_heap_scan() {
   let mut fake = Fake::default();
   let page = heap_2_0_1(&mut fake);
   assert_eq!(
      find_page(&fake, &GD033504, BASE, Some(HEAP..HEAP + HEAP_LEN)),
      Ok(Found::Scan { chain: Miss::NoChain, page })
   );
}

/// Discord 2.0.101321's GNU build ID, as T69 read it with `readelf -n`.
const BUILD_2_0_101321: &str = "26e9f236452a9e7954f29fdb326c02c4d29ada31";

/// B131: the build ID picks 2.0.101321's own layout, with the numbers T69
/// measured.
#[test]
fn the_build_id_picks_the_2_0_101321_layout() {
   let layouts = layouts_for(Some(BUILD_2_0_101321));
   assert_eq!(layouts, vec![Layout {
      build:     BUILD_2_0_101321,
      chain:     Some(Chain { root: 0x18ce_cc20, entry_next: 0x1480, page_pointer: 0x1938 }),
      page_size: 0x4180,
      slot:      0x40d4,
      signature: Some((0x40c0, 0x988b_8ddf_b4a2_2f65)),
   }]);
}

/// B131: a 2.0.101321 page (kind 1, id 0x71, a row T69 read) is found by the
/// scan when chain A misses, and between two by the signature.
#[test]
fn the_heap_scan_finds_a_2_0_101321_page() {
   let mut fake = Fake::default();
   heap(&mut fake, &[]);
   let page = HEAP + 0x4090;
   let other = HEAP + 0x1_0010;
   for at in [page, other] {
      fake.put(at - 8, 0x4181);
      fake.put(at + 0x40d4 - KIND_BEFORE_ID, 1 | (0x71 << 32));
      put_next(&mut fake, &V2_0_101321, at, NEXT);
   }
   let range = HEAP..HEAP + HEAP_LEN;
   let find = |fake: &Fake| {
      find_page_in(fake, &layouts_for(Some(BUILD_2_0_101321)), BASE, Some(&range)).map(|(found, _)| found)
   };
   assert_eq!(find(&fake), Err((Miss::NoArray, Miss::ManyPages)));
   fake.put(page + 0x40c0, 0x988b_8ddf_b4a2_2f65);
   assert_eq!(find(&fake), Ok(Found::Scan { chain: Miss::NoArray, page }));
}

/// Discord 2.0.101652's GNU build ID, as R81 read it.
const BUILD_2_0_101652: &str = "e1e97e733f12496139c453c9003739af10b7ee64";

/// B174: the build ID picks 2.0.101652's own layout, with the numbers R81
/// measured.
#[test]
fn the_build_id_picks_the_2_0_101652_layout() {
   let layouts = layouts_for(Some(BUILD_2_0_101652));
   assert_eq!(layouts, vec![Layout {
      build:     BUILD_2_0_101652,
      chain:     None,
      page_size: 0x4180,
      slot:      0x40d4,
      signature: Some((0x40c0, 0x988b_8ddf_b4a2_2f65)),
   }]);
}

/// B174: a 2.0.101652 page (kind 1, id 0x73, the Nitro row R81 read) is found
/// by the scan with no chain to try, and between two by the signature.
#[test]
fn the_heap_scan_finds_a_2_0_101652_page() {
   let mut fake = Fake::default();
   heap(&mut fake, &[]);
   let page = HEAP + 0x4090;
   let other = HEAP + 0x1_0010;
   let range = HEAP..HEAP + HEAP_LEN;
   let find = |fake: &Fake| {
      find_page_in(fake, &layouts_for(Some(BUILD_2_0_101652)), BASE, Some(&range)).map(|(found, _)| found)
   };
   let put_page = |fake: &mut Fake, at: usize| {
      fake.put(at - 8, 0x4181);
      fake.put(at + 0x40d4 - KIND_BEFORE_ID, 1 | (0x73 << 32));
      put_next(fake, &V2_0_101652, at, NEXT);
   };
   put_page(&mut fake, page);
   assert_eq!(find(&fake), Ok(Found::Scan { chain: Miss::NoChain, page }));
   put_page(&mut fake, other);
   assert_eq!(find(&fake), Err((Miss::NoChain, Miss::ManyPages)));
   fake.put(page + 0x40c0, 0x988b_8ddf_b4a2_2f65);
   assert_eq!(find(&fake), Ok(Found::Scan { chain: Miss::NoChain, page }));
}

/// B132: a heap with a look-alike of each known layout's page, on a build none
/// of them was measured on, gives no page to write to.
#[test]
fn an_unknown_build_finds_no_page_even_where_one_looks_right() {
   let range = Some(HEAP..HEAP + HEAP_LEN);
   let mut newer = Fake::default();
   heap_2_0_1(&mut newer);
   let mut older = Fake::default();
   heap(&mut older, &[(0x4090, 0x4071, KEY, true)]);
   let mut newest = Fake::default();
   heap(&mut newest, &[]);
   newest.put(HEAP + 0x4090 - 8, V2_0_101321.page_size | 1);
   newest.put(HEAP + 0x4090 + V2_0_101321.slot - KIND_BEFORE_ID, KEY);
   put_next(&mut newest, &V2_0_101321, HEAP + 0x4090, NEXT);
   // 2.0.101652 and 2.0.101321 share a page size and slot, so one heap is both's.
   for (fake, known) in [
      (&newest, V2_0_101652),
      (&newest, V2_0_101321),
      (&newer, GD033504),
      (&older, G66C2368),
   ] {
      let page = Ok(HEAP + 0x4090);
      let found = |build| {
         find_page_in(fake, &layouts_for(build), BASE, range.as_ref())
            .map(|(found, _)| found.page())
      };
      assert_eq!(found(Some(known.build)), page, "{}", known.build);
      for unknown in [None, Some(UNKNOWN_BUILD)] {
         assert!(found(unknown).is_err(), "{unknown:?} on {}'s page", known.build);
      }
   }
}

/// B132: a key whose kind or id no row has is refused before the slot is
/// looked for, so it is `invalid` whatever the build.
#[cfg(target_os = "linux")]
#[test]
fn a_key_no_row_can_have_is_invalid() {
   for key in [0, 3, 2 | (0xa0 << 32), 0x1_0000 | (0xa0 << 32), 3 | (0x10_0000 << 32), u64::MAX] {
      assert!(matches!(ring_row(key), Err(UiRefusal::Invalid)), "{key:#x}");
   }
   // A row's key passes that check; this process is no Discord, so no slot.
   assert!(matches!(ring_row(KEY), Err(UiRefusal::Failed)));
}

/// B132: the write itself, over this process's own memory. A buffer holds a
/// look-alike of the 2.0.1 page: `put_key` writes the key on that build, and
/// leaves every word alone on an unknown build or for a key no row can have.
#[cfg(target_os = "linux")]
#[test]
fn only_a_row_key_on_a_known_build_is_written() {
   const NEW_KEY: u64 = 1 | (0xc8 << 32);
   // u128 keeps the buffer 16-aligned, as malloc's chunks are.
   let mut words = vec![0u128; 0x8000 / 16];
   let start = words.as_ptr() as usize;
   let page = start + 0x1000;
   let key_offset = 0x1000 + GD033504.slot - KIND_BEFORE_ID;
   words[(0x1000 - 8) / 16] = u128::from(GD033504.page_size | 1) << 64;
   assert_eq!(key_offset % 16, 0);
   words[key_offset / 16] = u128::from(KEY);
   let next_offset = 0x1000 + usize::try_from(GD033504.page_size).unwrap() - 8;
   words[next_offset / 16] |= u128::from(NEXT) << 64;
   let put = |build: Option<&str>, key: u64| {
      put_key(key, || {
         find_page_in(&Live, &layouts_for(build), 0, Some(&(start..start + 0x8000)))
            .map(|(found, layout)| found.page() + layout.slot)
            .map_err(|_| UiRefusal::Failed)
      })
   };
   let read = || Live.read(start, 0x8000).unwrap();

   let before = read();
   assert_eq!(key_at(&Live, page + GD033504.slot), Some(KEY));
   for unknown in [None, Some(UNKNOWN_BUILD)] {
      let refused = put(unknown, NEW_KEY);
      assert!(read() == before, "{unknown:?} wrote to the page");
      assert!(matches!(refused, Err(UiRefusal::Failed)), "{unknown:?}: {refused:?}");
   }
   let refused = put(Some(GD033504.build), 0x1_0000 | (0xa0 << 32));
   assert!(read() == before, "a key of a bad kind was written");
   assert!(matches!(refused, Err(UiRefusal::Invalid)), "{refused:?}");

   put(Some(GD033504.build), NEW_KEY).unwrap();
   assert_eq!(key_at(&Live, page + GD033504.slot), Some(NEW_KEY));
   std::hint::black_box(&mut words);
}
