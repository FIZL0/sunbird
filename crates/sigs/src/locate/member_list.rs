//! The renders of the panels at the window's right: the member list and a
//! DM's profile.
//!
//! The pane frames hook them to tell which one is on screen: GPUI renders
//! each on every frame it is shown and never while it is hidden (measured on
//! 2.0.100825 by toggling each with Ctrl+U while counting calls).

use crate::{
   Found,
   index::Index,
};

/// The id of the member list's rows list, which only its render builds.
const ROWS_ID: &[u8] = b"member-list-rows";
/// The id of a DM's profile panel, which only its render builds.
const PROFILE_ID: &[u8] = b"dm-profile-aside";

/// The member list's render, the one function loading [`ROWS_ID`].
pub fn render(ix: &Index<'_>) -> Found<usize> {
   Ok(ix.literal(ROWS_ID).one("member list rows id")?.start)
}

/// A DM's profile panel's render, the one function loading [`PROFILE_ID`].
pub fn dm_profile(ix: &Index<'_>) -> Found<usize> {
   Ok(ix.literal(PROFILE_ID).one("DM profile panel id")?.start)
}
