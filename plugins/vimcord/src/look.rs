//! The TUI look, after ~/repos/vimcord's look.ts and style.css (which load
//! refact0r's system24, MIT): a frame around each of Discord's four panes
//! with its pane key 1-4 in its border, the picked pane's frame lit, Discord
//! in the terminal's font, and lualine's powerline arrows on the status bar
//! when that font is a Nerd Font, in the palette the `colors` setting picks
//! ([`Colors`]: system24's own by default, [`SYSTEM24`]). On by default; the
//! `tui` setting turns it off and brings Discord's own layout, fonts and
//! colors back.
//!
//! Phoenix draws Discord natively, so where the original wrote CSS this works
//! out what to ask the host for ([`plan`]); [`crate::look_shown`] asks. A
//! plugin cannot read the terminal's settings, so the terminal's font is the
//! `font` setting, or else the installed Nerd Font a terminal is most likely
//! set to.

use std::borrow::Cow;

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

/// Tokyo Night (its "night" style) in system24's places: every pane on its
/// flat background, raised things on `bg_highlight`, text in `fg_dark` with
/// headings in `fg`, muted text in `dark5`, the dimmest in `dark3`, and its
/// blue for the accent.
pub const TOKYO_NIGHT: &str = "/* @name vimcord Tokyo Night */
:root {
   --bg-primary: #1a1b26;
   --bg-secondary: #1a1b26;
   --bg-tertiary: #1a1b26;
   --bg-elevated: #292e42;
   --text-normal: #a9b1d6;
   --text-muted: #737aa2;
   --accent: #7aa2f7;
   --ui-border-color: #292e42;
   --text-strong: #c0caf5;
   --header-primary: #c0caf5;
   --interactive-text-active: #c0caf5;
   --text-subtle: #545c7e;
   --channels-default: #737aa2;
   --radius-scale: 0;
}";

/// Catppuccin Mocha in system24's places: every pane on `base`, raised things
/// and borders on `surface0`, text in `subtext1` with headings in `text`,
/// muted text in `overlay1`, the dimmest in `surface2`, and `mauve` for the
/// accent. The three below take the same places in their own flavors.
pub const CATPPUCCIN_MOCHA: &str = "/* @name vimcord Catppuccin Mocha */
:root {
   --bg-primary: #1e1e2e;
   --bg-secondary: #1e1e2e;
   --bg-tertiary: #1e1e2e;
   --bg-elevated: #313244;
   --text-normal: #bac2de;
   --text-muted: #7f849c;
   --accent: #cba6f7;
   --ui-border-color: #313244;
   --text-strong: #cdd6f4;
   --header-primary: #cdd6f4;
   --interactive-text-active: #cdd6f4;
   --text-subtle: #585b70;
   --channels-default: #7f849c;
   --radius-scale: 0;
}";

/// Catppuccin Macchiato, as [`CATPPUCCIN_MOCHA`].
pub const CATPPUCCIN_MACCHIATO: &str = "/* @name vimcord Catppuccin Macchiato */
:root {
   --bg-primary: #24273a;
   --bg-secondary: #24273a;
   --bg-tertiary: #24273a;
   --bg-elevated: #363a4f;
   --text-normal: #b8c0e0;
   --text-muted: #8087a2;
   --accent: #c6a0f6;
   --ui-border-color: #363a4f;
   --text-strong: #cad3f5;
   --header-primary: #cad3f5;
   --interactive-text-active: #cad3f5;
   --text-subtle: #5b6078;
   --channels-default: #8087a2;
   --radius-scale: 0;
}";

