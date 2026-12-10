//! Runs the message keys' acts ([`Act`]) on the message under the cursor.
//! A reply goes through the client's own `set_pending_reply` command, as the
//! runtime's double click does. The rest of the client's message commands
//! (pin, mark unread, forward, jump to a message) await Discord's async
//! runtime, which a plugin's command call cannot drive: they come back
//! pending or panic. So the acts that change something send Discord's API
//! requests through the client's session, and the gateway brings the change
//! back to the screen.

use std::cell::Cell;

use crate::{
   cursor,
   message::{
      Act,
      Dm,
      FORWARD_CHOICES,
      REACTIONS,
      UNREAD_BODY,
      forward_body,
      is_newest_mine,
      latest_dms,
      link,
      link_to_open,
      message_path,
      messages_path,
      pin_path,
      preview,
      reaction_path,
      unread_path,
   },
   open::{
      self,
      Opens,
   },
   press,
   sunbird::plugin::{
      discord::get,
      discord_write::{
         Write,
         WriteMethod,
         command,
         send,
      },
      entities::Message,
      json::Value,
      log::{
         Level,
         write,
      },
      ui::{
         Choice,
         Shortcut,
         UiError,
         choose,
         copy,
         current_place,
         drawn_message,
         drawn_messages,
         open_media_viewer,
         open_reaction_picker,
         open_url,
         send_key,
         toast,
      },
   },
};

thread_local! {
   /// The signed-in account's id, asked once.
   static ME: Cell<Option<u64>> = const { Cell::new(None) };
}

/// How many characters of the message the delete dialog quotes.
const PREVIEW_CHARS: usize = 80;

/// Runs `act` on the message under the cursor.
pub async fn run(act: Act) {
   let Some(id) = cursor::at() else {
      toast("Put the cursor on a message first (j or k)");
      return;
   };
   let Some(message) = drawn_message(id) else {
      toast("vimcord cannot read that message");
      return;
   };
   let place = current_place();
   let guild = message.guild().or(place.guild);
   let Some(channel) = message.channel().or(place.channel) else {
      toast("vimcord cannot tell the message's channel");
      return;
   };
   match act {
      Act::Reply { ping } => reply(&message, channel, id, ping).await,
      Act::Edit => edit(&message).await,
      Act::Delete => delete(&message, channel, id).await,
      Act::CopyText => {
         match message.content().filter(|text| !text.is_empty()) {
            Some(text) => {
               copy(&text);
               toast("Copied the message's text");
            },
            None => toast("The message has no text"),
         }
      },
      Act::CopyLink => {
         copy(&link(guild, channel, id));
         toast("Copied the message's link");
      },
      Act::CopyId => {
         copy(&id.to_string());
         toast("Copied the message's ID");
      },
      Act::React => react(channel, id).await,
      Act::Pin => pin(&message, channel, id).await,
      Act::Forward => forward(guild, channel, id).await,
      Act::MarkUnread => {
         let sent = request(WriteMethod::Post, unread_path(channel, id), Some(UNREAD_BODY)).await;
         said(sent, "Marked unread from this message", "mark it unread");
      },
      Act::OpenLink => open_link(&message),
      Act::Open => open(&message, id),
      Act::GoToReplied => {
         match message.reply_to() {
            Some(replied) => cursor::go_to(replied),
            None => toast("This message is no reply"),
         }
      },
   }
}

/// Opens the message's first link in the browser: from its text, else an
/// embed's, else an attachment's.
fn open_link(message: &Message) {
   let embeds = message.embeds().iter().map(|embed| embed.url()).collect::<Vec<_>>();
   let files = message.attachments().iter().map(|file| file.url()).collect::<Vec<_>>();
   let Some(url) = link_to_open(message.content().as_deref(), &embeds, &files) else {
      toast("The message has no link");
      return;
   };
   if let Err(err) = open_url(&url) {
      write(Level::Warn, &format!("cannot open the link: {}", err.name()));
      toast("vimcord cannot open links on this build");
   }
}

