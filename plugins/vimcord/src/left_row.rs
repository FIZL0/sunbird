//! Tells whether the jump of Discord's focus into the channel list landed on
//! a row, so no key is needed to ring one (task B195). The jump lands on the
//! DM list itself, and Shift+Tab, Tab then rings a row (task B75). In a
//! server it lands on a row: the open channel's, where the two keys come
//! back to it, or the one `G` or Ctrl-d left the ring on. From that one they
//! went on to the pane divider beside the list, where `G`, Ctrl-d and Return
//! do nothing.
//!
//! The row is known by its key, read before each key vimcord takes while the
//! list has the focus. The open server's name does not tell the two lists
//! apart in time: it still named the server 0.8 s after a click on Home, and
//! `2` then rang nothing in the DM list.

/// Where the focus was in the channel list, by its keys (`ringed-row`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LeftRow {
   /// The row vimcord's keys last left the ring on.
   row:    Option<u64>,
   /// Where the last jump landed: in the DM list no row.
   landed: Option<u64>,
}

impl LeftRow {
   /// No row left yet.
   pub const fn new() -> Self {
      Self { row: None, landed: None }
   }

   /// Notes that the focus is on `focus` while the list has it. Where the
   /// jump landed is not noted: it is the DM list itself when the keys after
   /// the jump rang no row.
   pub fn note(&mut self, focus: Option<u64>) {
      if focus.is_some() && focus != self.landed {
         self.row = focus;
      }
   }

   /// Takes a jump that landed on `focus`, and says whether that is the row
   /// left. Where the focus cannot be read (`None`), `in_server` says it.
   pub fn landed(&mut self, focus: Option<u64>, in_server: bool) -> bool {
      self.landed = focus;
      if focus.is_some() { focus == self.row } else { in_server }
   }
}
