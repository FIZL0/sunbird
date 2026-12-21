//! What Enter opens on the message under the cursor, as data: its first image
//! or video attachment, else the link `g` `x` opens, and when it has neither,
//! those of the message it forwards. No host calls, so it
//! tests on the host (`cargo test -p vimcord-host-tests`); `message_keys.rs`
//! opens it.

use crate::message::link_to_open;

/// An attachment as Enter weighs it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct File {
   pub url:          Option<String>,
   /// Its MIME type (`image/png`), which Discord leaves out for some old
   /// uploads.
   pub content_type: Option<String>,
   pub filename:     Option<String>,
}

/// What a message holds that Enter may open.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Held {
   pub text:   Option<String>,
   /// Each embed's link.
   pub embeds: Vec<Option<String>>,
   pub files:  Vec<File>,
}

/// What Enter opens.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Opens {
   /// An image or video attachment's URL, for the media viewer.
   Media(String),
   /// The link `g` `x` opens, for the browser.
   Link(String),
   /// Nothing to open.
   Nothing,
}

/// The file name endings taken for images and videos when an attachment has
/// no content type.
const MEDIA_ENDINGS: [&str; 12] = [
   ".png", ".jpg", ".jpeg", ".gif", ".webp", ".avif", ".bmp", ".mp4", ".webm", ".mov", ".m4v",
   ".mkv",
];

/// Whether `file` is an image or a video: by its content type, else by its
/// name's ending (the file name, else the URL's path).
pub fn is_media(file: &File) -> bool {
   if let Some(kind) = file.content_type.as_deref().filter(|kind| !kind.is_empty()) {
      return kind.starts_with("image/") || kind.starts_with("video/");
   }
   let name = file
      .filename
      .clone()
      .or_else(|| file.url.as_deref().map(|url| url.split(['?', '#']).next().unwrap_or(url).to_owned()))
      .unwrap_or_default()
      .to_ascii_lowercase();
   MEDIA_ENDINGS.iter().any(|ending| name.ends_with(ending))
}

/// What Enter opens: the first image or video attachment with a URL, else the
/// first link in the text, an embed's or an attachment's, as `g` `x` takes it.
pub fn what_enter_opens(text: Option<&str>, embeds: &[Option<String>], files: &[File]) -> Opens {
   if let Some(url) = files.iter().filter(|file| is_media(file)).find_map(|file| file.url.clone())
   {
      return Opens::Media(url);
   }
   let urls = files.iter().map(|file| file.url.clone()).collect::<Vec<_>>();
   link_to_open(text, embeds, &urls).map_or(Opens::Nothing, Opens::Link)
}

/// What Enter opens from the first of `held` with something to open: the
/// message, then its snapshots, as a forwarded message holds nothing itself.
pub fn first_to_open(held: impl IntoIterator<Item = Held>) -> Opens {
   held
      .into_iter()
      .map(|held| what_enter_opens(held.text.as_deref(), &held.embeds, &held.files))
      .find(|opens| *opens != Opens::Nothing)
      .unwrap_or(Opens::Nothing)
}

#[cfg(test)]
mod tests {
   use super::*;

   fn file(url: &str, kind: Option<&str>, name: Option<&str>) -> File {
      File {
         url:          Some(url.to_owned()),
         content_type: kind.map(str::to_owned),
         filename:     name.map(str::to_owned),
      }
   }

   #[test]
   fn media_is_told_by_content_type_then_name() {
      assert!(is_media(&file("https://cdn.example/a", Some("image/png"), None)));
      assert!(is_media(&file("https://cdn.example/a", Some("video/mp4"), None)));
      assert!(!is_media(&file("https://cdn.example/a.png", Some("application/pdf"), None)));
      assert!(is_media(&file("https://cdn.example/a", None, Some("Cat.JPG"))));
      assert!(is_media(&file("https://cdn.example/a.webm?ex=1&hm=2", None, None)));
      assert!(!is_media(&file("https://cdn.example/notes.txt", None, None)));
   }

   #[test]
   fn enter_opens_media_first_then_the_link() {
      let pdf = file("https://cdn.example/a.pdf", Some("application/pdf"), Some("a.pdf"));
      let png = file("https://cdn.example/b.png", Some("image/png"), Some("b.png"));
      let text = Some("see https://text.example");
      assert_eq!(
         what_enter_opens(text, &[], &[pdf.clone(), png]),
         Opens::Media("https://cdn.example/b.png".to_owned())
      );
      assert_eq!(
         what_enter_opens(text, &[], &[pdf.clone()]),
         Opens::Link("https://text.example".to_owned())
      );
      assert_eq!(
         what_enter_opens(None, &[], &[pdf]),
         Opens::Link("https://cdn.example/a.pdf".to_owned())
      );
      assert_eq!(
         what_enter_opens(Some("x"), &[Some("https://embed.example".to_owned())], &[]),
         Opens::Link("https://embed.example".to_owned())
      );
      assert_eq!(what_enter_opens(Some("no link"), &[None], &[]), Opens::Nothing);
   }

   #[test]
   fn enter_opens_a_forwarded_messages_picture() {
      let forward = Held {
         text: Some(String::new()),
         ..Held::default()
      };
      let snapshot = Held {
         files: vec![file("https://cdn.example/f.png", Some("image/png"), Some("f.png"))],
         ..Held::default()
      };
      assert_eq!(
         first_to_open([forward.clone(), snapshot.clone()]),
         Opens::Media("https://cdn.example/f.png".to_owned())
      );
      assert_eq!(first_to_open([forward]), Opens::Nothing);
      // A message with something of its own opens that.
      let own = Held {
         text: Some("https://own.example".to_owned()),
         ..Held::default()
      };
      assert_eq!(
         first_to_open([own, snapshot]),
         Opens::Link("https://own.example".to_owned())
      );
   }
}
