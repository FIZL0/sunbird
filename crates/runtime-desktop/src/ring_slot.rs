//! The ring slot: where Discord keeps the ringed row's key, for the DM list
//! and a server's channel list alike (R27). Writing a row's key there moves
//! the blue row ring to that row, so a plugin can put the ring on a row
//! without walking to it with Down and Up.
//!
//! A row's key is two words: its kind, then its id (B97: Friends read kind 3,
//! the DM list's other rows kind 1). Writing an id under another row's kind
//! names no row, and the ring goes away. Ids, and so keys, are handed out per
//! start, so a caller reads a row's key with [`ringed_row`] while the ring is
//! on it, in the same start, before it writes the key back.
//!
//! The slot sits at a fixed offset inside a 16 KB heap page whose address
//! changes each run, and R28 found a pointer chain from the binary's data to
//! that page (chain A in `journal/2026-12-10-R28-ring-slot-survives-restart`).
//! Chain A reads fixed offsets inside buffers whose contents change per start,
//! so it misses in some starts (B108: 5 of 5 in T79). On a miss the page is
//! found by a scan of the heap for the one chunk of its size, in use, whose
//! slot holds a row key, and the page found is kept for the next calls while it
//! still checks out.
//! The offsets differ per Discord build, so each build R28, B124, T69 and
//! R81 measured has a [`Layout`], picked by the binary's GNU build ID. On a build with
//! none the call is refused without a look at the heap, so the caller falls
//! back to the keys: another build's page size and slot could match an
//! unrelated object there, and the write would corrupt it (B132).

#[cfg(target_os = "linux")] use phoenix_runtime::UiRefusal;

/// Where one Discord build keeps the ring page: chain A's offsets, the page's
/// size and the slot's offset in it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Layout {
   /// The `discord-phoenix` binary's GNU build ID, in hex.
   pub build:     &'static str,
   /// Chain A, when one was found for the build.
   pub chain:     Option<Chain>,
   /// The page's malloc chunk size, its header with the flag bits masked.
   pub page_size: u64,
   /// The slot's offset from the page's start: the ringed row's id.
   pub slot:      usize,
   /// A word the page held in most starts, and where past its start: it only
   /// picks between pages the scan finds, and is never required (B108).
   pub signature: Option<(usize, u64)>,
}

/// Chain A's offsets: a static in the binary's data, then two pointer reads.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Chain {
   /// The static in the binary's data that points to an array of pointers.
   pub root:         usize,
   /// Where an array entry keeps the next pointer.
   pub entry_next:   usize,
   /// Where that object keeps a pointer [`PAGE_POINTER_SKEW`] past the
   /// page's start.
   pub page_pointer: usize,
}

/// The build R28 measured (Discord's log names it g66c2368), the one
/// installed here since 2026-12-07.
pub const G66C2368: Layout = Layout {
   build:     "d63169eff12bb3b2d558d431230859ba1d5391a4",
   chain:     Some(Chain { root: 0x18ae_00a8, entry_next: 5248, page_pointer: 6440 }),
   page_size: 0x4070,
   slot:      0x3fdc,
   signature: Some((0x3fc8, 0xf09e_f138_a17d_ef23)),
};

/// Discord 2.0.1 for Linux (gd033504, native build 2498), the build
/// `web/discord.json` serves, measured by B124: the page is a 0x3e70 chunk,
/// the slot 0x7c before its end (R28's was 0x84 before the end of a 0x4070
/// one). Its chain A offsets are not known (one probed start cannot show a
/// path that lasts), so the heap scan finds the page.
pub const GD033504: Layout = Layout {
   build:     "d4213d3f6d595e3b8798256a4025d5789dfa1351",
   chain:     None,
   page_size: 0x3e70,
   slot:      0x3de4,
   signature: Some((0x3dd0, SIGNATURE_2_0)),
};

/// Discord 2.0.101321 for Linux, measured by T69: chain A in R28's shape,
/// the same path in snapshots of 4 of 4 starts, though the runtime's own read
/// missed it in 2 of 3 and the heap scan found the page.
pub const V2_0_101321: Layout = Layout {
   build:     "26e9f236452a9e7954f29fdb326c02c4d29ada31",
   chain:     Some(Chain { root: 0x18ce_cc20, entry_next: 5248, page_pointer: 6456 }),
   page_size: 0x4180,
   slot:      0x40d4,
   signature: Some((0x40c0, SIGNATURE_2_0)),
};

