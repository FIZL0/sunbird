//! Tells whether the jump of Discord's focus into the channel list landed on
//! a row, so no key is needed to ring one (task B195). The jump lands on the
//! DM list itself, and Shift+Tab, Tab then rings a row (task B75). In a
//! server it lands on a row: the open channel's, where the two keys come
//! back to it, or the one `G` or Ctrl-d left the ring on. From that one they
//! went on to the pane divider beside the list, where `G`, Ctrl-d and Return
//! do nothing.
//!
//! The row is known by its key, read before each key vimcord takes while the
//! list has the focus. Discord remembers a row for each server's list, so
//! vimcord keeps the row of each visit to a list, not only the last. The open server's name does not tell the two lists
//! apart in time: it still named the server 0.8 s after a click on Home, and
//! `2` then rang nothing in the DM list.

/// How many visits' rows [`LeftRows`] keeps: more than the servers someone
/// goes between.
const KEPT: usize = 64;

/// Where the ring was left in the channel lists, by the rows' keys
/// (`ringed-row`). Discord never gives a key to something else later, so an
/// old one does no harm.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LeftRows {
   /// The row each earlier visit left the ring on, the oldest first.
   rows:   Vec<u64>,
   /// The row the ring was last seen on in this visit.
   row:    Option<u64>,
   /// Where the last jump landed: in the DM list no row.
   landed: Option<u64>,
}

impl LeftRows {
   /// No row left yet.
   pub const fn new() -> Self {
      Self { rows: Vec::new(), row: None, landed: None }
   }

   /// Notes that the focus is on `focus` while the list has it. Where the
   /// jump landed is not noted: it is the DM list itself when the keys after
   /// the jump rang no row.
   pub fn note(&mut self, focus: Option<u64>) {
      if focus.is_some() && focus != self.landed {
         self.row = focus;
      }
   }

   /// Notes that the focus is on `focus` just before a jump. Escape leaves
   /// it in the list, where the ring may have gone on since the key was read:
   /// Discord takes Ctrl-d's Downs after vimcord sent them. Elsewhere it is no
   /// place a jump lands on, so the row noted before is kept beside it.
   pub fn leaving(&mut self, focus: Option<u64>) {
      self.keep();
      self.note(focus);
   }

   /// Takes a jump that landed on `focus`, and says whether that is a row
   /// left. Where the focus cannot be read (`None`), `in_server` says it.
   pub fn landed(&mut self, focus: Option<u64>, in_server: bool) -> bool {
      self.keep();
      self.landed = focus;
      focus.map_or(in_server, |focus| self.rows.contains(&focus))
   }

   /// Puts the row of this visit among those of the earlier ones.
   fn keep(&mut self) {
      if let Some(row) = self.row.take() {
         self.rows.retain(|kept| *kept != row);
         self.rows.push(row);
         if self.rows.len() > KEPT {
            self.rows.remove(0);
         }
      }
   }
}
