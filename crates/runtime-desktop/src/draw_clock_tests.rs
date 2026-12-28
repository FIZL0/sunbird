use super::*;

const fn ms(ms: u64) -> Duration {
   Duration::from_millis(ms)
}

/// A reading `wall` ms after `start` of a thread that ran and waited so long.
fn reading(start: Instant, wall: u64, ran: u64, waited: u64, sleeps: u64, ready: bool) -> Reading {
   Reading { wall: start + ms(wall), ran: ms(ran), waited: ms(waited), sleeps, ready }
}

#[test]
fn a_wait_for_a_processor_takes_no_time() {
   let start = Instant::now();
   let mut clock = Clock::new(reading(start, 0, 100, 500, 7, true));
   let row = clock.step(reading(start, 10, 110, 500, 7, true));
   // The next row of the frame, 231 ms later: the thread waited 229 of them.
   let next = clock.step(reading(start, 241, 112, 729, 7, true));
   assert_eq!(next - row, ms(2));
}

#[test]
fn sleep_and_work_count() {
   let start = Instant::now();
   let mut clock = Clock::new(reading(start, 0, 0, 0, 0, true));
   let row = clock.step(reading(start, 10, 10, 0, 0, true));
   let next = clock.step(reading(start, 40, 18, 0, 1, true));
   assert_eq!(next - row, ms(30));
}

#[test]
fn another_thread_finds_a_wait_still_on() {
   let start = Instant::now();
   let mut clock = Clock::new(reading(start, 0, 0, 0, 3, true));
   let row = clock.step(reading(start, 10, 10, 0, 3, true));
   // 200 ms later the thread ran 2 ms and never slept: it waits, though the
   // system does not count the wait before it ends.
   assert_eq!(clock.look(reading(start, 210, 12, 0, 3, true)) - row, ms(2));
   // Asleep, or ready again after a sleep: the frame is long over.
   assert_eq!(clock.look(reading(start, 210, 12, 0, 4, false)) - row, ms(200));
   assert_eq!(clock.look(reading(start, 210, 12, 0, 4, true)) - row, ms(200));
}

#[test]
fn the_systems_files_are_read() {
   assert_eq!(times("2000000 5000000 3\n"), Some((ms(2), ms(5))));
   assert_eq!(times(""), None);
   let text = "Name:\tx\nState:\tR (running)\nvoluntary_ctxt_switches:\t42\n\
               nonvoluntary_ctxt_switches:\t7\n";
   assert_eq!(status(text), Some((true, 42)));
   assert_eq!(status(&text.replace("R (running)", "S (sleeping)")), Some((false, 42)));
   assert_eq!(status("State:\tR\n"), None);
}

#[cfg(target_os = "linux")]
#[test]
fn this_threads_files_open() {
   let thread = imp::Thread::this().expect("Linux counts a thread's waits");
   assert!(thread.is_this());
   let before = thread.own().expect("its counts read");
   std::thread::sleep(ms(2));
   let after = std::thread::scope(|scope| {
      scope.spawn(|| thread.other()).join().expect("the reader ends")
   });
   assert!(after.expect("another thread reads them").sleeps > before.sleeps);
}
