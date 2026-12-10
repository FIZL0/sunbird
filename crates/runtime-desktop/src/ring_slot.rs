//! The ring slot: the word Discord keeps the ringed row's id in, for the DM
//! list and a server's channel list alike (R27). Writing a row's id there
//! moves the blue row ring to that row, so a plugin can put the ring on a row
//! without walking to it with Down and Up.
//!
//! The slot sits at a fixed offset inside a 16 KB heap page whose address
//! changes each run, and R28 found a pointer chain from the binary's data to
//! that page (chain A in `journal/2026-12-10-R28-ring-slot-survives-restart`).
//! The offsets below are the Linux `discord-phoenix` build R28 measured; on
//! any other build the chain's checks fail and the call is refused, so the
//! caller falls back to the keys.

#[cfg(target_os = "linux")] use phoenix_runtime::UiRefusal;

/// The static in the binary's data that points to an array of pointers.
const ROOT: usize = 0x18ae_00a8;
/// Where an array entry keeps the next pointer.
const ENTRY_NEXT: usize = 5248;
/// Where that object keeps a pointer 0x10 past the page's start.
const PAGE_POINTER: usize = 6440;
/// How far past the page's start [`PAGE_POINTER`] points: the malloc chunk's
/// header, so the page's start is its user data.
const PAGE_POINTER_SKEW: u64 = 0x10;
/// The page's malloc chunk size, its header with the flag bits masked.
const PAGE_SIZE: u64 = 0x4070;
/// The header's low 3 bits are malloc's flags, not size. `PREV_INUSE` (bit 0)
/// follows the chunk before the page, so it flips within a run while the
/// page stays put (R30 saw 0x4071 and 0x4070 on one page).
const HEADER_FLAGS: u64 = 7;
/// The slot's offset from the page's start.
const SLOT: usize = 0x3fdc;
/// The most array bytes read. R28's array was 0x90 bytes; a far bigger one
/// means the static is something else.
const MAX_ARRAY: usize = 0x1000;
/// Lower addresses are never mapped, so an entry under it is not a pointer.
const MIN_POINTER: u64 = 0x10000;

/// Where the walk stopped.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Miss {
   /// The static, or the array it points to, could not be read.
   NoArray,
   /// No array entry led to a page whose header is [`PAGE_SIZE`].
   NoPage,
   /// Entries led to more than one such page, so which is the list's is not
   /// known.
   ManyPages,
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
fn find_slot(memory: &impl Memory, base: usize) -> Result<usize, Miss> {
   slot_of(&reach(memory, base)?)
}

/// The slot the entries' walks name, from one pass over memory, so the log on
/// a miss shows the very reads that missed.
fn slot_of(reached: &[Reach]) -> Result<usize, Miss> {
   let mut found = None;
   for page in reached.iter().filter_map(Reach::page) {
      match found {
         Some(seen) if seen != page => return Err(Miss::ManyPages),
         _ => found = Some(page),
      }
   }
   found.map(|page| page + SLOT).ok_or(Miss::NoPage)
}

/// How far each array entry got along the chain, for the log on a miss.
fn reach(memory: &impl Memory, base: usize) -> Result<Vec<Reach>, Miss> {
   Ok(entries(memory, base)?.into_iter().map(|entry| reach_of(memory, entry)).collect())
}

/// What one array entry reached: R28's `Y` (the entry), `Z` (the pointer at
/// `Y + 5248`), the page pointer at `Z + 6440` and the page's header. A step
/// that could not be read, or that is not a pointer, ends it with `None`s.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Reach {
   y: u64,
   z: Option<u64>,
   page_pointer: Option<u64>,
   header: Option<u64>,
}