/// Catppuccin Frappé, as [`CATPPUCCIN_MOCHA`].
pub const CATPPUCCIN_FRAPPE: &str = "/* @name vimcord Catppuccin Frappe */
:root {
   --bg-primary: #303446;
   --bg-secondary: #303446;
   --bg-tertiary: #303446;
   --bg-elevated: #414559;
   --text-normal: #b5bfe2;
   --text-muted: #838ba7;
   --accent: #ca9ee6;
   --ui-border-color: #414559;
   --text-strong: #c6d0f5;
   --header-primary: #c6d0f5;
   --interactive-text-active: #c6d0f5;
   --text-subtle: #626880;
   --channels-default: #838ba7;
   --radius-scale: 0;
}";

/// Catppuccin Latte, the light flavor, as [`CATPPUCCIN_MOCHA`].
pub const CATPPUCCIN_LATTE: &str = "/* @name vimcord Catppuccin Latte */
:root {
   --bg-primary: #eff1f5;
   --bg-secondary: #eff1f5;
   --bg-tertiary: #eff1f5;
   --bg-elevated: #ccd0da;
   --text-normal: #5c5f77;
   --text-muted: #8c8fa1;
   --accent: #8839ef;
   --ui-border-color: #ccd0da;
   --text-strong: #4c4f69;
   --header-primary: #4c4f69;
   --interactive-text-active: #4c4f69;
   --text-subtle: #acb0be;
   --channels-default: #8c8fa1;
   --radius-scale: 0;
}";

/// The palettes the `colors` setting picks from. `Discord` keeps Discord's
/// colors, or a theme the person applied; the rest draw a theme CSS in
/// [`SYSTEM24`]'s variables, square corners kept.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Colors {
   Discord,
   #[default]
   System24,
   /// The current Omarchy theme's colors ([`omarchy_css`]), or system24's
   /// when there is none.
   Omarchy,
   TokyoNight,
   CatppuccinMocha,
   CatppuccinMacchiato,
   CatppuccinFrappe,
   CatppuccinLatte,
}

impl Colors {
   /// Every choice, in the order the settings page lists them.
   pub const ALL: [Self; 8] = [
      Self::Discord,
      Self::System24,
      Self::Omarchy,
      Self::TokyoNight,
      Self::CatppuccinMocha,
      Self::CatppuccinMacchiato,
      Self::CatppuccinFrappe,
      Self::CatppuccinLatte,
   ];

   /// Where the choice is saved.
   pub const fn as_str(self) -> &'static str {
      match self {
         Self::Discord => "discord",
         Self::System24 => "system24",
         Self::Omarchy => "omarchy",
         Self::TokyoNight => "tokyo-night",
         Self::CatppuccinMocha => "catppuccin-mocha",
         Self::CatppuccinMacchiato => "catppuccin-macchiato",
         Self::CatppuccinFrappe => "catppuccin-frappe",
         Self::CatppuccinLatte => "catppuccin-latte",
      }
   }

   /// The choice's name on the settings page.
   pub const fn label(self) -> &'static str {
      match self {
         Self::Discord => "Discord",
         Self::System24 => "system24",
         Self::Omarchy => "Omarchy",
         Self::TokyoNight => "Tokyo Night",
         Self::CatppuccinMocha => "Catppuccin Mocha",
         Self::CatppuccinMacchiato => "Catppuccin Macchiato",
         Self::CatppuccinFrappe => "Catppuccin Frappe",
         Self::CatppuccinLatte => "Catppuccin Latte",
      }
   }

   /// The choice an older vimcord's on/off "system24 colors" switch saved
   /// under the same key moves over to: off keeps Discord's colors as it
   /// did, on (or nothing saved) is the `picked` choice.
   pub const fn moved_over(old_switch: Option<bool>, picked: Self) -> Self {
      match old_switch {
         Some(false) => Self::Discord,
         _ => picked,
      }
   }

   /// The theme CSS this choice draws Discord in, or `None` for Discord's
   /// colors. Omarchy's comes from `omarchy`, the current theme's colors
   /// file, and is system24's when that is `None` or unreadable.
   pub fn css(self, omarchy: Option<&str>) -> Option<Cow<'static, str>> {
      let fixed = match self {
         Self::Discord => return None,
         Self::System24 => SYSTEM24,
         Self::Omarchy => {
            return Some(
               omarchy
                  .and_then(omarchy_css)
                  .map_or(Cow::Borrowed(SYSTEM24), Cow::Owned),
            );
         },
         Self::TokyoNight => TOKYO_NIGHT,
         Self::CatppuccinMocha => CATPPUCCIN_MOCHA,
         Self::CatppuccinMacchiato => CATPPUCCIN_MACCHIATO,
         Self::CatppuccinFrappe => CATPPUCCIN_FRAPPE,
         Self::CatppuccinLatte => CATPPUCCIN_LATTE,
      };
      Some(Cow::Borrowed(fixed))
   }
}

