//! The names of the open channel and its server, read from Phoenix's cache.
//!
//! Channel rows are keyed `<guild>:<channel>` and guild and user rows by id,
//! each id padded to 20 digits; a DM's guild is all zeros. Threads have no row,
//! so they have no name here.

use std::{
   path::{
      Path,
      PathBuf,
   },
   sync::{
      Mutex,
      PoisonError,
   },
};

use crate::wal_meta;
use phoenix_runtime::{
   HereNames,
   store::{
      self,
      Cell,
   },
};

/// The names last read, by database and channel: a plugin may ask every
/// second, and names seldom change while a channel stays open.
static LAST: Mutex<Option<(PathBuf, String, HereNames)>> = Mutex::new(None);

#[derive(serde::Deserialize)]
struct Selected {
   channel_id: String,
   guild_id:   Option<String>,
}

/// An id as a row key, or `None` when it is not one.
fn key(id: &str) -> Option<String> {
   (!id.is_empty() && id.len() <= 20 && id.bytes().all(|byte| byte.is_ascii_digit()))
      .then(|| format!("{id:0>20}"))
}

fn text(database: &Path, sql: &str, arg: String, column: &str) -> Option<String> {
   store::query(database, sql, &[arg])
      .ok()?
      .first(column)
      .and_then(Cell::text)
      .filter(|text| !text.is_empty())
      .map(str::to_owned)
}

fn user_name(database: &Path, id: &str) -> Option<String> {
   text(
      database,
      "SELECT coalesce(json_extract(CAST(v AS TEXT), '$.global_name'), \
       json_extract(CAST(v AS TEXT), '$.username')) AS name FROM users WHERE k = ?",
      key(id)?,
      "name",
   )
}

/// A channel's own name, or for a DM without one, its people's names.
fn channel_name(database: &Path, guild: &str, channel: &str) -> Option<String> {
   let row = format!("{guild}:{}", key(channel)?);
   let rows = store::query(
      database,
      "SELECT json_extract(CAST(v AS TEXT), '$.name') AS name, \
       json_extract(CAST(v AS TEXT), '$.recipient_ids') AS people FROM channels WHERE k = ?",
      &[row],
   )
   .ok()?;
   if let Some(name) = rows.first("name").and_then(Cell::text).filter(|name| !name.is_empty()) {
      return Some(name.to_owned());
   }
   let people: Vec<String> = serde_json::from_str(rows.first("people")?.text()?).ok()?;
   let names = people
      .iter()
      .filter_map(|id| user_name(database, id))
      .collect::<Vec<_>>();
   (!names.is_empty()).then(|| names.join(", "))
}

fn read(database: &Path, selected: &Selected) -> HereNames {
   let guild = selected
      .guild_id
      .as_deref()
      .filter(|id| !id.trim_start_matches('0').is_empty())
      .and_then(key);
   let channel = channel_name(
      database,
      guild.as_deref().unwrap_or("00000000000000000000"),
      &selected.channel_id,
   );
   let guild = guild.and_then(|row| {
      text(
         database,
         "SELECT json_extract(CAST(v AS TEXT), '$.properties.name') AS name FROM guilds \
          WHERE k = ?",
         row,
         "name",
      )
   });
   HereNames { channel, guild }
}

/// The channel open now.
fn selected(database: &Path) -> Option<Selected> {
   meta(database, "selected")
      .and_then(|raw| serde_json::from_str(&raw).ok())
      .or_else(|| serde_json::from_str(&store::meta(database, "selected").ok()??).ok())
}

/// The id of the channel open now, read as the names are, so the two agree.
pub fn selected_channel(database: &Path) -> Option<String> {
   selected(database).map(|selected| selected.channel_id)
}

/// The names of the channel open now and of its server.
pub fn here_names() -> HereNames {
   let Some(database) =
      phoenix_runtime::state().and_then(|state| store::database(&state.files_dir()).ok())
   else {
      return HereNames::default();
   };
   let Some(selected) = selected(&database) else {
      return HereNames::default();
   };
   let mut last = LAST.lock().unwrap_or_else(PoisonError::into_inner);
   if let Some((path, channel, names)) = last.as_ref()
      && *path == database
      && *channel == selected.channel_id
   {
      return names.clone();
   }
   let names = read(&database, &selected);
   // A channel the cache has no row for yet may have one by the next ask.
   if names.channel.is_some() {
      *last = Some((database, selected.channel_id, names.clone()));
   }
   names
}