/// Discord 2.0.101652 for Linux, measured by R81: the page and slot of
/// 2.0.101321. The one path to the page that held in all 4 starts does not
/// fit [`Chain`], so the heap scan finds the page.
pub const V2_0_101652: Layout = Layout {
   build:     "e1e97e733f12496139c453c9003739af10b7ee64",
   chain:     None,
   page_size: 0x4180,
   slot:      0x40d4,
   signature: Some((0x40c0, SIGNATURE_2_0)),
};

/// The word 0x14 before the slot on 2.0.1 (B124's one probed start), on
/// 2.0.101321 (T69's 4 starts) and on 2.0.101652 (R81's 4 starts).
const SIGNATURE_2_0: u64 = 0x988b_8ddf_b4a2_2f65;

/// The layouts known, newest build first.
pub const LAYOUTS: &[Layout] = &[V2_0_101652, V2_0_101321, GD033504, G66C2368];

/// The layouts to try for the binary whose GNU build ID is `build` (in hex):
/// its own when it is known, else none.
fn layouts_for(build: Option<&str>) -> Vec<Layout> {
   LAYOUTS.iter().filter(|layout| build == Some(layout.build)).copied().collect()
}

/// How far past the page's start [`Chain::page_pointer`] points: the malloc
/// chunk's header, so the page's start is its user data.
const PAGE_POINTER_SKEW: u64 = 0x10;
/// The header's low 3 bits are malloc's flags, not size. `PREV_INUSE` (bit 0)
/// follows the chunk before the page, so it flips within a run while the
/// page stays put (R30 saw 0x4071 and 0x4070 on one page).
const HEADER_FLAGS: u64 = 7;
/// How far before the id the row's kind sits, so the key (kind in the low
/// half, id in the high half) is the 8 bytes from there.
const KIND_BEFORE_ID: usize = 4;
/// The most array bytes read. R28's array was 0x90 bytes; a far bigger one
/// means the static is something else.
const MAX_ARRAY: usize = 0x1000;
/// A chunk of the main arena (the `[heap]` mapping) never has malloc's
/// `IS_MMAPPED` (2) or `NON_MAIN_ARENA` (4) bit set, so only `PREV_INUSE` may
/// be: B108 saw a 0x4075 there that was data inside another chunk.
const MAIN_ARENA_FLAGS: u64 = 1;
/// The header bit that says the chunk before is in use. The chunk after the
/// ring page has it for as long as the page is not freed.
const PREV_INUSE: u64 = 1;
/// A main arena header's bits below the size: malloc's 3 flags, and one that
/// is never set as sizes are multiples of 16.
const BELOW_SIZE: u64 = 15;
/// The smallest chunk malloc hands out.
const MIN_CHUNK: u64 = 0x20;
/// The largest chunk taken to follow the page: 1 GB, far over any `[heap]`
/// seen (53 MB), all of which could be one free chunk.
const MAX_NEXT_CHUNK: u64 = 1 << 30;
/// The most a row key's kind word holds: kinds seen were odd, 1 to 0x71.
const MAX_KIND: u32 = 0xffff;
/// The most a row id holds: ids are per-start counters, seen up to 0x162.
const MAX_ID: u32 = 0xf_ffff;
/// How many heap bytes the scan reads at once, a multiple of 16 so a chunk's
/// header pair never straddles two reads.
const SCAN_STEP: usize = 1 << 20;
/// Lower addresses are never mapped, so an entry under it is not a pointer.
const MIN_POINTER: u64 = 0x10000;

/// Where the walk stopped.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Miss {
   /// The build has no chain A in its [`Layout`], so none was walked.
   NoChain,
   /// The static, or the array it points to, could not be read.
   NoArray,
   /// No array entry led to a page whose header is the layout's page size.
   NoPage,
   /// Entries led to more than one such page, so which is the list's is not
   /// known.
   ManyPages,
   /// The heap's range could not be read, so it was not scanned.
   NoHeap,
}

/// Which path found the ring page.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Found {
   Chain(usize),
   /// Chain A missed for the reason given, and the heap scan found `page`.
   Scan { chain: Miss, page: usize },
}

impl Found {
   const fn page(self) -> usize {
      match self {
         Self::Chain(page) | Self::Scan { page, .. } => page,
      }
   }
}

