//! Which windows a forced redraw still has to reach, on Linux.
//!
//! A redraw asked from another thread is forced once GPUI starts the window's
//! next frame. On a busy machine that took over 100 ms, and a frame that only
//! counted as forced for so long reused its cached views: what had changed was
//! never drawn, as vimcord's message cursor on the row a key moved it to (task
//! B567).

/// The redraws asked for, and the last one each window drew.
#[derive(Debug, Default)]
pub struct ForcedFrames {
   asked: u64,
   drawn: Vec<(usize, u64)>,
}

impl ForcedFrames {
   pub const fn new() -> Self {
      Self { asked: 0, drawn: Vec::new() }
   }

   /// Every window's next frame is to be forced.
   pub const fn ask(&mut self) {
      self.asked += 1;
   }

   /// Whether the frame that window `window` starts now is the first since a
   /// redraw was asked for.
   pub fn take(&mut self, window: usize) -> bool {
      let asked = self.asked;
      let Some((_, drawn)) = self.drawn.iter_mut().find(|(known, _)| *known == window) else {
         self.drawn.push((window, asked));
         return asked > 0;
      };
      std::mem::replace(drawn, asked) != asked
   }
}

#[cfg(test)]
mod tests {
   use super::*;

   #[test]
   fn each_window_draws_one_forced_frame_for_the_redraws_asked_before_it() {
      let mut frames = ForcedFrames::new();
      assert!(!frames.take(1), "nothing asked");
      frames.ask();
      frames.ask();
      assert!(frames.take(1), "however late the frame comes");
      assert!(!frames.take(1));
      assert!(frames.take(2), "the other window has yet to draw");
      frames.ask();
      assert!(frames.take(1));
      assert!(frames.take(2));
   }
}