impl core::str::FromStr for Colors {
   type Err = ();

   fn from_str(value: &str) -> Result<Self, ()> {
      Self::ALL
         .into_iter()
         .find(|colors| colors.as_str() == value)
         .ok_or(())
   }
}

/// An sRGB color.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Rgb(u8, u8, u8);

impl Rgb {
   /// `#rrggbb`, `rrggbb` or alacritty's `0xrrggbb`.
   fn parse(text: &str) -> Option<Self> {
      let hex = text.trim();
      let hex = hex
         .strip_prefix('#')
         .or_else(|| hex.strip_prefix("0x"))
         .unwrap_or(hex);
      if hex.len() != 6 || !hex.bytes().all(|byte| byte.is_ascii_hexdigit()) {
         return None;
      }
      let byte = |at: usize| u8::from_str_radix(&hex[at..at + 2], 16).ok();
      Some(Self(byte(0)?, byte(2)?, byte(4)?))
   }

   /// `share` (0 to 1) of the way from `self` to `toward`.
   fn mix(self, toward: Self, share: f32) -> Self {
      let step = |from: u8, to: u8| {
         let (from, to) = (f32::from(from), f32::from(to));
         // In 0..=255, so the cast keeps it.
         #[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
         let mixed = (to - from).mul_add(share, from).round() as u8;
         mixed
      };
      Self(
         step(self.0, toward.0),
         step(self.1, toward.1),
         step(self.2, toward.2),
      )
   }

   fn hex(self) -> String {
      format!("#{:02x}{:02x}{:02x}", self.0, self.1, self.2)
   }
}

/// The string value of `key` in `[section]` (`""` for the top) of a TOML
/// file, as Omarchy's `colors.toml` and alacritty's colors are written.
fn toml_value<'a>(toml: &'a str, section: &str, key: &str) -> Option<&'a str> {
   let mut current = "";
   for line in toml.lines() {
      let line = line.trim();
      if let Some(name) = line
         .strip_prefix('[')
         .and_then(|rest| rest.strip_suffix(']'))
      {
         current = name.trim();
         continue;
      }
      if current != section {
         continue;
      }
      let Some((name, value)) = line.split_once('=') else {
         continue;
      };
      if name.trim() != key {
         continue;
      }
      let value = value.trim();
      // Quoted as TOML, or bare as ghostty writes its colors.
      return match value.chars().next() {
         Some(quote @ ('"' | '\'')) => value[1..].split(quote).next(),
         _ => Some(value),
      };
   }
   None
}

/// Color `index` of a ghostty config's palette, its `palette = 4=#7aa2f7`
/// lines.
fn ghostty_palette(config: &str, index: u8) -> Option<Rgb> {
   config.lines().find_map(|line| {
      let (name, value) = line.split_once('=')?;
      if name.trim() != "palette" {
         return None;
      }
      let (at, color) = value.split_once('=')?;
      (at.trim().parse() == Ok(index)).then(|| Rgb::parse(color))?
   })
}

