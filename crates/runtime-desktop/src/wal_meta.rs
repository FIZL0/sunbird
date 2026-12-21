//! Reads one row of a table in Phoenix's cache (`meta`, `guilds` and the like)
//! as Phoenix last committed it, write-ahead log included.
//!
//! [`phoenix_runtime::store`] opens the cache `immutable` (it must take no
//! locks inside Phoenix's process), so it sees only what Phoenix has
//! checkpointed, which can be a minute behind: `selected` then names the
//! channel open before. This walks the table's b-tree by hand with plain
//! reads, taking each page from the newest committed log frame that holds it,
//! else from the database file. It takes no lock and maps nothing, so it
//! cannot disturb Phoenix's connection; a page torn by a write in progress
//! fails to parse and gives `None`.

use std::{
   collections::HashMap,
   fs::File,
   io::{
      Read,
      Seek,
      SeekFrom,
   },
   path::Path,
};

/// Deeper than any real b-tree, so a corrupt child pointer cannot loop.
const MOST_DEPTH: usize = 20;
/// A row this module reads is a few hundred bytes; a bigger one is not read.
const MOST_PAYLOAD: usize = 1 << 20;
const WAL_HEADER: usize = 32;
const FRAME_HEADER: usize = 24;
const INTERIOR_INDEX: u8 = 0x02;
const LEAF_INDEX: u8 = 0x0a;

/// The text or blob in the second column of the row keyed `key` in the
/// `WITHOUT ROWID` table whose b-tree starts at page `root` (`meta`'s
/// `rootpage` in `sqlite_master`, which never moves).
pub fn row(database: &Path, root: u32, key: &str) -> Option<Vec<u8>> {
   Pages::open(database)?.find(root, key.as_bytes())
}

fn be16(bytes: &[u8], at: usize) -> Option<usize> {
   Some(u16::from_be_bytes(bytes.get(at..at + 2)?.try_into().ok()?).into())
}

fn be32(bytes: &[u8], at: usize) -> Option<u32> {
   Some(u32::from_be_bytes(bytes.get(at..at + 4)?.try_into().ok()?))
}

/// SQLite's varint at `at`: its value and length.
fn varint(bytes: &[u8], at: usize) -> Option<(u64, usize)> {
   let mut value = 0u64;
   for i in 0..9 {
      let byte = *bytes.get(at + i)?;
      if i == 8 {
         return Some(((value << 8) | u64::from(byte), 9));
      }
      value = (value << 7) | u64::from(byte & 0x7f);
      if byte & 0x80 == 0 {
         return Some((value, i + 1));
      }
   }
   None
}

/// The byte length of a record column of serial type `serial`.
fn serial_len(serial: u64) -> Option<usize> {
   Some(match serial {
      0 | 8 | 9 | 12 | 13 => 0,
      1 => 1,
      2 => 2,
      3 => 3,
      4 => 4,
      5 => 6,
      6 | 7 => 8,
      10 | 11 => return None,
      n => usize::try_from((n - 12) / 2).ok()?,
   })
}

/// A record's columns, as serial type and byte range, from its payload.
fn columns(payload: &[u8]) -> Option<Vec<(u64, std::ops::Range<usize>)>> {
   let (header, mut at) = varint(payload, 0)?;
   let header = usize::try_from(header).ok()?;
   let mut body = header;
   let mut out = Vec::new();
   while at < header {
      let (serial, len) = varint(payload, at)?;
      at += len;
      let size = serial_len(serial)?;
      out.push((serial, body..body.checked_add(size)?));
      body += size;
   }
   Some(out)
}

/// Text and blob columns, the only kinds this module compares or returns.
const fn is_bytes(serial: u64) -> bool {
   serial >= 12
}

struct Pages {
   db:        File,
   wal:       Option<File>,
   page_size: usize,
   /// Usable bytes per page, the page size less reserved space.
   usable:    usize,
   /// Page number to the offset of its newest committed log frame's page.
   frames:    HashMap<u32, u64>,
}