impl Reach {
   /// The page, when the header checks out.
   fn page(&self) -> Option<usize> {
      let page = pointer(self.page_pointer?.checked_sub(PAGE_POINTER_SKEW)?)?;
      self.header.is_some_and(is_page_header).then_some(page)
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

/// Whether `header` is the page's chunk header, whatever its flag bits.
const fn is_page_header(header: u64) -> bool {
   header & !HEADER_FLAGS == PAGE_SIZE
}

/// The array's entries, from the static in the binary mapped at `base`.
fn entries(memory: &impl Memory, base: usize) -> Result<Vec<u64>, Miss> {
   let array = memory
      .read_u64(base.wrapping_add(ROOT))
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
fn reach_of(memory: &impl Memory, entry: u64) -> Reach {
   let mut reach = Reach { y: entry, z: None, page_pointer: None, header: None };
   let read_at = |at: usize, offset: usize| memory.read_u64(at.checked_add(offset)?);
   let Some(y) = pointer(entry) else { return reach };
   reach.z = read_at(y, ENTRY_NEXT);
   let Some(z) = reach.z.and_then(pointer) else { return reach };
   reach.page_pointer = read_at(z, PAGE_POINTER);
   let Some(page) = reach.page_pointer.and_then(|at| pointer(at.checked_sub(PAGE_POINTER_SKEW)?)) else {
      return reach;
   };
   reach.header = page.checked_sub(8).and_then(|at| memory.read_u64(at));
   reach
}

/// `value` as an address, when it can be one.
fn pointer(value: u64) -> Option<usize> {
   usize::try_from(value).ok().filter(|_| value >= MIN_POINTER)
}

/// Puts the ring on the row whose id is `id`, by writing it to the slot.
/// In F47a's live check the ring drew there within a second with no key;
/// R28 saw it wait for the list's next update (a Down or Up key).
#[cfg(target_os = "linux")]
pub fn ring_row(id: u32) -> Result<(), UiRefusal> {
   use crate::os::{
      DesktopOs,
      Os,
   };

   struct Live;
   impl Memory for Live {
      fn read(&self, addr: usize, len: usize) -> Option<Vec<u8>> {
         Os::read_memory(addr, len).filter(|bytes| bytes.len() == len)
      }
   }

   if id == 0 {
      return Err(UiRefusal::Invalid);
   }
   let image = &phoenix_runtime::state().ok_or(UiRefusal::Failed)?.image;
   let base = Os::image_base(image);
   let miss = |miss: Miss| {
      log::info!("ring row: chain A missed ({miss:?})");
      UiRefusal::Failed
   };
   let reached = reach(&Live, base).map_err(miss)?;
   let slot = slot_of(&reached).map_err(|why| {
      for (i, entry) in reached.iter().enumerate() {
         log::info!("ring row: entry {i}: {entry}");
      }
      miss(why)
   })?;
   // Discord may have freed the page since the walk: read its header again
   // right before the write, to keep that window as short as it can be.
   if !Live.read_u64(slot - SLOT - 8).is_some_and(is_page_header) {
      log::info!("ring row: the page went away before the write");
      return Err(UiRefusal::Failed);
   }
   write_u32(slot, id).then_some(()).ok_or(UiRefusal::Failed)
}

/// Writes `value` at `addr` in this process, false when the page is not
/// writable or no longer mapped. `process_vm_writev` checks the range, so a
/// page Discord freed since the walk gives false instead of a fault.
#[cfg(target_os = "linux")]
fn write_u32(addr: usize, value: u32) -> bool {
   let bytes = value.to_le_bytes();
   let local = libc::iovec {
      iov_base: bytes.as_ptr().cast_mut().cast(),
      iov_len:  bytes.len(),
   };
   let remote = libc::iovec {
      iov_base: addr as *mut libc::c_void,
      iov_len:  bytes.len(),
   };
   // SAFETY: `local` names `bytes`, 4 readable bytes alive for the call, and
   // the kernel checks `remote` instead of faulting.
   let written = unsafe {
      libc::process_vm_writev(libc::getpid(), &raw const local, 1, &raw const remote, 1, 0)
   };
   usize::try_from(written).is_ok_and(|written| written == bytes.len())
}

#[cfg(test)]
#[path = "ring_slot_tests.rs"]
mod tests;
