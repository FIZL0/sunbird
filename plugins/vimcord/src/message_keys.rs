//! Runs the message keys' acts ([`Act`]) on the message under the cursor.
//! A reply and an edit go through the message menu's own Reply and Edit
//! (`ui.reply-to`, `ui.edit-message`). The acts that change something send
//! Discord's API requests through the client's session, and the gateway brings
//! the change back to the screen.

use std::{
   cell::RefCell,
   collections::VecDeque,
};

use crate::{
   cursor,
   keymap::{
      Target,
      target,
   },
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
   press::{
      self,
      Asked,
   },
   sunbird::plugin::{
      discord::get,
      discord_write::{
         Write,
         WriteMethod,
         send,
      },
      entities::Message,
      host::{
         current_user,
         defer,
      },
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
         edit_message,
         open_media_viewer,
         open_reaction_picker,
         open_url,
         reply_to,
         send_key,
         toast,
      },
   },
};

thread_local! {
   /// What [`run_later`] still has to run, with the message the cursor was on
   /// at the key press.
   static LATER: RefCell<VecDeque<(Act, Option<u64>)>> = const { RefCell::new(VecDeque::new()) };
}

/// The deferred tag of [`run_later`].
const LATER_TAG: u32 = 700;

/// How many characters of the message the delete dialog quotes.
const PREVIEW_CHARS: usize = 80;

/// Runs what a key press asked for. The host keeps the keys typed after a
/// press until it is handled, but no longer than 2 s, so a reply, an edit and
/// the reaction picker are in INSERT since the key: whatever the host still
/// waits for, their text never runs as keys. One that opens nothing to type
/// into comes back to NORMAL. An act that stays in NORMAL and waits on a
/// dialog or a request goes on by itself instead, so the next key does not
/// wait for it.
pub async fn run(asked: Asked) {
   let Asked { act, at, .. } = asked;
   if matches!(act, Act::Delete | Act::Pin | Act::Forward | Act::MarkUnread) {
      later(act, at);
   } else if !run_at(act, at, false).await {
      press::act_opened_nothing(&asked);
   }
}

fn later(act: Act, at: Option<u64>) {
   LATER.with_borrow_mut(|acts| acts.push_back((act, at)));
   defer(LATER_TAG, 0);
}

/// The deferred side of [`later`], when `tag` is its tag.
pub async fn run_later(tag: u32) {
   if tag != LATER_TAG {
      return;
   }
   let next = LATER.with_borrow_mut(VecDeque::pop_front);
   if let Some((act, at)) = next {
      run_at(act, at, true).await;
   }
}

/// Runs `act` on message `at`, the one under the cursor. With none, Return
/// goes on to Discord and the other keys ask for one. `deferred`: outside the
/// key press. Whether it opened something to type into.
async fn run_at(act: Act, at: Option<u64>, deferred: bool) -> bool {
   let id = match target(act, at) {
      Target::Message(id) => id,
      Target::Discord(press) => {
         let shortcut = Shortcut {
            key:   press.key.to_owned(),
            ctrl:  press.ctrl,
            shift: press.shift,
            alt:   press.alt,
         };
         if let Err(err) = send_key(&shortcut) {
            write(Level::Warn, &format!("cannot send {}: {}", press.key, err.name()));
         }
         return false;
      },
      Target::NoCursor => {
         toast("Put the cursor on a message first (j or k)");
         return false;
      },
   };
   let Some(message) = drawn_message(id) else {
      toast("vimcord cannot read that message");
      return false;
   };
   let place = current_place();
   let guild = message.guild().or(place.guild);
   let Some(channel) = message.channel().or(place.channel) else {
      toast("vimcord cannot tell the message's channel");
      return false;
   };
   match act {
      Act::Reply { ping } => return reply(id, ping),
      Act::Edit => return edit(&message, id),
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
      Act::React if deferred => react_from_list(channel, id).await,
      Act::React => return react(id),
      Act::Pin => pin(&message, channel, id).await,
      Act::Forward => forward(guild, channel, id).await,
      Act::MarkUnread => {
         let sent = request(WriteMethod::Post, unread_path(channel, id), Some(UNREAD_BODY)).await;
         said(sent, "Marked unread from this message", "mark it unread");
      },
      Act::Open => open(&message, id),
      Act::GoToReplied => {
         match message.reply_to() {
            Some(replied) => cursor::go_to(replied),
            None => toast("This message is no reply"),
         }
      },
   }
   false
}

