//! What the message keys do to the message under the cursor, as data: the
//! act a key asks for, and the paths, bodies and texts the acts send or
//! copy. No host calls, so it tests on the host
//! (`cargo test -p vimcord-host-tests`); `message_keys.rs` runs the acts.

/// What a message key does to the message under the cursor.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Act {
   /// `r` and `R`: a reply in the message box, pinging the author or not.
   Reply { ping: bool },
   /// `e`: edit, only your newest message (Discord's Up).
   Edit,
   /// `x`: delete, after a yes in a dialog.
   Delete,
   /// `yy`: the message's text to the clipboard.
   CopyText,
   /// `yl`: its link.
   CopyLink,
   /// `yi`: its ID.
   CopyId,
   /// `+`: a reaction picked from a short list.
   React,
   /// `p`: pin, or unpin a pinned message.
   Pin,
   /// `f`: forward to a DM picked from the latest ones.
   Forward,
   /// `U`: marks the channel unread from this message on.
   MarkUnread,
   /// `gd`: the cursor goes to the message this one replies to.
   GoToReplied,
   /// `gx`: opens the message's first link in the browser.
   OpenLink,
   /// Enter: opens the message's image or video, else its first link.
   Open,
}

/// The first web link in `text`, as ~/repos/vimcord finds it: from `http://`
/// or `https://` up to a space or `<`, `>` or `|`, without a trailing
/// `.`, `,`, `:`, `;`, `"`, `'`, `)` or `]`.
pub fn first_link(text: &str) -> Option<&str> {
   let start = ["https://", "http://"]
      .iter()
      .filter_map(|scheme| text.find(scheme))
      .min()?;
   let rest = &text[start..];
   let end = rest
      .find(|c: char| c.is_whitespace() || matches!(c, '<' | '>' | '|'))
      .unwrap_or(rest.len());
   let link = rest[..end].trim_end_matches(['.', ',', ':', ';', '"', '\'', ')', ']']);
   // A bare scheme is no link.
   (link.len() > link.find("://")? + 3).then_some(link)
}

/// The link `gx` opens: the first in the message's text, else the first
/// embed's, else the first attachment's.
pub fn link_to_open(
   text: Option<&str>,
   embeds: &[Option<String>],
   attachments: &[Option<String>],
) -> Option<String> {
   text.and_then(first_link)
      .map(str::to_owned)
      .or_else(|| embeds.iter().flatten().next().cloned())
      .or_else(|| attachments.iter().flatten().next().cloned())
}

/// The reactions `+` offers, in the order of the list: Discord's usual
/// quick reactions. Phoenix's own reaction picker cannot be opened from a key.
pub const REACTIONS: [&str; 8] = ["👍", "❤️", "😂", "😮", "😢", "🎉", "👀", "✅"];

/// How many of the latest DMs `f` offers.
pub const FORWARD_CHOICES: usize = 8;

/// The link Discord's "Copy Message Link" gives: `@me` for DMs, which have no
/// server.
pub fn link(guild: Option<u64>, channel: u64, message: u64) -> String {
   let guild = guild.map_or_else(|| "@me".to_owned(), |guild| guild.to_string());
   format!("https://discord.com/channels/{guild}/{channel}/{message}")
}

/// The message path the delete request goes to.
pub fn message_path(channel: u64, message: u64) -> String {
   format!("/channels/{channel}/messages/{message}")
}

/// The pin path: `PUT` pins, `DELETE` unpins.
pub fn pin_path(channel: u64, message: u64) -> String {
   format!("/channels/{channel}/pins/{message}")
}

/// Your reaction `emoji` on the message, for `PUT`. The emoji goes in the
/// path percent-encoded, as Discord asks for unicode emojis.
pub fn reaction_path(channel: u64, message: u64, emoji: &str) -> String {
   let encoded = emoji
      .bytes()
      .map(|byte| format!("%{byte:02X}"))
      .collect::<String>();
   format!("/channels/{channel}/messages/{message}/reactions/{encoded}/@me")
}

/// How many bits a snowflake's millisecond time is shifted left by.
const SNOWFLAKE_TIME_SHIFT: u32 = 22;

/// The read mark that leaves `message` and everything after it unread: an id
/// one millisecond older, as Discord's own Mark Unread acknowledges. Message
/// ids under a millisecond old do not happen; they give 0.
pub const fn unread_before(message: u64) -> u64 {
   let time = message >> SNOWFLAKE_TIME_SHIFT;
   time.saturating_sub(1) << SNOWFLAKE_TIME_SHIFT
}

/// The acknowledge request of [`unread_before`], with `manual` so Discord
/// keeps it, as its own Mark Unread sends.
pub fn unread_path(channel: u64, message: u64) -> String {
   format!("/channels/{channel}/messages/{}/ack", unread_before(message))
}

/// The body of [`unread_path`]'s request.
pub const UNREAD_BODY: &str = r#"{"manual":true,"mention_count":0}"#;