/// A `meta` row as Phoenix last committed it. The store reads only what
/// Phoenix has checkpointed, up to a minute behind, so the row comes from the
/// write-ahead log when it is there, else from the store.
fn meta(database: &Path, key: &str) -> Option<String> {
   meta_from(database, meta_root(database), key, || {
      store::meta(database, key).ok().flatten()
   })
}

/// `meta`'s root page in `sqlite_master`, which never moves.
fn meta_root(database: &Path) -> Option<u32> {
   let rows = store::query(
      database,
      "SELECT rootpage FROM sqlite_master WHERE name = 'meta'",
      &[],
   )
   .ok()?;
   match rows.first("rootpage") {
      Some(Cell::Integer(root)) => u32::try_from(*root).ok(),
      _ => None,
   }
}

fn meta_from(
   database: &Path,
   root: Option<u32>,
   key: &str,
   store: impl FnOnce() -> Option<String>,
) -> Option<String> {
   root
      .and_then(|root| wal_meta::row(database, root, key))
      .and_then(|raw| String::from_utf8(raw).ok())
      .or_else(store)
}

#[cfg(test)]
mod tests {
   use rusqlite::{
      Connection,
      OpenFlags,
   };

   use super::{
      key,
      meta_from,
   };

   /// The open channel's id agrees with Phoenix's newest commit, not the last
   /// checkpoint the immutable store sees.
   #[test]
   fn selected_follows_the_log() {
      let dir = std::env::temp_dir().join(format!("phoenix-place-meta-{}", std::process::id()));
      let _ = std::fs::remove_dir_all(&dir);
      std::fs::create_dir_all(&dir).unwrap();
      let path = dir.join("cache.sqlite");
      let conn = Connection::open(&path).unwrap();
      conn
         .execute_batch(
            "PRAGMA journal_mode = WAL; PRAGMA wal_autocheckpoint = 0;
             CREATE TABLE meta (k TEXT PRIMARY KEY NOT NULL, v BLOB NOT NULL) WITHOUT ROWID;",
         )
         .unwrap();
      let put = |value: &[u8]| {
         conn
            .execute("INSERT OR REPLACE INTO meta (k, v) VALUES ('selected', ?1)", [value])
            .unwrap();
      };
      put(br#"{"channel_id":"1"}"#);
      conn.execute_batch("PRAGMA wal_checkpoint(TRUNCATE);").unwrap();
      let root: u32 = conn
         .query_row("SELECT rootpage FROM sqlite_master WHERE name = 'meta'", [], |row| {
            row.get(0)
         })
         .unwrap();
      // J: Phoenix commits the new channel to the log only.
      put(br#"{"channel_id":"2"}"#);
      // What the store reads on Linux: the file alone, opened immutable.
      let immutable = || {
         let uri = format!("file:{}?immutable=1", path.display());
         let flags = OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_URI;
         Connection::open_with_flags(&uri, flags)
            .unwrap()
            .query_row("SELECT CAST(v AS TEXT) FROM meta WHERE k = 'selected'", [], |row| {
               row.get::<_, String>(0)
            })
            .ok()
      };
      assert_eq!(immutable().as_deref(), Some(r#"{"channel_id":"1"}"#), "the store lags");
      assert_eq!(
         meta_from(&path, Some(root), "selected", immutable).as_deref(),
         Some(r#"{"channel_id":"2"}"#),
      );
      // No root, or a row the log lacks: the store's answer.
      assert_eq!(
         meta_from(&path, None, "selected", immutable).as_deref(),
         Some(r#"{"channel_id":"1"}"#),
      );
      assert_eq!(meta_from(&path, Some(root), "me", || Some("x".into())).as_deref(), Some("x"));
      drop(conn);
      std::fs::remove_dir_all(&dir).unwrap();
   }

   #[test]
   fn ids_pad_to_row_keys() {
      assert_eq!(key("1234").as_deref(), Some("00000000000000001234"));
      assert_eq!(key("12345678901234567890").as_deref(), Some("12345678901234567890"));
      assert_eq!(key(""), None);
      assert_eq!(key("12a"), None);
      assert_eq!(key("123456789012345678901"), None);
   }
}