/// The ring page under `layout`: chain A's walk from the binary mapped at
/// `base`, or when it misses, the scan of `heap`. On a miss of the chain,
/// logs how far each array entry got; when both miss, gives both reasons.
fn find_page(
   memory: &impl Memory,
   layout: &Layout,
   base: usize,
   heap: Option<std::ops::Range<usize>>,
) -> Result<Found, (Miss, Miss)> {
   let chain = reach(memory, layout, base).and_then(|reached| {
      slot_of(layout, &reached).inspect_err(|_| {
         for (i, entry) in reached.iter().enumerate() {
            log::info!("ring row: entry {i}: {entry}");
         }
      })
   });
   let chain = match chain {
      Ok(slot) => return Ok(Found::Chain(slot - layout.slot)),
      Err(why) => why,
   };
   let scan = heap.map_or(Err(Miss::NoHeap), |heap| scan_heap(memory, layout, heap));
   scan.map(|page| Found::Scan { chain, page }).map_err(|scan| (chain, scan))
}

/// The ring page under the first of `layouts` that finds one, and that
/// layout; when none does, the last one's reasons.
fn find_page_in(
   memory: &impl Memory,
   layouts: &[Layout],
   base: usize,
   heap: Option<&std::ops::Range<usize>>,
) -> Result<(Found, Layout), (Miss, Miss)> {
   let mut missed = (Miss::NoChain, Miss::NoHeap);
   for layout in layouts {
      match find_page(memory, layout, base, heap.cloned()) {
         Ok(found) => return Ok((found, *layout)),
         Err(why) => missed = why,
      }
   }
   Err(missed)
}

/// Reads this process's memory, a fake image in tests.
pub trait Memory {
   /// `len` bytes at `addr`, or `None` when any of them cannot be read.
   fn read(&self, addr: usize, len: usize) -> Option<Vec<u8>>;

   fn read_u64(&self, addr: usize) -> Option<u64> {
      let bytes = self.read(addr, 8)?;
      Some(u64::from_le_bytes(bytes.get(..8)?.try_into().ok()?))
   }
}

/// The slot's address, walking chain A from the binary mapped at `base`.
/// Every entry of the array is tried, since which one leads to the page
/// changes per run, and the walk passes only when the entries that pass the
/// header check all name one page. `ring_row` runs the two steps itself, to
/// log the entries on a miss.
#[cfg(test)]
fn find_slot(memory: &impl Memory, layout: &Layout, base: usize) -> Result<usize, Miss> {
   slot_of(layout, &reach(memory, layout, base)?)
}

/// The slot the entries' walks name, from one pass over memory, so the log on
/// a miss shows the very reads that missed.
fn slot_of(layout: &Layout, reached: &[Reach]) -> Result<usize, Miss> {
   let mut found = None;
   for page in reached.iter().filter_map(|reach| reach.page(layout.page_size)) {
      match found {
         Some(seen) if seen != page => return Err(Miss::ManyPages),
         _ => found = Some(page),
      }
   }
   found.map(|page| page + layout.slot).ok_or(Miss::NoPage)
}

/// How far each array entry got along the chain, for the log on a miss.
fn reach(memory: &impl Memory, layout: &Layout, base: usize) -> Result<Vec<Reach>, Miss> {
   let chain = layout.chain.ok_or(Miss::NoChain)?;
   Ok(entries(memory, &chain, base)?.into_iter().map(|entry| reach_of(memory, &chain, entry)).collect())
}

/// What one array entry reached: R28's `Y` (the entry), `Z` (the pointer at
/// `Y + entry_next`), the page pointer at `Z + page_pointer` and the page's
/// header. A step that could not be read, or that is not a pointer, ends it
/// with `None`s.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Reach {
   y: u64,
   z: Option<u64>,
   page_pointer: Option<u64>,
   header: Option<u64>,
}

impl Reach {
   /// The page, when the header is a chunk of `page_size`.
   fn page(&self, page_size: u64) -> Option<usize> {
      let page = pointer(self.page_pointer?.checked_sub(PAGE_POINTER_SKEW)?)?;
      self.header.is_some_and(|header| is_page_header(header, page_size)).then_some(page)
   }
}

impl std::fmt::Display for Reach {
   fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
      fn word(value: Option<u64>) -> String {
         value.map_or_else(|| "-".to_owned(), |value| format!("{value:#x}"))
      }
      write!(
         f,
         "Y {:#x}, Z {}, page pointer {}, header {}",
         self.y,
         word(self.z),
         word(self.page_pointer),
         word(self.header)
      )
   }
}