/// The forward of `message` in `channel` to another channel, as Discord's
/// Forward sends it: a message reference of type 1 and nothing else.
pub fn forward_body(guild: Option<u64>, channel: u64, message: u64) -> String {
   let guild = guild.map_or_else(String::new, |guild| format!(r#","guild_id":"{guild}""#));
   format!(
      r#"{{"message_reference":{{"type":1,"channel_id":"{channel}","message_id":"{message}"{guild}}}}}"#
   )
}

/// The messages path a forward goes to.
pub fn messages_path(channel: u64) -> String {
   format!("/channels/{channel}/messages")
}

/// The few words of `text` the delete dialog quotes, cut at `max` characters
/// with an ellipsis.
pub fn preview(text: &str, max: usize) -> String {
   let line = text.split_whitespace().collect::<Vec<_>>().join(" ");
   if line.chars().count() <= max {
      return line;
   }
   let cut = line.chars().take(max.saturating_sub(1)).collect::<String>();
   format!("{}…", cut.trim_end())
}

/// A DM `f` can forward to: its channel, the latest message in it, and what
/// the list calls it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Dm {
   pub channel: u64,
   pub latest:  u64,
   pub name:    String,
}

/// The `count` DMs with the latest messages, newest first, leaving out
/// `here` (the channel the message is in).
pub fn latest_dms(mut dms: Vec<Dm>, here: u64, count: usize) -> Vec<Dm> {
   dms.retain(|dm| dm.channel != here);
   dms.sort_by_key(|dm| std::cmp::Reverse(dm.latest));
   dms.truncate(count);
   dms
}

/// Whether `message` is the newest of `mine` among the rows on screen
/// (`drawn`, oldest first): the one Discord's Up opens to edit when the list
/// is at its newest messages.
pub fn is_newest_mine(drawn: &[u64], mine: &[u64], message: u64) -> bool {
   drawn.iter().rev().find(|row| mine.contains(row)) == Some(&message)
}

#[cfg(test)]
mod tests {
   use super::*;

   #[test]
   fn links_name_the_server_or_me() {
      assert_eq!(link(Some(1), 2, 3), "https://discord.com/channels/1/2/3");
      assert_eq!(link(None, 2, 3), "https://discord.com/channels/@me/2/3");
   }

   #[test]
   fn reactions_are_percent_encoded() {
      assert_eq!(reaction_path(1, 2, "👍"), "/channels/1/messages/2/reactions/%F0%9F%91%8D/@me");
      for emoji in REACTIONS {
         assert!(reaction_path(1, 2, emoji).is_ascii(), "{emoji}");
      }
   }

   #[test]
   fn mark_unread_acknowledges_a_millisecond_before() {
      let message = 1_234_567_890_123_456_789_u64;
      let before = unread_before(message);
      assert!(before < message);
      assert_eq!((message >> 22) - (before >> 22), 1);
      assert_eq!(before & ((1 << 22) - 1), 0);
      assert_eq!(unread_before(5), 0);
      assert_eq!(
         unread_path(7, message),
         format!("/channels/7/messages/{before}/ack")
      );
      assert!(UNREAD_BODY.contains(r#""manual":true"#));
   }

   #[test]
   fn paths_name_the_channel_and_message() {
      assert_eq!(message_path(1, 2), "/channels/1/messages/2");
      assert_eq!(pin_path(1, 2), "/channels/1/pins/2");
      assert_eq!(messages_path(9), "/channels/9/messages");
   }

   #[test]
   fn forward_refers_to_the_message_with_type_1() {
      assert_eq!(
         forward_body(Some(1), 2, 3),
         r#"{"message_reference":{"type":1,"channel_id":"2","message_id":"3","guild_id":"1"}}"#
      );
      assert_eq!(
         forward_body(None, 2, 3),
         r#"{"message_reference":{"type":1,"channel_id":"2","message_id":"3"}}"#
      );
   }

   #[test]
   fn preview_keeps_one_short_line() {
      assert_eq!(preview("hello\n  world", 20), "hello world");
      assert_eq!(preview("abcdefghij", 5), "abcd…");
      assert_eq!(preview("", 5), "");
   }

   #[test]
   fn latest_dms_are_newest_first_without_this_channel() {
      let dm = |channel, latest| Dm {
         channel,
         latest,
         name: channel.to_string(),
      };
      let dms = vec![dm(1, 10), dm(2, 30), dm(3, 20), dm(4, 40)];
      let latest = latest_dms(dms, 4, 2);
      assert_eq!(latest.iter().map(|dm| dm.channel).collect::<Vec<_>>(), vec![2, 3]);
   }

   #[test]
   fn first_link_takes_the_first_url_without_trailing_punctuation() {
      assert_eq!(first_link("see https://a.example/x."), Some("https://a.example/x"));
      assert_eq!(first_link("(http://b.example/y), and more"), Some("http://b.example/y"));
      assert_eq!(first_link("<https://c.example/z> hidden"), Some("https://c.example/z"));
      assert_eq!(first_link("a http://one.example then https://two.example"), Some(
         "http://one.example"
      ));
      assert_eq!(first_link("||https://spoiler.example||"), Some("https://spoiler.example"));
      assert_eq!(first_link("no link here"), None);
      assert_eq!(first_link("just https:// and"), None);
   }

   #[test]
   fn link_to_open_prefers_the_text_then_embeds_then_attachments() {
      let embed = vec![None, Some("https://embed.example".to_owned())];
      let file = vec![Some("https://cdn.example/f.png".to_owned())];
      assert_eq!(
         link_to_open(Some("x https://text.example"), &embed, &file).as_deref(),
         Some("https://text.example")
      );
      assert_eq!(
         link_to_open(Some("no link"), &embed, &file).as_deref(),
         Some("https://embed.example")
      );
      assert_eq!(link_to_open(None, &[None], &file).as_deref(), Some("https://cdn.example/f.png"));
      assert_eq!(link_to_open(Some(""), &[], &[]), None);
   }

   #[test]
   fn edit_takes_only_your_newest_message_on_screen() {
      let drawn = [1, 2, 3, 4];
      assert!(is_newest_mine(&drawn, &[1, 3], 3));
      assert!(!is_newest_mine(&drawn, &[1, 3], 1));
      assert!(!is_newest_mine(&drawn, &[], 3));
   }
}
