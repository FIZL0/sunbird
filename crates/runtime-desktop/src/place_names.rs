//! The names of the open channel and its server, read from Phoenix's cache.
//!
//! Channel rows are keyed `<guild>:<channel>` and guild and user rows by id,
//! each id padded to 20 digits; a DM's guild is all zeros. Threads have no row,
//! so they have no name here. Rows are read through the write-ahead log: a
//! server's row can stay there, unseen by the store, for a whole session.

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

/// Names by the database and channel they were read for.
type Kept = (PathBuf, String, HereNames);

/// The names last read: a plugin may ask every second, and names seldom
/// change while a channel stays open.
static LAST: Mutex<Option<Kept>> = Mutex::new(None);

#[derive(serde::Deserialize)]
struct Selected {
   channel_id: String,
   guild_id:   Option<String>,
}

#[derive(serde::Deserialize)]
struct Channel {
   name:          Option<String>,
   recipient_ids: Option<Vec<String>>,
}

#[derive(serde::Deserialize)]
struct Guild {
   properties: GuildProperties,
}

#[derive(serde::Deserialize)]
struct GuildProperties {
   name: String,
}

#[derive(serde::Deserialize)]
struct User {
   global_name: Option<String>,
   username:    Option<String>,
}

/// An id as a row key, or `None` when it is not one.
fn key(id: &str) -> Option<String> {
   (!id.is_empty() && id.len() <= 20 && id.bytes().all(|byte| byte.is_ascii_digit()))
      .then(|| format!("{id:0>20}"))
}

/// The row keyed `key` in `table`, as Phoenix last committed it.
fn row<T: serde::de::DeserializeOwned>(database: &Path, table: &str, key: &str) -> Option<T> {
   let raw = newest(database, root_page(database, table), key, || {
      store::query(
         database,
         &format!("SELECT CAST(v AS TEXT) AS v FROM {table} WHERE k = ?"),
         &[key.to_owned()],
      )
      .ok()?
      .first("v")?
      .text()
      .map(str::to_owned)
   })?;
   serde_json::from_str(&raw).ok()
}

fn user_name(database: &Path, id: &str) -> Option<String> {
   let user: User = row(database, "users", &key(id)?)?;
   user.global_name.or(user.username).filter(|name| !name.is_empty())
}

/// A channel's own name, or for a DM without one, its people's names.
fn channel_name(database: &Path, guild: &str, channel: &str) -> Option<String> {
   let channel: Channel = row(database, "channels", &format!("{guild}:{}", key(channel)?))?;
   if let Some(name) = channel.name.filter(|name| !name.is_empty()) {
      return Some(name);
   }
   let names = channel
      .recipient_ids?
      .iter()
      .filter_map(|id| user_name(database, id))
      .collect::<Vec<_>>();
   (!names.is_empty()).then(|| names.join(", "))
}

/// The row key of the open channel's server, or `None` in a DM.
fn guild_key(selected: &Selected) -> Option<String> {
   selected
      .guild_id
      .as_deref()
      .filter(|id| !id.trim_start_matches('0').is_empty())
      .and_then(key)
}

fn read(database: &Path, selected: &Selected) -> HereNames {
   let guild = guild_key(selected);
   let channel = channel_name(
      database,
      guild.as_deref().unwrap_or("00000000000000000000"),
      &selected.channel_id,
   );
   let guild = guild
      .and_then(|key| row::<Guild>(database, "guilds", &key))
      .map(|guild| guild.properties.name)
      .filter(|name| !name.is_empty());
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
   kept_or_read(&mut last, database, selected)
}

/// The names in `last` when they are `selected`'s, else read again.
fn kept_or_read(last: &mut Option<Kept>, database: PathBuf, selected: Selected) -> HereNames {
   if let Some((path, channel, names)) = last.as_ref()
      && *path == database
      && *channel == selected.channel_id
   {
      return names.clone();
   }
   let names = read(&database, &selected);
   // A channel or server the store has no row for yet may have one by the next ask.
   if names.channel.is_some() && (names.guild.is_some() || guild_key(&selected).is_none()) {
      *last = Some((database, selected.channel_id, names.clone()));
   }
   names
}