/// Whether `header` is a chunk header of `page_size`, whatever its flag bits.
const fn is_page_header(header: u64, page_size: u64) -> bool {
   header & !HEADER_FLAGS == page_size
}

/// The array's entries, from the static in the binary mapped at `base`.
fn entries(memory: &impl Memory, chain: &Chain, base: usize) -> Result<Vec<u64>, Miss> {
   let array = memory
      .read_u64(base.wrapping_add(chain.root))
      .and_then(pointer)
      .ok_or(Miss::NoArray)?;
   // The array is a malloc chunk too: its size is in the header before it.
   let size = memory.read_u64(array.wrapping_sub(8)).ok_or(Miss::NoArray)? & !7;
   let len = usize::try_from(size.saturating_sub(8)).map_err(|_| Miss::NoArray)?;
   if !(8..=MAX_ARRAY).contains(&len) {
      return Err(Miss::NoArray);
   }
   let entries = memory.read(array, len).ok_or(Miss::NoArray)?;
   Ok(entries.as_chunks::<8>().0.iter().map(|entry| u64::from_le_bytes(*entry)).collect())
}

/// Follows array entry `entry` along the chain as far as it goes.
fn reach_of(memory: &impl Memory, chain: &Chain, entry: u64) -> Reach {
   let mut reach = Reach { y: entry, z: None, page_pointer: None, header: None };
   let read_at = |at: usize, offset: usize| memory.read_u64(at.checked_add(offset)?);
   let Some(y) = pointer(entry) else { return reach };
   reach.z = read_at(y, chain.entry_next);
   let Some(z) = reach.z.and_then(pointer) else { return reach };
   reach.page_pointer = read_at(z, chain.page_pointer);
   let Some(page) = reach.page_pointer.and_then(|at| pointer(at.checked_sub(PAGE_POINTER_SKEW)?)) else {
      return reach;
   };
   reach.header = page.checked_sub(8).and_then(|at| memory.read_u64(at));
   reach
}

/// Whether `header` is a header of `page_size` in the main arena.
const fn is_main_page_header(header: u64, page_size: u64) -> bool {
   header & !MAIN_ARENA_FLAGS == page_size
}

/// Whether `key` can be a row key: a small odd kind and an id that names a
/// row. The key is GPUI's `FocusId`, a `slotmap` key whose kind is the slot's
/// version, odd while the slot is in use; every kind read was (B191: 823 reads
/// in 59 starts). Half a pointer looks like an id with kind 0.
fn looks_like_key(key: u64) -> bool {
   let kind = u32::try_from(key & 0xffff_ffff).unwrap_or(u32::MAX);
   kind <= MAX_KIND && kind % 2 == 1 && (1..=MAX_ID).contains(&key_id(key))
}

/// Whether `header` can be that of the main arena chunk right after one in
/// use.
fn is_header_after_used(header: u64) -> bool {
   header & BELOW_SIZE == PREV_INUSE && (MIN_CHUNK..=MAX_NEXT_CHUNK).contains(&(header & !BELOW_SIZE))
}

/// Whether `page` can be the ring page under `layout`: a main arena chunk of
/// its page size, in use, whose slot holds a row key. The next chunk's header
/// tells it from a word inside another chunk's data that reads like the
/// page's header, with one like a key where the slot would be (B191).
fn is_ring_page(memory: &impl Memory, layout: &Layout, page: usize) -> bool {
   page
      .checked_sub(8)
      .and_then(|at| memory.read_u64(at))
      .is_some_and(|header| is_main_page_header(header, layout.page_size))
      && usize::try_from(layout.page_size)
         .ok()
         .and_then(|size| memory.read_u64(page.checked_add(size)?.checked_sub(8)?))
         .is_some_and(is_header_after_used)
      && page.checked_add(layout.slot).and_then(|slot| key_at(memory, slot)).is_some_and(looks_like_key)
}

/// Whether `page` holds the layout's signature.
fn is_signed(memory: &impl Memory, layout: &Layout, page: usize) -> bool {
   layout.signature.is_some_and(|(at, word)| {
      page.checked_add(at).and_then(|at| memory.read_u64(at)) == Some(word)
   })
}

