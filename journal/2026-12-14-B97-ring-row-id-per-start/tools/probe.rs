// B97 probe (never merged), as run 5 used it: paste into crates/runtime-desktop/src/ring_slot.rs and add
// `#[cfg(target_os = "linux")] ring_slot::b97_probe();` at the top of `start` in lib.rs.

/// `read` logs ringed_row, a number calls ring_row, from the file $R30_DIR/b97-go.
#[cfg(target_os = "linux")]
pub fn b97_probe() {
   let Some(dir) = std::env::var_os("R30_DIR") else { return };
   let go = std::path::PathBuf::from(dir).join("b97-go");
   std::thread::spawn(move || loop {
      std::thread::sleep(std::time::Duration::from_millis(50));
      let Ok(text) = std::fs::read_to_string(&go) else { continue };
      let text = text.trim().to_owned();
      if text == "read" {
         let key = ringed_row();
         log::info!("B97 probe: ringed_row() = {key:?}");
         let _ = std::fs::write(go.with_file_name("b97-key"), key.map_or(0, |k| k).to_string());
      } else if let Ok(key) = text.parse::<u64>() {
         let result = ring_row(key);
         log::info!("B97 probe: ring_row({key:#x}) = {result:?}");
      }
      let _ = std::fs::remove_file(&go);
   });
}
