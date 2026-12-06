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

/// The channel open now. The store reads only what Phoenix has checkpointed,
/// up to a minute behind, so the row comes from the write-ahead log when it
/// is there.
fn selected(database: &Path) -> Option<Selected> {
   let root = store::query(
      database,
      "SELECT rootpage FROM sqlite_master WHERE name = 'meta'",
      &[],
   )
   .ok()
   .and_then(|rows| {
      match rows.first("rootpage") {
         Some(Cell::Integer(root)) => u32::try_from(*root).ok(),
         _ => None,
      }
   });
   if let Some(raw) = root.and_then(|root| wal_meta::row(database, root, "selected"))
      && let Ok(selected) = serde_json::from_slice(&raw)
   {
      return Some(selected);
   }
   serde_json::from_str(&store::meta(database, "selected").ok()??).ok()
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

#[cfg(test)]
mod tests {
   use super::key;

   #[test]
   fn ids_pad_to_row_keys() {
      assert_eq!(key("1234").as_deref(), Some("00000000000000001234"));
      assert_eq!(key("12345678901234567890").as_deref(), Some("12345678901234567890"));
      assert_eq!(key(""), None);
      assert_eq!(key("12a"), None);
      assert_eq!(key("123456789012345678901"), None);
   }
}