/// The current Omarchy theme's colors as a theme CSS in [`SYSTEM24`]'s
/// variables, from its `colors.toml` (`background`, `foreground`, `accent`,
/// `color4`, `color15`) or its `alacritty.toml` (`[colors.primary]`,
/// `[colors.normal] blue`, `[colors.bright] white`) or its ghostty config
/// (bare `background`, `foreground`, `palette = 4=` and `15=`). Every pane takes the
/// background; surfaces, borders, muted and the dimmest text are the
/// foreground mixed into it a set share, so a light theme works as a dark
/// one; the accent is the theme's accent, else its blue. `None` without a
/// background and a foreground.
pub fn omarchy_css(colors: &str) -> Option<String> {
   let read = |pairs: &[(&str, &str)]| {
      pairs
         .iter()
         .find_map(|(section, key)| toml_value(colors, section, key).and_then(Rgb::parse))
   };
   let background = read(&[("", "background"), ("colors.primary", "background")])?;
   let foreground = read(&[("", "foreground"), ("colors.primary", "foreground")])?;
   let accent = read(&[("", "accent"), ("", "color4"), ("colors.normal", "blue")])
      .or_else(|| ghostty_palette(colors, 4))
      .unwrap_or(Rgb(0xB5, 0x89, 0xD6));
   let strong = read(&[("", "color15"), ("colors.bright", "white")])
      .or_else(|| ghostty_palette(colors, 15))
      .unwrap_or(foreground);
   let toward = |share| background.mix(foreground, share).hex();
   let (bg, fg, surface, border) = (
      background.hex(),
      foreground.hex(),
      toward(0.08),
      toward(0.12),
   );
   let (muted, subtle, accent, strong) = (toward(0.6), toward(0.3), accent.hex(), strong.hex());
   Some(format!(
      "/* @name vimcord Omarchy */
:root {{
   --bg-primary: {bg};
   --bg-secondary: {bg};
   --bg-tertiary: {bg};
   --bg-elevated: {surface};
   --text-normal: {fg};
   --text-muted: {muted};
   --accent: {accent};
   --ui-border-color: {border};
   --text-strong: {strong};
   --header-primary: {strong};
   --interactive-text-active: {strong};
   --text-subtle: {subtle};
   --channels-default: {muted};
   --radius-scale: 0;
}}"
   ))
}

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
   pub colors: Option<Cow<'static, str>>,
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