/// Enter: opens the message's first image or video in Phoenix's own media
/// viewer, else its first link in the browser. Where the viewer cannot be
/// opened (another platform or build, or Discord did not take the call), the
/// image or video opens full size in the browser.
fn open(message: &Message, id: u64) {
   let embeds = message.embeds().iter().map(|embed| embed.url()).collect::<Vec<_>>();
   let files = message
      .attachments()
      .iter()
      .map(|file| open::File {
         url:          file.url(),
         content_type: file.content_type(),
         filename:     file.filename(),
      })
      .collect::<Vec<_>>();
   let url = match open::what_enter_opens(message.content().as_deref(), &embeds, &files) {
      Opens::Media(url) => {
         match open_media_viewer(id, &url) {
            Ok(()) => return,
            Err(UiError::NotOnThisPlatform | UiError::NotFoundInThisBuild) => {},
            Err(err) => {
               write(Level::Warn, &format!("cannot open the media viewer: {}", err.name()));
            },
         }
         url
      },
      Opens::Link(url) => url,
      Opens::Nothing => {
         toast("The message has no image, video or link");
         return;
      },
   };
   if let Err(err) = open_url(&url) {
      write(Level::Warn, &format!("cannot open the link: {}", err.name()));
      toast("vimcord cannot open links on this build");
   }
}

/// The signed-in account's id, from `/users/@me` the first time.
async fn me() -> Option<u64> {
   if let Some(me) = ME.get() {
      return Some(me);
   }
   let response = get("/users/@me".to_owned()).await.ok()?;
   let me = Value::parse(&response.body)?.get("id")?.unsigned()?;
   ME.set(Some(me));
   Some(me)
}

fn author(message: &Message) -> Option<u64> {
   message.author()?.id()
}

/// A reply to the message in the message box, as Discord's Reply puts it,
/// then INSERT to type it. Your own messages never ping you.
async fn reply(message: &Message, channel: u64, id: u64, ping: bool) {
   let Some(author) = author(message) else {
      toast("vimcord cannot tell who wrote that message");
      return;
   };
   let own = me().await == Some(author);
   let args = format!(
      r#"{{"channel_id":"{channel}","reply":{{"message_id":"{id}","author_id":"{author}","should_mention":{},"show_mention_toggle":{},"swiped":false}}}}"#,
      ping && !own,
      !own,
   );
   match command("set_pending_reply".to_owned(), args).await {
      Ok(_) => press::insert_after_act(),
      Err(err) => {
         write(Level::Warn, &format!("cannot reply: {err}"));
         toast("vimcord cannot reply on this build");
      },
   }
}

/// Your newest message on screen opens to edit with Discord's Up, which
/// edits your last message from an empty message box. Phoenix has no way to
/// open another message to edit from a key.
async fn edit(message: &Message) {
   let Some(me) = me().await else {
      toast("vimcord cannot tell which messages are yours");
      return;
   };
   if author(message) != Some(me) {
      toast("e edits only your own messages");
      return;
   }
   let drawn = drawn_messages();
   let mine = drawn
      .iter()
      .copied()
      .filter(|row| drawn_message(*row).and_then(|row| author(&row)) == Some(me))
      .collect::<Vec<_>>();
   let Some(id) = message.id() else {
      return;
   };
   if !is_newest_mine(&drawn, &mine, id) {
      toast("e edits only your newest message on screen");
      return;
   }
   let up = Shortcut {
      key:   "Up".to_owned(),
      ctrl:  false,
      shift: false,
      alt:   false,
   };
   match send_key(&up) {
      Ok(()) => press::insert_after_act(),
      Err(err) => toast(&format!("vimcord cannot open the edit: {}", err.name())),
   }
}

/// Deletes the message once the person says yes in a dialog.
async fn delete(message: &Message, channel: u64, id: u64) {
   let quoted = message
      .content()
      .map(|text| preview(&text, PREVIEW_CHARS))
      .filter(|text| !text.is_empty());
   let body = quoted.map_or_else(
      || "Delete this message? This cannot be undone.".to_owned(),
      |text| format!("Delete this message? This cannot be undone.\n\n{text}"),
   );
   let answer = choose(Some("Delete message".to_owned()), Some(body), vec![
      choice("Delete", true),
      choice("Cancel", false),
   ])
   .await;
   if answer != Some(0) {
      return;
   }
   let sent = request(WriteMethod::Delete, message_path(channel, id), None).await;
   said(sent, "Deleted the message", "delete it");
}

/// Opens Discord's own reaction picker on the message, then INSERT to type in
/// its search box: Escape switches to moving its selection with `h` `j` `k`
/// `l`, where `i` types again and a second Escape closes it, and Return reacts
/// in either ([`crate::keymap::step_picker`]). Where the host cannot open it
/// (another platform or build), the person picks from [`REACTIONS`].
async fn react(channel: u64, id: u64) {
   match open_reaction_picker(id) {
      Ok(()) => press::finder_after_act(),
      Err(UiError::NotOnThisPlatform | UiError::NotFoundInThisBuild) => {
         react_from_list(channel, id).await;
      },
      Err(err) => {
         write(Level::Warn, &format!("cannot open the reaction picker: {}", err.name()));
         toast("Discord's reaction picker did not open on that message");
      },
   }
}