/// A `meta` row as Phoenix last committed it. The store reads only what
/// Phoenix has checkpointed, up to a minute behind, so the row comes from the
/// write-ahead log when it is there, else from the store.
fn meta(database: &Path, key: &str) -> Option<String> {
   newest(database, root_page(database, "meta"), key, || {
      store::meta(database, key).ok().flatten()
   })
}

/// `table`'s root page in `sqlite_master`, which never moves.
fn root_page(database: &Path, table: &str) -> Option<u32> {
   let rows = store::query(
      database,
      "SELECT rootpage FROM sqlite_master WHERE name = ?",
      &[table.to_owned()],
   )
   .ok()?;
   match rows.first("rootpage") {
      Some(Cell::Integer(root)) => u32::try_from(*root).ok(),
      _ => None,
   }
}

/// A row's value from the write-ahead log or the file under it, else `store`'s.
fn newest(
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
      HereNames,
      Selected,
      kept_or_read,
      key,
      newest,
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
         newest(&path, Some(root), "selected", immutable).as_deref(),
         Some(r#"{"channel_id":"2"}"#),
      );
      // No root, or a row the log lacks: the store's answer.
      assert_eq!(
         newest(&path, None, "selected", immutable).as_deref(),
         Some(r#"{"channel_id":"1"}"#),
      );
      assert_eq!(newest(&path, Some(root), "me", || Some("x".into())).as_deref(), Some("x"));
      drop(conn);
      std::fs::remove_dir_all(&dir).unwrap();
   }

   /// A server whose row comes after its channel's, in the log alone, is named
   /// by the next ask, and names with nothing missing are not read again.
   #[test]
   fn only_whole_names_are_kept() {
      phoenix_runtime::set_platform(&crate::Desktop);
      let dir = std::env::temp_dir().join(format!("phoenix-place-names-{}", std::process::id()));
      let _ = std::fs::remove_dir_all(&dir);
      std::fs::create_dir_all(&dir).unwrap();
      let path = dir.join("cache.sqlite");
      let conn = Connection::open(&path).unwrap();
      conn
         .execute_batch(
            r#"PRAGMA journal_mode = WAL; PRAGMA wal_autocheckpoint = 0;
             CREATE TABLE channels (k TEXT PRIMARY KEY NOT NULL, v BLOB NOT NULL) WITHOUT ROWID;
             CREATE TABLE guilds (k TEXT PRIMARY KEY NOT NULL, v BLOB NOT NULL) WITHOUT ROWID;
             INSERT INTO channels VALUES
             ('00000000000000000007:00000000000000000001', '{"name":"general"}'),
             ('00000000000000000000:00000000000000000002', '{"name":"friends"}');
             PRAGMA wal_checkpoint(TRUNCATE);"#,
         )
         .unwrap();
      let mut last = None;
      let mut ask = |channel: &str, guild: Option<&str>| {
         kept_or_read(&mut last, path.clone(), Selected {
            channel_id: channel.to_owned(),
            guild_id:   guild.map(str::to_owned),
         })
      };
      let names = |channel: &str, guild: Option<&str>| HereNames {
         channel: Some(channel.to_owned()),
         guild:   guild.map(str::to_owned),
      };

      assert_eq!(ask("1", Some("7")), names("general", None));
      conn
         .execute(
            r#"INSERT INTO guilds VALUES ('00000000000000000007', '{"properties":{"name":"Server"}}')"#,
            [],
         )
         .unwrap();
      assert_eq!(ask("1", Some("7")), names("general", Some("Server")));

      // Kept: the row's new name is not read while the channel stays open.
      conn.execute(r#"UPDATE channels SET v = '{"name":"renamed"}'"#, []).unwrap();
      assert_eq!(ask("1", Some("7")), names("general", Some("Server")));

      // A DM has no server to wait for, whether its id is missing or zero.
      for guild in [None, Some("0")] {
         conn.execute(r#"UPDATE channels SET v = '{"name":"friends"}'"#, []).unwrap();
         assert_eq!(ask("2", guild), names("friends", None));
         conn.execute(r#"UPDATE channels SET v = '{"name":"renamed"}'"#, []).unwrap();
         assert_eq!(ask("2", guild), names("friends", None));
         // Another channel's names push the DM's out.
         assert_eq!(ask("1", Some("7")), names("renamed", Some("Server")));
      }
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