/// The ring page, from a scan of `heap` (the main malloc arena, where every
/// page R28, R30, B108 and B124 found sat) for the one chunk that
/// [`is_ring_page`]; between several, the one [`is_signed`]. Chunks start
/// 16-aligned, so only those headers are read.
fn scan_heap(memory: &impl Memory, layout: &Layout, heap: std::ops::Range<usize>) -> Result<usize, Miss> {
   let pages = ring_pages(memory, layout, heap);
   match pages[..] {
      [] => Err(Miss::NoPage),
      [page] => Ok(page),
      _ => match pages.iter().filter(|&&page| is_signed(memory, layout, page)).collect::<Vec<_>>()[..] {
         [&page] => Ok(page),
         _ => Err(Miss::ManyPages),
      },
   }
}

/// Every chunk in `heap` that [`is_ring_page`].
fn ring_pages(memory: &impl Memory, layout: &Layout, heap: std::ops::Range<usize>) -> Vec<usize> {
   let mut found = Vec::new();
   let mut at = heap.start.next_multiple_of(16);
   while at < heap.end {
      let len = SCAN_STEP.min(heap.end - at) & !15;
      if len == 0 {
         break;
      }
      // A part that cannot be read (the heap shrank since its range was
      // read) holds no page to find.
      if let Some(bytes) = memory.read(at, len) {
         for (i, pair) in bytes.as_chunks::<16>().0.iter().enumerate() {
            let header = u64::from_le_bytes(pair[8..].try_into().unwrap_or_default());
            let page = at + 16 * i + 16;
            if is_main_page_header(header, layout.page_size) && is_ring_page(memory, layout, page) {
               found.push(page);
            }
         }
      }
      at += len;
   }
   found
}

/// `value` as an address, when it can be one.
fn pointer(value: u64) -> Option<usize> {
   usize::try_from(value).ok().filter(|_| value >= MIN_POINTER)
}

/// The key of the row at the slot `slot`: the kind word before the id, and
/// the id, read as one.
fn key_at(memory: &impl Memory, slot: usize) -> Option<u64> {
   memory.read_u64(slot.checked_sub(KIND_BEFORE_ID)?)
}

/// The id half of a row key; 0 names no row.
fn key_id(key: u64) -> u32 {
   u32::try_from(key >> 32).unwrap_or_default()
}

/// This process's memory.
#[cfg(target_os = "linux")]
struct Live;

#[cfg(target_os = "linux")]
impl Memory for Live {
   fn read(&self, addr: usize, len: usize) -> Option<Vec<u8>> {
      use crate::os::{
         DesktopOs,
         Os,
      };
      Os::read_memory(addr, len).filter(|bytes| bytes.len() == len)
   }
}

/// The key of the row the ring is on now, to give [`ring_row`] later in this
/// start.
#[cfg(target_os = "linux")]
pub fn ringed_row() -> Result<u64, UiRefusal> {
   let slot = live_slot()?;
   key_at(&Live, slot).ok_or(UiRefusal::Failed)
}

/// Puts the ring on the row whose key is `key`, as [`ringed_row`] read it in
/// this start, by writing it to the slot. The ring draws there at the list's
/// next update (B97 saw a pointer move over the list do it; R28 a Down or Up
/// key), and the next Down or Up steps from that row.
#[cfg(target_os = "linux")]
pub fn ring_row(key: u64) -> Result<(), UiRefusal> {
   put_key(key, live_slot)
}

/// Writes `key` to the slot `find_slot` gives, or refuses a key no row can
/// have before it looks for the slot.
#[cfg(target_os = "linux")]
fn put_key(
   key: u64,
   find_slot: impl FnOnce() -> Result<usize, UiRefusal>,
) -> Result<(), UiRefusal> {
   if !looks_like_key(key) {
      return Err(UiRefusal::Invalid);
   }
   let slot = find_slot()?;
   write_u64(slot - KIND_BEFORE_ID, key).then_some(()).ok_or(UiRefusal::Failed)
}

