//! The TUI look, after ~/repos/vimcord's look.ts and style.css (which load
//! refact0r's system24, MIT): a frame around each of Discord's four panes
//! with its pane key 1-4 in its border, the picked pane's frame lit, Discord
//! in the terminal's font, and lualine's powerline arrows on the status bar
//! when that font is a Nerd Font, in system24's own colors ([`SYSTEM24`])
//! unless the `colors` setting is off. On by default; the `tui` setting turns
//! it off and brings Discord's own layout, fonts and colors back.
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

/// system24's default palette (its `system24.theme.css`, v2.1.0) as the
/// variables Sunbird's theme engine reads. system24 gives every pane one dark
/// flat background (`--bg-4`, oklch 19% grey), raised things a step up
/// (`--bg-3`), normal text in `--text-3` with headings a step brighter,
/// channels in `--text-4`, the dimmest `--text-5` for what is barely there, a
/// faint grey border (`--active`, 54% grey at 20% over the background), a
/// soft purple accent (`--purple-2`) and square corners (`--unrounding`;
/// `--radius-scale` leaves avatars' round masks). Its oklch values are given
/// here in sRGB.
pub const SYSTEM24: &str = "/* @name vimcord system24 */
:root {
   --bg-primary: #141414;
   --bg-secondary: #141414;
   --bg-tertiary: #141414;
   --bg-elevated: #1d1d1d;
   --text-normal: #aeaeae;
   --text-muted: #808080;
   --accent: #b589d6;
   --ui-border-color: #262626;
   --text-strong: #cecece;
   --header-primary: #cecece;
   --interactive-text-active: #eeeeee;
   --text-subtle: #484848;
   --channels-default: #808080;
   --radius-scale: 0;
}";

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
   /// The theme CSS Discord is drawn in, or `None` for Discord's colors.
   pub colors: Option<&'static str>,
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

/// The look for the `tui`, `colors` and `font` settings, the installed font
/// families and the picked pane.
pub fn plan(tui: bool, colors: bool, wanted_font: &str, families: &[String], pane: Pane) -> Plan {
   if !tui {
      return Plan {
         frames: None,
         font:   None,
         arrows: false,
         colors: None,
      };
   }
   let font = pick_font(families, wanted_font);
   Plan {
      frames: Some(pane_number(pane)),
      arrows: font.as_deref().is_some_and(is_nerd_font),
      font,
      colors: colors.then_some(SYSTEM24),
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
      assert_eq!(plan(true, true, "", &installed, Pane::Messages), Plan {
         frames: Some(3),
         font:   Some("JetBrainsMono Nerd Font".to_owned()),
         arrows: true,
         colors: Some(SYSTEM24),
      });
      let lit = Pane::ALL.map(|pane| plan(true, true, "", &installed, pane).frames);
      assert_eq!(lit, [Some(1), Some(2), Some(3), Some(4)]);
   }

   #[test]
   fn off_asks_for_nothing() {
      let installed = families(&["JetBrainsMono Nerd Font"]);
      assert_eq!(plan(false, true, "Hack", &installed, Pane::Servers), Plan {
         frames: None,
         font:   None,
         arrows: false,
         colors: None,
      });
   }

   #[test]
   fn the_colors_setting_off_keeps_discords_colors_and_the_rest() {
      let installed = families(&["JetBrainsMono Nerd Font"]);
      let plain = plan(true, false, "", &installed, Pane::Channels);
      assert_eq!(plain.colors, None);
      assert_eq!(plain.frames, Some(2));
      assert!(plain.arrows);
   }

   #[test]
   fn system24s_colors_are_one_flat_dark_background_square_and_purple() {
      let var = |name: &str| {
         SYSTEM24
            .lines()
            .find_map(|line| line.trim().strip_prefix(&format!("--{name}: ")))
            .and_then(|value| value.strip_suffix(';'))
      };
      let flat = ["bg-primary", "bg-secondary", "bg-tertiary"].map(var);
      assert_eq!(flat, [Some("#141414"); 3]);
      assert_eq!(var("accent"), Some("#b589d6"));
      assert_eq!(var("radius-scale"), Some("0"));
   }

   #[test]
   fn the_font_setting_wins_and_only_a_nerd_font_draws_arrows() {
      let installed = families(&["JetBrainsMono Nerd Font", "Iosevka", "Hack Nerd Font"]);
      let iosevka = plan(true, true, "iosevka", &installed, Pane::Messages);
      assert_eq!(iosevka.font.as_deref(), Some("Iosevka"));
      assert!(!iosevka.arrows);
      let hack = plan(true, true, " Hack Nerd Font ", &installed, Pane::Messages);
      assert_eq!(hack.font.as_deref(), Some("Hack Nerd Font"));
      assert!(hack.arrows);
      // A font not installed keeps Discord's, and the frames still show.
      let missing = plan(true, true, "Comic Mono", &installed, Pane::Members);
      assert_eq!(missing.font, None);
      assert_eq!(missing.frames, Some(4));
   }

   #[test]
   fn with_no_likely_font_any_nerd_font_does_and_none_keeps_discords() {
      let installed = families(&["Noto Sans", "Mononoki Nerd Font Mono"]);
      assert_eq!(
         plan(true, true, "", &installed, Pane::Messages).font.as_deref(),
         Some("Mononoki Nerd Font Mono")
      );
      let plain = plan(true, true, "", &families(&["Noto Sans"]), Pane::Messages);
      assert_eq!((plain.font, plain.arrows), (None, false));
   }
}