impl Pages {
   fn open(database: &Path) -> Option<Self> {
      let mut db = File::open(database).ok()?;
      let mut header = [0u8; 100];
      db.read_exact(&mut header).ok()?;
      if !header.starts_with(b"SQLite format 3\0") {
         return None;
      }
      let page_size = match be16(&header, 16)? {
         1 => 65536,
         size => size,
      };
      let usable = page_size.checked_sub(usize::from(header[20]))?;
      let mut name = database.as_os_str().to_owned();
      name.push("-wal");
      let mut pages = Self {
         db,
         wal: File::open(name).ok(),
         page_size,
         usable,
         frames: HashMap::new(),
      };
      pages.read_frames();
      Some(pages)
   }

   /// Indexes the log's committed frames: frames count only while their
   /// salts match the log header's, and only up to the last commit frame.
   fn read_frames(&mut self) {
      let Some(wal) = self.wal.as_mut() else {
         return;
      };
      let mut header = [0u8; WAL_HEADER];
      if wal.seek(SeekFrom::Start(0)).is_err() || wal.read_exact(&mut header).is_err() {
         return;
      }
      if be32(&header, 8).and_then(|size| usize::try_from(size).ok()) != Some(self.page_size) {
         return;
      }
      let salts = &header[16..24];
      let step = (FRAME_HEADER + self.page_size) as u64;
      let mut pending = HashMap::new();
      let mut at = WAL_HEADER as u64;
      let mut frame = [0u8; FRAME_HEADER];
      loop {
         if wal.seek(SeekFrom::Start(at)).is_err() || wal.read_exact(&mut frame).is_err() {
            break;
         }
         if frame[8..16] != *salts {
            break;
         }
         let (Some(page), Some(commit)) = (be32(&frame, 0), be32(&frame, 4)) else {
            break;
         };
         pending.insert(page, at + FRAME_HEADER as u64);
         if commit != 0 {
            self.frames.extend(pending.drain());
         }
         at += step;
      }
   }

   fn page(&mut self, number: u32) -> Option<Vec<u8>> {
      let mut page = vec![0u8; self.page_size];
      let (file, at) = match self.frames.get(&number) {
         Some(&at) => (self.wal.as_mut()?, at),
         None => (&mut self.db, u64::from(number.checked_sub(1)?) * self.page_size as u64),
      };
      file.seek(SeekFrom::Start(at)).ok()?;
      file.read_exact(&mut page).ok()?;
      Some(page)
   }

   /// Up to `want` bytes of the payload of the index cell at `at`, following
   /// its overflow pages.
   fn payload(&mut self, page: &[u8], at: usize, want: usize) -> Option<Vec<u8>> {
      let (size, len) = varint(page, at)?;
      let size = usize::try_from(size).ok()?;
      let start = at + len;
      let usable = self.usable;
      let most_local = (usable - 12) * 64 / 255 - 23;
      let least_local = (usable - 12) * 32 / 255 - 23;
      let local = if size <= most_local {
         size
      } else {
         let k = least_local + (size - least_local) % (usable - 4);
         if k <= most_local { k } else { least_local }
      };
      let want = want.min(size);
      let mut out = page.get(start..start + local.min(want))?.to_vec();
      if out.len() >= want || local == size {
         return Some(out);
      }
      let mut next = be32(page, start + local)?;
      while out.len() < want && out.len() <= MOST_PAYLOAD {
         let overflow = self.page(next)?;
         let take = (usable - 4).min(want - out.len());
         out.extend_from_slice(overflow.get(4..4 + take)?);
         next = be32(&overflow, 0)?;
         if next == 0 {
            break;
         }
      }
      (out.len() >= want).then_some(out)
   }