/// The slot's address in this process, walked now, with the page's header
/// checked again at the end.
#[cfg(target_os = "linux")]
fn live_slot() -> Result<usize, UiRefusal> {
   use crate::os::{
      DesktopOs,
      Os,
   };

   use std::sync::atomic::{
      AtomicUsize,
      Ordering,
   };

   /// The page the last call found, 0 for none: the page stays put within a
   /// run (R30), so it saves the walk and the scan while it checks out.
   static KEPT: AtomicUsize = AtomicUsize::new(0);
   /// Which of [`LAYOUTS`] the kept page was found under.
   static KEPT_LAYOUT: AtomicUsize = AtomicUsize::new(0);

   let kept = KEPT.load(Ordering::Relaxed);
   let kept_layout = LAYOUTS.get(KEPT_LAYOUT.load(Ordering::Relaxed)).copied().unwrap_or(G66C2368);
   let (page, layout) = if kept != 0 && is_ring_page(&Live, &kept_layout, kept) {
      (kept, kept_layout)
   } else {
      let image = &phoenix_runtime::state().ok_or(UiRefusal::Failed)?.image;
      let base = Os::image_base(image);
      let build = image.build_id.map(|id| id.to_string());
      let layouts = layouts_for(build.as_deref());
      if layouts.is_empty() {
         let build = build.as_deref().unwrap_or("no build ID");
         log::info!("ring row: no layout for this Discord build ({build})");
         return Err(UiRefusal::Failed);
      }
      // T84: how long the walk and the scan take, said when the scan ran.
      let started = std::time::Instant::now();
      let heap = main_heap();
      let found = find_page_in(&Live, &layouts, base, heap.as_ref());
      let took = started.elapsed().as_secs_f64() * 1000.0;
      // T97: the [heap] size the scan read, so a miss start gives ms per MB.
      let mb = heap.map_or(0, |heap| heap.len() >> 20);
      let found = found.map_err(|(chain, scan)| {
         log::info!(
            "ring row: chain A missed ({chain:?}), and so did the heap scan ({scan:?}) over {mb} MB in {took:.1} ms"
         );
         UiRefusal::Failed
      })?;
      let (found, layout) = found;
      if let Found::Scan { chain, page } = found {
         log::info!(
            "ring row: chain A missed ({chain:?}); the heap scan found the page at {page:#x} over {mb} MB in {took:.1} ms"
         );
      }
      KEPT.store(found.page(), Ordering::Relaxed);
      let index = LAYOUTS.iter().position(|known| known.build == layout.build).unwrap_or(0);
      KEPT_LAYOUT.store(index, Ordering::Relaxed);
      (found.page(), layout)
   };
   let slot = page + layout.slot;
   // Discord may have freed the page since the walk: read its header again
   // right before the use, to keep that window as short as it can be.
   if !Live.read_u64(page - 8).is_some_and(|header| is_page_header(header, layout.page_size)) {
      log::info!("ring row: the page went away after the walk");
      return Err(UiRefusal::Failed);
   }
   Ok(slot)
}

/// The main malloc arena's range in this process, the `[heap]` line of its
/// maps.
#[cfg(target_os = "linux")]
fn main_heap() -> Option<std::ops::Range<usize>> {
   let maps = std::fs::read_to_string("/proc/self/maps").ok()?;
   heap_in_maps(&maps)
}

/// The `[heap]` range in the text of a maps file.
fn heap_in_maps(maps: &str) -> Option<std::ops::Range<usize>> {
   let line = maps.lines().find(|line| line.trim_end().ends_with("[heap]"))?;
   let (start, end) = line.split_whitespace().next()?.split_once('-')?;
   let start = usize::from_str_radix(start, 16).ok()?;
   let end = usize::from_str_radix(end, 16).ok()?;
   (start < end).then_some(start..end)
}

/// Writes `value` at `addr` in this process, false when the page is not
/// writable or no longer mapped. `process_vm_writev` checks the range, so a
/// page Discord freed since the walk gives false instead of a fault.
#[cfg(target_os = "linux")]
fn write_u64(addr: usize, value: u64) -> bool {
   let bytes = value.to_le_bytes();
   let local = libc::iovec {
      iov_base: bytes.as_ptr().cast_mut().cast(),
      iov_len:  bytes.len(),
   };
   let remote = libc::iovec {
      iov_base: addr as *mut libc::c_void,
      iov_len:  bytes.len(),
   };
   // SAFETY: `local` names `bytes`, 8 readable bytes alive for the call, and
   // the kernel checks `remote` instead of faulting.
   let written = unsafe {
      libc::process_vm_writev(libc::getpid(), &raw const local, 1, &raw const remote, 1, 0)
   };
   usize::try_from(written).is_ok_and(|written| written == bytes.len())
}

#[cfg(test)]
#[path = "ring_slot_tests.rs"]
mod tests;