/// Adds the reaction the person picks from [`REACTIONS`].
async fn react_from_list(channel: u64, id: u64) {
   let choices = REACTIONS
      .iter()
      .map(|emoji| choice(emoji, false))
      .collect::<Vec<_>>();
   let Some(picked) = choose(Some("React".to_owned()), None, choices).await else {
      return;
   };
   let Some(emoji) = REACTIONS.get(picked as usize) else {
      return;
   };
   let sent = request(WriteMethod::Put, reaction_path(channel, id, emoji), None).await;
   said(sent, &format!("Reacted {emoji}"), "react");
}

/// Pins the message, or unpins it when it is pinned.
async fn pin(message: &Message, channel: u64, id: u64) {
   let pinned = message
      .json()
      .get("pinned")
      .and_then(|pinned| pinned.boolean())
      .unwrap_or(false);
   let (method, done, doing) = if pinned {
      (WriteMethod::Delete, "Unpinned the message", "unpin it")
   } else {
      (WriteMethod::Put, "Pinned the message", "pin it")
   };
   let sent = request(method, pin_path(channel, id), None).await;
   said(sent, done, doing);
}

/// Forwards the message to a DM the person picks from the latest ones.
async fn forward(guild: Option<u64>, channel: u64, id: u64) {
   let dms = match get("/users/@me/channels".to_owned()).await {
      Ok(response) if (200..300).contains(&response.status) => dms(&response.body),
      _ => {
         toast("vimcord cannot list your DMs");
         return;
      },
   };
   let dms = latest_dms(dms, channel, FORWARD_CHOICES);
   if dms.is_empty() {
      toast("No DM to forward to");
      return;
   }
   let choices = dms
      .iter()
      .map(|dm| choice(&dm.name, false))
      .collect::<Vec<_>>();
   let Some(picked) = choose(Some("Forward to".to_owned()), None, choices).await else {
      return;
   };
   let Some(dm) = dms.get(picked as usize) else {
      return;
   };
   let body = forward_body(guild, channel, id);
   let sent = request(WriteMethod::Post, messages_path(dm.channel), Some(&body)).await;
   said(sent, &format!("Forwarded to {}", dm.name), "forward it");
}

/// The DMs and group DMs in `/users/@me/channels`' answer, named as
/// Discord's DM list names them: the group's name, else the people in it.
fn dms(body: &str) -> Vec<Dm> {
   let Some(list) = Value::parse(body) else {
      return Vec::new();
   };
   list
      .items()
      .iter()
      .filter_map(|channel| {
         let id = channel.get("id")?.unsigned()?;
         let latest = channel
            .get("last_message_id")
            .and_then(|latest| latest.unsigned())
            .unwrap_or(0);
         let named = channel
            .get("name")
            .and_then(|name| name.text())
            .filter(|name| !name.is_empty());
         let name = named.unwrap_or_else(|| {
            channel
               .get("recipients")
               .map(|people| {
                  people
                     .items()
                     .iter()
                     .filter_map(|person| {
                        person
                           .get("global_name")
                           .and_then(|name| name.text())
                           .or_else(|| person.get("username").and_then(|name| name.text()))
                     })
                     .collect::<Vec<_>>()
                     .join(", ")
               })
               .unwrap_or_default()
         });
         Some(Dm {
            channel: id,
            latest,
            name: if name.is_empty() { id.to_string() } else { name },
         })
      })
      .collect()
}

fn choice(label: &str, danger: bool) -> Choice {
   Choice {
      label: label.to_owned(),
      icon: None,
      danger,
   }
}

/// How a request ended, for [`said`].
enum Sent {
   Done,
   Refused(u16),
   Failed(String),
}

async fn request(method: WriteMethod, path: String, body: Option<&str>) -> Sent {
   let write = Write {
      method,
      path,
      body: body.map(str::to_owned),
   };
   match send(write).await {
      Ok(response) if (200..300).contains(&response.status) => Sent::Done,
      Ok(response) => Sent::Refused(response.status),
      Err(err) => Sent::Failed(err.name().to_owned()),
   }
}

/// Says in a toast how the request to `doing` ended.
fn said(sent: Sent, done: &str, doing: &str) {
   match sent {
      Sent::Done => toast(done),
      Sent::Refused(403) => toast(&format!("Discord did not let you {doing} (no permission)")),
      Sent::Refused(status) => toast(&format!("Discord did not let you {doing} (HTTP {status})")),
      Sent::Failed(err) => toast(&format!("Could not {doing} ({err})")),
   }
}