/// Enter: opens the message's first image or video in Phoenix's own media
/// viewer, else its first link in the browser. A forwarded message holds
/// nothing itself, so what it forwards opens. Where the viewer cannot be
/// opened (another platform or build, or Discord did not take the call or finds
/// no such message or attachment), the
/// image or video opens full size in the browser.
fn open(message: &Message, id: u64) {
   let own = std::iter::once_with(|| held(message));
   let forwarded = std::iter::once_with(|| message.snapshots())
      .flatten()
      .map(|snapshot| held(&snapshot));
   let url = match open::first_to_open(own.chain(forwarded)) {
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

fn held(message: &Message) -> open::Held {
   open::Held {
      text:   message.content(),
      embeds: message.embeds().iter().map(|embed| embed.url()).collect(),
      files:  message
         .attachments()
         .iter()
         .map(|file| open::File {
            url:          file.url(),
            content_type: file.content_type(),
            filename:     file.filename(),
         })
         .collect(),
   }
}

fn author(message: &Message) -> Option<u64> {
   message.author()?.id()
}

/// A reply to message `id` in the message box, as Discord's Reply puts it.
/// Your own messages never ping you. Whether the box has it.
fn reply(id: u64, ping: bool) -> bool {
   match reply_to(id, ping) {
      Ok(()) => true,
      Err(err) => {
         write(Level::Warn, &format!("cannot reply: {}", err.name()));
         toast("vimcord cannot reply on this build");
         false
      },
   }
}

/// Opens message `id` to edit, as Discord's Edit does, when it is yours.
/// Where the host cannot (another platform or build), [`edit_with_up`].
/// Whether an edit opened.
fn edit(message: &Message, id: u64) -> bool {
   let Some(me) = current_user() else {
      toast("vimcord cannot tell which messages are yours");
      return false;
   };
   if author(message) != Some(me) {
      toast("e edits only your own messages");
      return false;
   }
   match edit_message(id) {
      Ok(()) => true,
      Err(UiError::NotOnThisPlatform | UiError::NotFoundInThisBuild) => edit_with_up(me, id),
      Err(err) => {
         write(Level::Warn, &format!("cannot edit: {}", err.name()));
         toast("Discord did not open that message to edit");
         false
      },
   }
}

/// Opens message `id` to edit with Discord's Up, which edits your last
/// message from an empty message box, so only when it is the newest on screen
/// of yours (`me`). Whether Up went to Discord.
fn edit_with_up(me: u64, id: u64) -> bool {
   let drawn = drawn_messages();
   let mine = drawn
      .iter()
      .copied()
      .filter(|row| drawn_message(*row).and_then(|row| author(&row)) == Some(me))
      .collect::<Vec<_>>();
   if !is_newest_mine(&drawn, &mine, id) {
      toast("On this build e edits only your newest message on screen");
      return false;
   }
   let up = Shortcut {
      key:   "Up".to_owned(),
      ctrl:  false,
      shift: false,
      alt:   false,
   };
   match send_key(&up) {
      Ok(()) => true,
      Err(err) => {
         toast(&format!("vimcord cannot open the edit: {}", err.name()));
         false
      },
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

/// Opens Discord's own reaction picker on the message, to type in its search
/// box: Escape switches to moving its selection with `h` `j` `k`
/// `l`, where `i` types again and a second Escape closes it, and Return reacts
/// in either ([`crate::keymap::step_picker`]). Where the host cannot open it
/// (another platform or build), the person picks from [`REACTIONS`]. Whether
/// the picker opened.
fn react(id: u64) -> bool {
   press::note_focus();
   match open_reaction_picker(id) {
      Ok(()) => {
         press::picker_opened();
         true
      },
      Err(UiError::NotOnThisPlatform | UiError::NotFoundInThisBuild) => {
         later(Act::React, Some(id));
         false
      },
      Err(err) => {
         write(Level::Warn, &format!("cannot open the reaction picker: {}", err.name()));
         toast("Discord's reaction picker did not open on that message");
         false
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