/// The look for the `tui`, `colors` and `font` settings, the current Omarchy
/// theme's colors file if read, the installed font families and the picked
/// pane.
pub fn plan(
   tui: bool,
   colors: Colors,
   omarchy: Option<&str>,
   wanted_font: &str,
   families: &[String],
   pane: Pane,
) -> Plan {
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
      colors: colors.css(omarchy),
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
      assert_eq!(plan(true, Colors::System24, None, "", &installed, Pane::Messages), Plan {
         frames: Some(3),
         font:   Some("JetBrainsMono Nerd Font".to_owned()),
         arrows: true,
         colors: Some(Cow::Borrowed(SYSTEM24)),
      });
      let lit = Pane::ALL.map(|pane| plan(true, Colors::System24, None, "", &installed, pane).frames);
      assert_eq!(lit, [Some(1), Some(2), Some(3), Some(4)]);
   }

   #[test]
   fn off_asks_for_nothing() {
      let installed = families(&["JetBrainsMono Nerd Font"]);
      assert_eq!(plan(false, Colors::System24, None, "Hack", &installed, Pane::Servers), Plan {
         frames: None,
         font:   None,
         arrows: false,
         colors: None,
      });
   }

   #[test]
   fn discord_colors_keep_discords_colors_and_the_rest() {
      let installed = families(&["JetBrainsMono Nerd Font"]);
      let plain = plan(true, Colors::Discord, None, "", &installed, Pane::Channels);
      assert_eq!(plain.colors, None);
      assert_eq!(plain.frames, Some(2));
      assert!(plain.arrows);
   }

   /// `--name`'s value in `css`.
   fn var<'a>(css: &'a str, name: &str) -> Option<&'a str> {
      css.lines()
         .find_map(|line| line.trim().strip_prefix(&format!("--{name}: ")))
         .and_then(|value| value.strip_suffix(';'))
   }

   /// The variables `css` sets, in order.
   fn names(css: &str) -> Vec<&str> {
      css.lines()
         .filter_map(|line| line.trim().strip_prefix("--")?.split_once(':'))
         .map(|(name, _)| name)
         .collect()
   }

   #[test]
   fn each_choice_gives_its_css_and_discord_none() {
      let css = |colors: Colors| colors.css(None).map(Cow::into_owned);
      assert_eq!(css(Colors::Discord), None);
      let given = [
         (Colors::System24, SYSTEM24),
         (Colors::Omarchy, SYSTEM24),
         (Colors::TokyoNight, TOKYO_NIGHT),
         (Colors::CatppuccinMocha, CATPPUCCIN_MOCHA),
         (Colors::CatppuccinMacchiato, CATPPUCCIN_MACCHIATO),
         (Colors::CatppuccinFrappe, CATPPUCCIN_FRAPPE),
         (Colors::CatppuccinLatte, CATPPUCCIN_LATTE),
      ];
      for (colors, theme) in given {
         assert_eq!(css(colors).as_deref(), Some(theme), "{colors:?}");
         assert_eq!(names(theme), names(SYSTEM24), "{colors:?} sets system24's variables");
         assert_eq!(var(theme, "radius-scale"), Some("0"), "{colors:?} keeps square corners");
      }
      let installed = families(&["JetBrainsMono Nerd Font"]);
      let tokyo = plan(true, Colors::TokyoNight, None, "", &installed, Pane::Messages);
      assert_eq!(tokyo.colors.as_deref(), Some(TOKYO_NIGHT));
      let off = plan(false, Colors::TokyoNight, None, "", &installed, Pane::Messages);
      assert_eq!(off.colors, None);
   }

   #[test]
   fn choices_save_by_name_system24_first_and_an_old_switch_off_moves_to_discord() {
      for colors in Colors::ALL {
         assert_eq!(colors.as_str().parse(), Ok(colors));
      }
      assert_eq!("solarized".parse::<Colors>(), Err(()));
      assert_eq!(Colors::default(), Colors::System24);
      assert_eq!(Colors::moved_over(Some(false), Colors::System24), Colors::Discord);
      assert_eq!(Colors::moved_over(Some(true), Colors::System24), Colors::System24);
      assert_eq!(Colors::moved_over(None, Colors::TokyoNight), Colors::TokyoNight);
   }

   /// Omarchy's Tokyo Night `colors.toml`, cut short.
   const OMARCHY_TOKYO_NIGHT: &str = "accent = \"#7aa2f7\"
cursor = \"#c0caf5\"
foreground = \"#a9b1d6\"
background = \"#1a1b26\"
selection_foreground = \"#c0caf5\"
selection_background = \"#7aa2f7\"