   /// How the key of the index cell at `at` compares with `key`, and, when
   /// they are equal, column 1 of its record.
   fn cell(
      &mut self,
      page: &[u8],
      at: usize,
      key: &[u8],
   ) -> Option<(std::cmp::Ordering, Option<Vec<u8>>)> {
      // Enough for the record header and a short key in all but odd rows.
      let head = self.payload(page, at, 256)?;
      let mut cols = columns(&head)?;
      let (serial, range) = cols.first()?.clone();
      let head = if range.end > head.len() {
         self.payload(page, at, range.end)?
      } else {
         head
      };
      // Numbers sort before text and blobs after it; meta's keys are all text.
      let order = match serial {
         n if is_bytes(n) && n % 2 == 1 => head.get(range)?.cmp(key),
         n if is_bytes(n) => std::cmp::Ordering::Greater,
         _ => std::cmp::Ordering::Less,
      };
      if order != std::cmp::Ordering::Equal {
         return Some((order, None));
      }
      let (serial, range) = cols.swap_remove(1);
      if !is_bytes(serial) || range.end > MOST_PAYLOAD {
         return Some((order, None));
      }
      let full = self.payload(page, at, range.end)?;
      Some((order, Some(full.get(range)?.to_vec())))
   }

   /// Walks the index b-tree from `root` to the row keyed `key`.
   fn find(&mut self, root: u32, key: &[u8]) -> Option<Vec<u8>> {
      let mut number = root;
      for _ in 0..MOST_DEPTH {
         let page = self.page(number)?;
         let base = if number == 1 { 100 } else { 0 };
         let kind = *page.get(base)?;
         let cells = be16(&page, base + 3)?;
         let interior = match kind {
            INTERIOR_INDEX => true,
            LEAF_INDEX => false,
            _ => return None,
         };
         let pointers = base + if interior { 12 } else { 8 };
         let mut child = None;
         for i in 0..cells {
            let at = be16(&page, pointers + i * 2)?;
            let payload_at = if interior { at + 4 } else { at };
            match self.cell(&page, payload_at, key)? {
               (std::cmp::Ordering::Equal, value) => return value,
               (std::cmp::Ordering::Greater, _) => {
                  child = Some(be32(&page, at)?);
                  break;
               },
               (std::cmp::Ordering::Less, _) => {},
            }
         }
         if !interior {
            return None;
         }
         number = match child {
            Some(child) => child,
            None => be32(&page, base + 8)?,
         };
      }
      None
   }
}

#[cfg(test)]
mod tests {
   use rusqlite::Connection;

   use super::row;

   #[test]
   fn reads_rows_the_log_holds() {
      let dir = std::env::temp_dir().join(format!("phoenix-wal-meta-{}", std::process::id()));
      let _ = std::fs::remove_dir_all(&dir);
      std::fs::create_dir_all(&dir).unwrap();
      let path = dir.join("cache.sqlite");
      let conn = Connection::open(&path).unwrap();
      conn
         .execute_batch(
            "PRAGMA page_size = 8192; PRAGMA journal_mode = WAL; PRAGMA wal_autocheckpoint = 0;
             CREATE TABLE meta (k TEXT PRIMARY KEY NOT NULL, v BLOB NOT NULL) WITHOUT ROWID;",
         )
         .unwrap();
      let put = |key: &str, value: &[u8]| {
         conn
            .execute("INSERT OR REPLACE INTO meta (k, v) VALUES (?1, ?2)", (key, value))
            .unwrap();
      };
      // Enough rows, some with overflow pages, for interior pages.
      for i in 0..400 {
         put(&format!("message_rows:{i:020}"), &vec![b'x'; 9000 + i]);
      }
      put("selected", br#"{"channel_id":"1"}"#);
      conn.execute_batch("PRAGMA wal_checkpoint(TRUNCATE);").unwrap();
      let root: u32 = conn
         .query_row("SELECT rootpage FROM sqlite_master WHERE name = 'meta'", [], |row| {
            row.get(0)
         })
         .unwrap();
      let meta = |key: &str| row(&path, root, key);
      assert_eq!(meta("selected").as_deref(), Some(&br#"{"channel_id":"1"}"#[..]));
      // Committed only to the log, which the open connection keeps.
      put("selected", br#"{"channel_id":"2"}"#);
      put("zzz", b"last");
      assert_eq!(meta("selected").as_deref(), Some(&br#"{"channel_id":"2"}"#[..]));
      assert_eq!(meta("zzz").as_deref(), Some(&b"last"[..]));
      assert_eq!(meta("message_rows:00000000000000000007").map(|v| v.len()), Some(9007));
      assert_eq!(meta("missing"), None);
      drop(conn);
      std::fs::remove_dir_all(&dir).unwrap();
   }
}
