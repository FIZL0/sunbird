//! The time [`crate::message_cursor`] tells one frame's rows from the next
//! by: the system's, less what Discord's drawing thread spent waiting for a
//! processor.
//!
//! On a busy machine that thread is stopped for 10 to 230 ms between two rows
//! of one frame. By the system's clock the frame was over then, and its first
//! or last few rows were taken for the rows on screen, so a held k in vimcord
//! lost its cursor's row and stood still (task B189a). The thread itself takes
//! 3 ms at most from one row to the next, and 4 to 17 ms from one frame to the
//! next. Linux counts each thread's waits; elsewhere this is the system's
//! clock.

use std::{
   sync::{
      Mutex,
      PoisonError,
   },
   time::{
      Duration,
      Instant,
   },
};

/// What the system says of the drawing thread at one moment.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Reading {
   wall:   Instant,
   /// How long it ran so far.
   ran:    Duration,
   /// How long it waited for a processor so far, without a wait still on.
   waited: Duration,
   /// How often it went to sleep so far.
   sleeps: u64,
   /// Whether it runs or waits for a processor now.
   ready:  bool,
}

/// The clock: the drawing thread's first reading and its last.
#[derive(Clone, Copy, Debug)]
struct Clock {
   waited: Duration,
   last:   Reading,
}

impl Clock {
   const fn new(first: Reading) -> Self {
      Self { waited: first.waited, last: first }
   }

   /// The time at `reading`, with every wait that ended taken off.
   fn at(&self, reading: Reading) -> Instant {
      let waited = reading.waited.saturating_sub(self.waited);
      reading.wall.checked_sub(waited).unwrap_or(reading.wall)
   }

   /// The time at `reading`, taken by the drawing thread itself, which waits
   /// for nothing while it does.
   fn step(&mut self, reading: Reading) -> Instant {
      self.last = reading;
      self.at(reading)
   }

   /// The time at `reading`, taken by another thread. A wait still on is not
   /// counted yet: a thread that is ready and never slept since its last step
   /// only ran or waited, so the time went on by what it ran.
   fn look(&self, reading: Reading) -> Instant {
      if reading.ready && reading.sleeps == self.last.sleeps {
         self.at(self.last) + reading.ran.saturating_sub(self.last.ran)
      } else {
         self.at(reading)
      }
   }
}

/// The drawing thread's files and its clock, once it drew a row.
static CLOCK: Mutex<Option<(imp::Thread, Clock)>> = Mutex::new(None);

/// The time now, asked by the drawing thread.
pub fn step() -> Instant {
   let mut slot = CLOCK.lock().unwrap_or_else(PoisonError::into_inner);
   if slot.as_ref().is_none_or(|(thread, _)| !thread.is_this()) {
      *slot = imp::Thread::this().and_then(|thread| {
         let clock = Clock::new(thread.own()?);
         Some((thread, clock))
      });
   }
   if let Some((thread, clock)) = slot.as_mut()
      && let Some(reading) = thread.own()
   {
      return clock.step(reading);
   }
   Instant::now()
}

/// The time now, asked by any thread.
pub fn look() -> Instant {
   let slot = CLOCK.lock().unwrap_or_else(PoisonError::into_inner);
   if let Some((thread, clock)) = slot.as_ref()
      && let Some(reading) = thread.other()
   {
      return clock.look(reading);
   }
   Instant::now()
}

#[cfg(target_os = "linux")]
mod imp {
   use std::{
      fs::File,
      mem::MaybeUninit,
      os::unix::fs::FileExt,
      time::{
         Duration,
         Instant,
      },
   };

   use super::Reading;

   /// A thread's scheduler counts, open for any thread to read.
   #[derive(Debug)]
   pub struct Thread {
      id:     libc::pid_t,
      times:  File,
      status: File,
   }

   fn id() -> libc::pid_t {
      // SAFETY: `gettid` has no preconditions.
      unsafe { libc::gettid() }
   }

   impl Thread {
      /// The calling thread. None where the kernel keeps no counts.
      pub fn this() -> Option<Self> {
         Some(Self {
            id:     id(),
            times:  File::open("/proc/thread-self/schedstat").ok()?,
            status: File::open("/proc/thread-self/status").ok()?,
         })
      }

      pub fn is_this(&self) -> bool {
         self.id == id()
      }

      /// The calling thread's reading, when it is this one.
      pub fn own(&self) -> Option<Reading> {
         let (ran, waited) = self.times()?;
         let mut usage = MaybeUninit::<libc::rusage>::zeroed();
         // SAFETY: `usage` is a whole `rusage` for the call to fill.
         let usage = unsafe {
            if libc::getrusage(libc::RUSAGE_THREAD, usage.as_mut_ptr()) != 0 {
               return None;
            }
            usage.assume_init()
         };
         let sleeps = u64::try_from(usage.ru_nvcsw).ok()?;
         Some(Reading { wall: Instant::now(), ran, waited, sleeps, ready: true })
      }

      /// The reading of this thread, from any other.
      pub fn other(&self) -> Option<Reading> {
         let mut text = [0; 4096];
         let read = self.status.read_at(&mut text, 0).ok()?;
         let (ready, sleeps) = super::status(std::str::from_utf8(text.get(..read)?).ok()?)?;
         let (ran, waited) = self.times()?;
         Some(Reading { wall: Instant::now(), ran, waited, sleeps, ready })
      }

      /// How long it ran and waited, in the file's first two numbers.
      fn times(&self) -> Option<(Duration, Duration)> {
         let mut text = [0; 96];
         let read = self.times.read_at(&mut text, 0).ok()?;
         super::times(std::str::from_utf8(text.get(..read)?).ok()?)
      }
   }
}

#[cfg(not(target_os = "linux"))]
mod imp {
   use super::Reading;

   /// No counts of a thread's waits here.
   #[derive(Debug)]
   pub struct Thread;

   impl Thread {
      pub const fn this() -> Option<Self> {
         None
      }

      pub const fn is_this(&self) -> bool {
         true
      }

      pub const fn own(&self) -> Option<Reading> {
         None
      }

      pub const fn other(&self) -> Option<Reading> {
         None
      }
   }
}

/// How long a thread ran and waited, from its `schedstat`.
#[cfg(any(target_os = "linux", test))]
fn times(text: &str) -> Option<(Duration, Duration)> {
   let mut numbers = text.split_ascii_whitespace().map(str::parse);
   let ran = Duration::from_nanos(numbers.next()?.ok()?);
   let waited = Duration::from_nanos(numbers.next()?.ok()?);
   Some((ran, waited))
}

/// Whether a thread is ready to run, and how often it slept, from its
/// `status`.
#[cfg(any(target_os = "linux", test))]
fn status(text: &str) -> Option<(bool, u64)> {
   let field = |name: &str| {
      text
         .lines()
         .find_map(|line| line.strip_prefix(name))
         .map(str::trim_start)
   };
   let ready = field("State:")?.starts_with('R');
   let sleeps = field("voluntary_ctxt_switches:")?.trim_end().parse().ok()?;
   Some((ready, sleeps))
}

#[cfg(test)]
#[path = "draw_clock_tests.rs"]
mod tests;
