//! The current Omarchy theme's colors file, for `appearance.omarchy-colors`.
//! Omarchy links its current theme folder at `~/.config/omarchy/current/theme`;
//! newer themes hold a `colors.toml`, older ones only their `alacritty.toml`.

use std::path::Path;

/// The files tried in a theme folder, in order.
const FILES: [&str; 2] = ["colors.toml", "alacritty.toml"];
/// A theme's colors file is a few hundred bytes; a bigger one is not read.
const MOST_BYTES: u64 = 64 * 1024;

/// The text of the current Omarchy theme's colors file under `$HOME`, read
/// again on each call so a theme change shows on the next one. `None` when
/// there is no `$HOME` or no theme.
pub fn read() -> Option<String> {
   read_home(Path::new(&std::env::var_os("HOME")?))
}

/// The current Omarchy theme's colors file under home folder `home`.
fn read_home(home: &Path) -> Option<String> {
   read_in(&home.join(".config/omarchy/current/theme"))
}

/// The first of [`FILES`] in theme folder `dir` that reads as UTF-8 text.
fn read_in(dir: &Path) -> Option<String> {
   FILES.iter().find_map(|file| {
      let path = dir.join(file);
      if std::fs::metadata(&path).ok()?.len() > MOST_BYTES {
         return None;
      }
      std::fs::read_to_string(path).ok()
   })
}

#[cfg(test)]
mod tests {
   use super::*;

   fn sample_dir(name: &str) -> std::path::PathBuf {
      let dir = std::env::temp_dir().join(format!("omarchy-colors-{name}-{}", std::process::id()));
      let _ = std::fs::remove_dir_all(&dir);
      std::fs::create_dir_all(&dir).unwrap();
      dir
   }

   #[test]
   fn reads_colors_toml_before_alacritty() {
      let dir = sample_dir("both");
      std::fs::write(dir.join("colors.toml"), "background = \"#1a1b26\"\n").unwrap();
      std::fs::write(dir.join("alacritty.toml"), "[colors.primary]\n").unwrap();
      assert_eq!(read_in(&dir).as_deref(), Some("background = \"#1a1b26\"\n"));
      std::fs::remove_dir_all(&dir).unwrap();
   }

   #[test]
   fn falls_back_to_alacritty_toml() {
      let dir = sample_dir("alacritty");
      std::fs::write(dir.join("alacritty.toml"), "[colors.primary]\n").unwrap();
      assert_eq!(read_in(&dir).as_deref(), Some("[colors.primary]\n"));
      std::fs::remove_dir_all(&dir).unwrap();
   }

   #[test]
   fn reads_the_current_theme_under_a_home_folder() {
      let home = sample_dir("home");
      assert_eq!(read_home(&home), None);
      let theme = home.join(".config/omarchy/current/theme");
      std::fs::create_dir_all(&theme).unwrap();
      std::fs::write(theme.join("colors.toml"), "background = \"#123456\"\n").unwrap();
      assert_eq!(read_home(&home).as_deref(), Some("background = \"#123456\"\n"));
      std::fs::remove_dir_all(&home).unwrap();
   }

   #[test]
   fn none_without_a_theme() {
      let dir = sample_dir("empty");
      assert_eq!(read_in(&dir), None);
      assert_eq!(read_in(&dir.join("missing")), None);
      std::fs::remove_dir_all(&dir).unwrap();
   }
}
