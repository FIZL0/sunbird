//! Opens Discord's own media viewer on a message's image or video, for
//! `ui.open-media-viewer` ([`phoenix_sigs::locate::media_viewer::message_viewer`]).
//!
//! A click on an attachment ends with the message row calling the app's media
//! viewer `show` with a request naming the message and the attachment, the
//! message's gallery items, and Discord's window and app. Only Discord's
//! thread has the window and app, so a call queues the request and presses
//! F6, and the F6 jump's detour in [`crate::focus`] hands them here, as for
//! the reaction picker. `show` builds the viewer there and then, and says
//! whether it opened. Linux only, like the locator and the key it sends.

use std::{
   sync::{
      Condvar,
      Mutex,
      OnceLock,
      PoisonError,
      atomic::{
         AtomicU64,
         Ordering,
      },
   },
   time::{
      Duration,
      Instant,
   },
};

use phoenix_runtime::UiRefusal;

/// `MediaViewerRequest`, which `show` moves out of its pointer.
type Request = [u64; REQUEST_WORDS];
/// `Vec<GalleryItem>` as `(capacity, pointer, length)`, which `show` moves
/// out of its pointer.
type Items = [usize; 3];

/// `(request, items, window, cx: &mut App) -> opened`.
type ShowFn = unsafe extern "C" fn(*mut Request, *mut Items, usize, usize) -> bool;

/// The request's size, as `show` copies it.
const REQUEST_WORDS: usize = 12;
/// The first word of a request for a message's media: the enum's niche, as
/// the message row writes it.
const MESSAGE_KIND: u64 = 0x8000_0000_0000_0000;
/// The media reference variant naming an attachment by its id. The other
/// variants name an embed's media by its index.
const ATTACHMENT: u64 = 0;
/// Where the request keeps its fields, in words: the media reference's
/// variant and the attachment id, then the channel and message ids, then the
/// message itself, none here, so the viewer looks it up by the ids.
const REF_KIND: usize = 1;
const REF_ID: usize = 2;
const CHANNEL: usize = 4;
const MESSAGE: usize = 5;
/// No gallery items, as the row passes when the media is not among them: an
/// empty `Vec` with a dangling, aligned pointer, which nothing frees.
const NO_ITEMS: Items = [0, 8, 0];

/// A request whose F6 has not reached the jump by now never will, so it is
/// dropped rather than taking a later F6 the user presses. Past [`WAIT`], so
/// an F6 that comes after its call gave up is still swallowed and moves no
/// focus.
const STALE: Duration = Duration::from_secs(2);
/// How long a call waits for Discord's thread to take it.
const WAIT: Duration = Duration::from_millis(1000);
/// How long a call Discord's thread took waits for its outcome. `show` can no
/// longer be called off, so only a Discord that is stuck runs this out: the
/// call then fails, though the viewer may still open.
const TAKEN_WAIT: Duration = Duration::from_secs(10);

/// The app's media viewer `show`.
static SHOW: OnceLock<ShowFn> = OnceLock::new();

/// A request waiting for its F6 to reach the jump.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Queued {
   call:       u64,
   channel:    u64,
   message:    u64,
   attachment: u64,
   at:         Instant,
}

static QUEUED: Mutex<Option<Queued>> = Mutex::new(None);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Outcome {
   Opened,
   Failed,
}

static CALLS: AtomicU64 = AtomicU64::new(0);

/// How far Discord's thread is with the last call it took.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Stage {
   Taken,
   Settled(Outcome),
}

/// The last call Discord's thread took. A call is taken and gives up under
/// this lock, so it never does both.
static STAGE: Mutex<Option<(u64, Stage)>> = Mutex::new(None);
static SETTLED: Condvar = Condvar::new();

/// Finds the viewer's `show`, from [`crate::prepare`].
pub fn install(ix: &crate::located::LazyIndex<'_>) {
   let found = match crate::located::MESSAGE_VIEWER.get(ix) {
      Ok(found) => found,
      Err(err) => {
         log::warn!("media viewer: {err}, ui.open-media-viewer is off");
         return;
      },
   };
   // SAFETY: `show` has this signature, located by sigs.
   let _ = SHOW.set(unsafe { std::mem::transmute::<usize, ShowFn>(found.show) });
   log::info!("media viewer: show @ {:#x}", found.show);
}

