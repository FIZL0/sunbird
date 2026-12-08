//! The TUI look, after ~/repos/vimcord's look.ts and style.css (which load
//! refact0r's system24, MIT): a frame around each of Discord's four panes
//! with its pane key 1-4 in its border, the picked pane's frame lit, Discord
//! in the terminal's font, and lualine's powerline arrows on the status bar
//! when that font is a Nerd Font. On by default; the `tui` setting turns it
//! off and brings Discord's own layout and fonts back. Colors are not set
//! here.
//!
//! Phoenix draws Discord natively, so where the original wrote CSS this works
//! out what to ask the host for ([`plan`]); [`crate::look_shown`] asks. A
//! plugin cannot read the terminal's settings, so the terminal's font is the
//! `font` setting, or else the installed Nerd Font a terminal is most likely
//! set to.

use crate::keymap::Pane;

/// The status bar's powerline arrow, a Nerd Font glyph (U+E0B0).
pub const ARROW: &str = "\u{e0b0}";

/// lualine's thin separator between components, a Nerd Font glyph (U+E0B1),
/// after the pane as the original's arrow after its pane section.
pub const SEPARATOR: &str = "\u{e0b1}";

/// The Nerd Fonts terminals are most often set to, in the order tried: the
/// first is Omarchy's.
const LIKELY_FONTS: [&str; 4] = [
   "JetBrainsMono Nerd Font",
   "CaskaydiaMono Nerd Font",
   "FiraCode Nerd Font",
   "Hack Nerd Font",
];

/// What the look asks of the host for some settings, installed fonts and
/// picked pane.
#[derive(Debug, PartialEq, Eq)]
pub struct Plan {
   /// The pane frames, with this pane (1-4) lit.
   pub frames: Option<u8>,
   /// The family Discord's text is drawn in.
   pub font:   Option<String>,
   /// Whether the status bar draws powerline arrows.
   pub arrows: bool,
}

/// A pane's key, 1 to 4.
pub const fn pane_number(pane: Pane) -> u8 {
   match pane {
      Pane::Servers => 1,
      Pane::Channels => 2,
      Pane::Messages => 3,
      Pane::Members => 4,
   }
}

/// The terminal's font among `families`: the one `wanted` names (any case),
/// or with nothing wanted the likeliest installed Nerd Font. `None` keeps
/// Discord's fonts.
fn pick_font(families: &[String], wanted: &str) -> Option<String> {
   let find = |name: &str| {
      families
         .iter()
         .find(|family| family.eq_ignore_ascii_case(name))
         .cloned()
   };
   let wanted = wanted.trim();
   if !wanted.is_empty() {
      return find(wanted);
   }
   LIKELY_FONTS.iter().find_map(|name| find(name)).or_else(|| {
      families
         .iter()
         .find(|family| family.to_lowercase().contains("nerd font"))
         .cloned()
   })
}

/// Whether `family` has the powerline glyphs: Nerd Fonts do.
fn is_nerd_font(family: &str) -> bool {
   let family = family.to_lowercase();
   family.contains("nerd font") || family.ends_with(" nf") || family.ends_with(" nfm")
}

/// The look for the `tui` and `font` settings, the installed font families
/// and the picked pane.
pub fn plan(tui: bool, wanted_font: &str, families: &[String], pane: Pane) -> Plan {
   if !tui {
      return Plan {
         frames: None,
         font:   None,
         arrows: false,
      };
   }
   let font = pick_font(families, wanted_font);
   Plan {
      frames: Some(pane_number(pane)),
      arrows: font.as_deref().is_some_and(is_nerd_font),
      font,
   }
}

#[cfg(test)]
mod tests {
   use super::*;

   fn families(names: &[&str]) -> Vec<String> {
      names.iter().map(|name| (*name).to_owned()).collect()
   }

   #[test]
   fn on_by_default_it_frames_the_panes_and_lights_the_picked_one() {
      let installed = families(&["Noto Sans", "JetBrainsMono Nerd Font", "Hack Nerd Font"]);
      assert_eq!(plan(true, "", &installed, Pane::Messages), Plan {
         frames: Some(3),
         font:   Some("JetBrainsMono Nerd Font".to_owned()),
         arrows: true,
      });
      let lit = Pane::ALL.map(|pane| plan(true, "", &installed, pane).frames);
      assert_eq!(lit, [Some(1), Some(2), Some(3), Some(4)]);
   }

   #[test]
   fn off_asks_for_nothing() {
      let installed = families(&["JetBrainsMono Nerd Font"]);
      assert_eq!(plan(false, "Hack", &installed, Pane::Servers), Plan {
         frames: None,
         font:   None,
         arrows: false,
      });
   }

   #[test]
   fn the_font_setting_wins_and_only_a_nerd_font_draws_arrows() {
      let installed = families(&["JetBrainsMono Nerd Font", "Iosevka", "Hack Nerd Font"]);
      let iosevka = plan(true, "iosevka", &installed, Pane::Messages);
      assert_eq!(iosevka.font.as_deref(), Some("Iosevka"));
      assert!(!iosevka.arrows);
      let hack = plan(true, " Hack Nerd Font ", &installed, Pane::Messages);
      assert_eq!(hack.font.as_deref(), Some("Hack Nerd Font"));
      assert!(hack.arrows);
      // A font not installed keeps Discord's, and the frames still show.
      let missing = plan(true, "Comic Mono", &installed, Pane::Members);
      assert_eq!(missing.font, None);
      assert_eq!(missing.frames, Some(4));
   }

   #[test]
   fn with_no_likely_font_any_nerd_font_does_and_none_keeps_discords() {
      let installed = families(&["Noto Sans", "Mononoki Nerd Font Mono"]);
      assert_eq!(
         plan(true, "", &installed, Pane::Messages).font.as_deref(),
         Some("Mononoki Nerd Font Mono")
      );
      let plain = plan(true, "", &families(&["Noto Sans"]), Pane::Messages);
      assert_eq!((plain.font, plain.arrows), (None, false));
   }
}