color0 = \"#32344a\"
color4 = \"#7aa2f7\"
color15 = \"#acb0d0\"
";

   #[test]
   fn the_omarchy_reader_maps_a_colors_toml() {
      let css = omarchy_css(OMARCHY_TOKYO_NIGHT).expect("a full colors.toml");
      assert_eq!(names(&css), names(SYSTEM24));
      let flat = ["bg-primary", "bg-secondary", "bg-tertiary"].map(|name| var(&css, name));
      assert_eq!(flat, [Some("#1a1b26"); 3]);
      assert_eq!(var(&css, "text-normal"), Some("#a9b1d6"));
      assert_eq!(var(&css, "accent"), Some("#7aa2f7"));
      assert_eq!(var(&css, "text-strong"), Some("#acb0d0"));
      assert_eq!(var(&css, "radius-scale"), Some("0"));
      // Surface, border, muted and dimmest are the text mixed into the
      // background, each a step further.
      assert_eq!(var(&css, "bg-elevated"), Some("#252734"));
      assert_eq!(var(&css, "ui-border-color"), Some("#2b2d3b"));
      assert_eq!(var(&css, "text-subtle"), Some("#45485b"));
      assert_eq!(var(&css, "text-muted"), Some("#707590"));
      assert_eq!(
         Colors::Omarchy.css(Some(OMARCHY_TOKYO_NIGHT)).as_deref(),
         Some(css.as_str())
      );
   }

   #[test]
   fn the_omarchy_reader_takes_alacritty_colors_and_falls_back_with_none() {
      let alacritty = "[colors.primary]
background = '0x1e1e2e'
foreground = '#cdd6f4'

[colors.normal]
blue = '#89b4fa'
";
      let css = omarchy_css(alacritty).expect("alacritty's colors");
      assert_eq!(var(&css, "bg-primary"), Some("#1e1e2e"));
      assert_eq!(var(&css, "accent"), Some("#89b4fa"));
      assert_eq!(var(&css, "text-strong"), Some("#cdd6f4"));
      let ghostty = "background = 1a1b26
foreground = #a9b1d6
palette = 0=#32344a
palette = 4=#7aa2f7
palette = 15=#acb0d0
";
      let css = omarchy_css(ghostty).expect("ghostty's colors");
      assert_eq!(var(&css, "bg-primary"), Some("#1a1b26"));
      assert_eq!(var(&css, "text-normal"), Some("#a9b1d6"));
      assert_eq!(var(&css, "accent"), Some("#7aa2f7"));
      assert_eq!(var(&css, "text-strong"), Some("#acb0d0"));
      // No theme, or one with no background, is system24's.
      assert_eq!(omarchy_css("accent = \"#7aa2f7\"\nforeground = \"#a9b1d6\""), None);
      assert_eq!(omarchy_css(""), None);
      assert_eq!(Colors::Omarchy.css(None).as_deref(), Some(SYSTEM24));
      assert_eq!(Colors::Omarchy.css(Some("not toml")).as_deref(), Some(SYSTEM24));
   }

   #[test]
   fn system24s_colors_are_one_flat_dark_background_square_and_purple() {
      let var = |name: &str| var(SYSTEM24, name);
      let flat = ["bg-primary", "bg-secondary", "bg-tertiary"].map(var);
      assert_eq!(flat, [Some("#141414"); 3]);
      assert_eq!(var("accent"), Some("#b589d6"));
      assert_eq!(var("radius-scale"), Some("0"));
   }

   #[test]
   fn the_font_setting_wins_and_only_a_nerd_font_draws_arrows() {
      let installed = families(&["JetBrainsMono Nerd Font", "Iosevka", "Hack Nerd Font"]);
      let iosevka = plan(true, Colors::System24, None, "iosevka", &installed, Pane::Messages);
      assert_eq!(iosevka.font.as_deref(), Some("Iosevka"));
      assert!(!iosevka.arrows);
      let hack = plan(true, Colors::System24, None, " Hack Nerd Font ", &installed, Pane::Messages);
      assert_eq!(hack.font.as_deref(), Some("Hack Nerd Font"));
      assert!(hack.arrows);
      // A font not installed keeps Discord's, and the frames still show.
      let missing = plan(true, Colors::System24, None, "Comic Mono", &installed, Pane::Members);
      assert_eq!(missing.font, None);
      assert_eq!(missing.frames, Some(4));
   }

   #[test]
   fn with_no_likely_font_any_nerd_font_does_and_none_keeps_discords() {
      let installed = families(&["Noto Sans", "Mononoki Nerd Font Mono"]);
      assert_eq!(
         plan(true, Colors::System24, None, "", &installed, Pane::Messages).font.as_deref(),
         Some("Mononoki Nerd Font Mono")
      );
      let plain = plan(true, Colors::System24, None, "", &families(&["Noto Sans"]), Pane::Messages);
      assert_eq!((plain.font, plain.arrows), (None, false));
   }
}