/// Opens the viewer on `attachment` of `message` in `channel`, waiting for
/// Discord's thread to do it. Runs on the plugins' thread, never Discord's,
/// which the wait would hold up.
pub fn open(channel: u64, message: u64, attachment: u64) -> Result<(), UiRefusal> {
   if SHOW.get().is_none() || !crate::focus::hooked() {
      return Err(UiRefusal::NotFoundInThisBuild);
   }
   let call = CALLS.fetch_add(1, Ordering::Relaxed) + 1;
   *QUEUED.lock().unwrap_or_else(PoisonError::into_inner) = Some(Queued {
      call,
      channel,
      message,
      attachment,
      at: Instant::now(),
   });
   if let Err(err) = crate::focus::press_jump() {
      QUEUED.lock().unwrap_or_else(PoisonError::into_inner).take();
      return Err(err);
   }
   match wait_for(call, WAIT) {
      Some(Outcome::Opened) => Ok(()),
      Some(Outcome::Failed) => Err(UiRefusal::Failed),
      None => {
         log::info!("media viewer: Discord did not take the call in {WAIT:?}, or hung in it");
         Err(UiRefusal::Failed)
      },
   }
}

/// The outcome of `call`, None once it gave up.
fn wait_for(call: u64, wait: Duration) -> Option<Outcome> {
   let settled = |stage: &Option<(u64, Stage)>| match *stage {
      Some((of, Stage::Settled(outcome))) if of == call => Some(outcome),
      _ => None,
   };
   let wait_on = |stage, wait| {
      SETTLED
         .wait_timeout_while(stage, wait, |stage| settled(stage).is_none())
         .unwrap_or_else(PoisonError::into_inner)
         .0
   };
   let mut stage = wait_on(STAGE.lock().unwrap_or_else(PoisonError::into_inner), wait);
   if *stage == Some((call, Stage::Taken)) {
      stage = wait_on(stage, TAKEN_WAIT);
   }
   let outcome = settled(&stage);
   if outcome.is_none() {
      // An F6 that has not come stays queued until it is stale, so if it
      // comes late it is swallowed, but opens nothing for a call that
      // already failed.
      CALLS.fetch_add(1, Ordering::Relaxed);
   }
   drop(stage);
   outcome
}

/// Takes `call` for Discord's thread, unless it gave up.
fn take(call: u64) -> bool {
   let mut stage = STAGE.lock().unwrap_or_else(PoisonError::into_inner);
   let wanted = CALLS.load(Ordering::Relaxed) == call;
   if wanted {
      *stage = Some((call, Stage::Taken));
   }
   wanted
}

fn settle(call: u64, outcome: Outcome) {
   *STAGE.lock().unwrap_or_else(PoisonError::into_inner) = Some((call, Stage::Settled(outcome)));
   SETTLED.notify_all();
}

/// The request queued if it is still due at `now`, taken off the queue.
fn take_queued(queued: &mut Option<Queued>, now: Instant) -> Option<Queued> {
   queued
      .take()
      .filter(|queued| now.saturating_duration_since(queued.at) <= STALE)
}

/// The request a click on attachment `attachment` of `message` in `channel`
/// makes, as Linux 2.0.100825's message row builds it.
const fn request(channel: u64, message: u64, attachment: u64) -> Request {
   let mut request = [0; REQUEST_WORDS];
   request[0] = MESSAGE_KIND;
   request[REF_KIND] = ATTACHMENT;
   request[REF_ID] = attachment;
   request[CHANNEL] = channel;
   request[MESSAGE] = message;
   request
}

/// Opens the queued request's viewer with the F6 jump's window and app, from
/// its detour on Discord's thread. False when nothing is queued, so the jump
/// runs as usual.
pub fn on_jump(window: usize, app: usize) -> bool {
   let Some(&show) = SHOW.get() else {
      return false;
   };
   let Some(queued) = take_queued(
      &mut QUEUED.lock().unwrap_or_else(PoisonError::into_inner),
      Instant::now(),
   ) else {
      return false;
   };
   if !take(queued.call) {
      log::info!("media viewer: an F6 came after its call gave up, swallowed");
      return true;
   }
   let outcome =
      std::panic::catch_unwind(|| show_now(show, queued, window, app)).unwrap_or(Outcome::Failed);
   settle(queued.call, outcome);
   true
}

