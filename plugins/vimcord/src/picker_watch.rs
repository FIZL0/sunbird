//! Tells when Discord's reaction picker, which `+` opened, closed without a
//! key vimcord took: a mouse click on an emoji, or outside the picker (task
//! B184). Discord says nothing of it, but its keyboard focus does: the slot
//! `ringed-row` reads holds the key of whatever has the focus, not only of a
//! list's row. The picker's search box takes the focus as it opens, clicks
//! on its category and skin tone buttons move it about inside, and closing
//! gives it to the message box. So a key the focus had while no picker was
//! open means that it closed. Where `ringed-row` cannot read, vimcord takes
//! the picker to be open until Escape or Return, as before.

/// Milliseconds between reads of the focus while the picker is open.
pub const POLL_MS: u32 = 100;

/// How many keys [`Outside`] keeps: the message box's, and a few rows a list
/// kept the focus on.
const KEPT: usize = 8;

/// Keys Discord's focus had while no picker was open: at each `+`, and each
/// time a list pane is picked, which takes the focus from the message box.
/// Discord never gives a key to something else later, so an old one does no
/// harm.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Outside {
   keys: Vec<u64>,
}

impl Outside {
   /// Notes that the focus is on `key` with no picker open.
   pub fn note(&mut self, key: u64) {
      self.keys.retain(|seen| *seen != key);
      self.keys.push(key);
      if self.keys.len() > KEPT {
         self.keys.remove(0);
      }
   }

   fn has(&self, key: u64) -> bool {
      self.keys.contains(&key)
   }
}

/// One opened picker, watched until it closes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PickerWatch {
   /// Whether the picker was seen to have the focus: it takes it a frame or
   /// more after it opened.
   taken: bool,
}

impl PickerWatch {
   /// Whether the picker closed, with the focus on `focus` now (`None` when
   /// it could not be read).
   pub fn closed(&mut self, outside: &Outside, focus: Option<u64>) -> bool {
      let Some(focus) = focus else {
         return false;
      };
      if outside.has(focus) {
         return self.taken;
      }
      self.taken = true;
      false
   }
}
