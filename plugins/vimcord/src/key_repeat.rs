//! Which keys do their act again while they are held. The host sends a press
//! once and then a key repeat, 40 a second on Omarchy, under a tag of its own
//! (`add-shortcut-with-repeats`). Only a motion runs again: a held `p` pinned
//! and unpinned the message by turns, and the `p` of `Space p` opened the pins
//! and then pinned the message under the cursor (task B135).

use crate::keymap::{
   Key,
   Mode,
   Picker,
   Prefix,
};

/// Added to a key's tag for its key repeats, past every other tag.
const REPEAT_TAGS: u32 = 1 << 16;

/// Whether holding `key` repeats it when pressed in NORMAL with nothing
/// pending: `j` `k` `J` `K` `u` `d` and the Ctrl scroll keys, which move the
/// ring in a list pane.
const fn motion(key: Key) -> bool {
   matches!(
      key,
      Key::J
         | Key::K
         | Key::ShiftJ
         | Key::ShiftK
         | Key::U
         | Key::D
         | Key::CtrlE
         | Key::CtrlY
         | Key::CtrlD
         | Key::CtrlU
         | Key::CtrlF
         | Key::CtrlB
   )
}

/// Whether holding `key` repeats it while it moves the reaction picker's
/// selection.
const fn picker_motion(key: Key) -> bool {
   matches!(key, Key::H | Key::J | Key::K | Key::L)
}

/// The tag `key`'s repeats come under. `None` for a key that never repeats,
/// whose repeats the host then drops.
pub fn tag(key: Key) -> Option<u32> {
   (motion(key) || picker_motion(key)).then(|| REPEAT_TAGS + key.tag())
}

/// The key whose repeats come under `tag`.
pub fn from_tag(tag: u32) -> Option<Key> {
   Key::from_tag(tag.checked_sub(REPEAT_TAGS)?)
}

/// The last key pressed, and whether it was a motion there. A sequence's last
/// key (the `d` of `g d`) is none, though the same key alone is: by its first
/// repeat the prefix is gone, so this is settled at the press.
#[derive(Clone, Copy, Debug)]
pub struct LastPress(Option<Key>);

impl LastPress {
   pub const fn new() -> Self {
      Self(None)
   }

   /// `key` pressed in `mode`, with `pending` and Discord's reaction picker as
   /// they were before it.
   pub const fn of(mode: Mode, pending: Option<Prefix>, picker: Option<Picker>, key: Key) -> Self {
      let moves = match (picker, mode, pending) {
         (Some(Picker::Moving), ..) => picker_motion(key),
         (None, Mode::Normal, None) => motion(key),
         _ => false,
      };
      Self(if moves { Some(key) } else { None })
   }

   /// Whether a key repeat of `key` runs it again.
   pub fn repeats(self, key: Key) -> bool {
      self.0 == Some(key)
   }
}