fn show_now(show: ShowFn, queued: Queued, window: usize, app: usize) -> Outcome {
   let Queued {
      channel,
      message,
      attachment,
      ..
   } = queued;
   let mut request = request(channel, message, attachment);
   let mut items = NO_ITEMS;
   // SAFETY: `show` as the message row calls it on a click's release: a
   // request and an empty item list it moves out (neither holds heap data,
   // so nothing is freed twice), and the window and app the jump got.
   let opened = unsafe { show(&raw mut request, &raw mut items, window, app) };
   if opened {
      log::info!("media viewer: opened on message {message}");
      Outcome::Opened
   } else {
      log::info!("media viewer: Discord found no media to show for message {message}");
      Outcome::Failed
   }
}

#[cfg(test)]
mod tests {
   use std::{
      sync::{
         OnceLock,
         PoisonError,
         atomic::Ordering,
         mpsc::{
            self,
            Sender,
         },
      },
      thread,
      time::{
         Duration,
         Instant,
      },
   };

   use super::{
      CALLS,
      Items,
      Outcome,
      QUEUED,
      Queued,
      Request,
      SHOW,
      STALE,
      on_jump,
      request,
      take_queued,
      wait_for,
   };

   #[test]
   fn the_request_names_the_attachment_as_a_click_does() {
      // As seen live on Linux 2.0.100825 for a click on an image: the
      // message kind, the media reference, the channel and message ids, and
      // no message.
      let words = request(11, 22, 33);
      assert_eq!(words[..7], [0x8000_0000_0000_0000, 0, 33, 0, 11, 22, 0]);
      assert!(words[7..].iter().all(|&word| word == 0));
      assert_eq!(size_of_val(&words), 0x60);
   }

   fn queued(call: u64, at: Instant) -> Queued {
      Queued {
         call,
         channel: 1,
         message: 2,
         attachment: 3,
         at,
      }
   }

   #[test]
   fn a_stale_request_is_dropped() {
      let at = Instant::now();
      let mut slot = Some(queued(1, at));
      assert_eq!(take_queued(&mut slot, at + STALE + Duration::from_millis(1)), None);
      assert_eq!(slot, None);
   }

   #[test]
   fn a_fresh_request_is_taken_once() {
      let at = Instant::now();
      let mut slot = Some(queued(2, at));
      assert_eq!(take_queued(&mut slot, at), Some(queued(2, at)));
      assert_eq!(take_queued(&mut slot, at), None);
   }

   const SHORT_WAIT: Duration = Duration::from_millis(20);

   /// Told each time [`slow_show`] runs.
   static SHOWS: OnceLock<Sender<()>> = OnceLock::new();

   /// Stands in for Discord's `show`, and outlasts [`SHORT_WAIT`].
   unsafe extern "C" fn slow_show(_: *mut Request, _: *mut Items, _: usize, _: usize) -> bool {
      SHOWS
         .get()
         .expect("the test sets this first")
         .send(())
         .expect("the test holds the other end");
      thread::sleep(SHORT_WAIT * 10);
      true
   }

   fn queue_call() -> u64 {
      let call = CALLS.fetch_add(1, Ordering::Relaxed) + 1;
      *QUEUED.lock().unwrap_or_else(PoisonError::into_inner) = Some(queued(call, Instant::now()));
      call
   }

   /// One test, as both halves use the one `CALLS` and `QUEUED`.
   #[test]
   fn a_call_fails_only_when_its_viewer_never_opens() {
      let (sender, shown) = mpsc::channel();
      SHOWS.set(sender).expect("only this test sets it");
      assert!(SHOW.set(slow_show).is_ok(), "only this test sets it");

      let slow = queue_call();
      let discord = thread::spawn(|| on_jump(0, 0));
      shown.recv().expect("the viewer's show runs");
      assert_eq!(
         wait_for(slow, SHORT_WAIT),
         Some(Outcome::Opened),
         "show ran past the wait and opened the viewer"
      );
      assert!(discord.join().expect("the jump ends"));

      let untaken = queue_call();
      assert_eq!(wait_for(untaken, SHORT_WAIT), None);
      assert!(on_jump(0, 0), "a late F6 is swallowed");
      assert!(shown.try_recv().is_err(), "the viewer opened for a call that gave up");
   }
}
