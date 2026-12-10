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
/// The page's malloc chunk header: size 0x4070 with the in-use bit of the
/// chunk before it.
const PAGE_HEADER: u64 = 0x4071;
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
   /// No array entry led to a page whose header reads [`PAGE_HEADER`].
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
/// header check all name one page.
pub fn find_slot(memory: &impl Memory, base: usize) -> Result<usize, Miss> {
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
   let mut found = None;
   for entry in entries.as_chunks::<8>().0 {
      let Some(page) = page_of(memory, u64::from_le_bytes(*entry)) else {
         continue;
      };
      match found {
         Some(seen) if seen != page => return Err(Miss::ManyPages),
         _ => found = Some(page),
      }
   }
   found.map(|page| page + SLOT).ok_or(Miss::NoPage)
}

/// The page array entry `entry` leads to, when its header checks out.
fn page_of(memory: &impl Memory, entry: u64) -> Option<usize> {
   let entry = pointer(entry)?;
   let next = pointer(memory.read_u64(entry.checked_add(ENTRY_NEXT)?)?)?;
   let page = memory.read_u64(next.checked_add(PAGE_POINTER)?)?;
   let page = pointer(page.checked_sub(PAGE_POINTER_SKEW)?)?;
   (memory.read_u64(page.checked_sub(8)?)? == PAGE_HEADER).then_some(page)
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
   let slot = find_slot(&Live, Os::image_base(image)).map_err(|miss| {
      log::info!("ring row: chain A missed ({miss:?})");
      UiRefusal::Failed
   })?;
   // Discord may have freed the page since the walk: read its header again
   // right before the write, to keep that window as short as it can be.
   if Live.read_u64(slot - SLOT - 8) != Some(PAGE_HEADER) {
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
