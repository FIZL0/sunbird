// T84 PROBE (temporary, never merged): times the walk and the scan on Discord's own heap.
#[cfg(target_os = "linux")]
pub fn t84_probe() {
   std::thread::spawn(|| {
      for wait in [40u64, 40, 40, 40] {
         std::thread::sleep(std::time::Duration::from_secs(wait));
         let Some(heap) = main_heap() else {
            log::info!("T84 probe: no [heap]");
            continue;
         };
         let mb = (heap.end - heap.start) as f64 / f64::from(1u32 << 20);
         let started = std::time::Instant::now();
         let scan = scan_heap(&Live, heap.clone());
         let scan_ms = started.elapsed().as_secs_f64() * 1000.0;
         let base = phoenix_runtime::state().map(|state| {
            use crate::os::{DesktopOs, Os};
            Os::image_base(&state.image)
         });
         let started = std::time::Instant::now();
         let find = base.map(|base| find_page(&Live, base, Some(heap)));
         let find_ms = started.elapsed().as_secs_f64() * 1000.0;
         log::info!(
            "T84 probe: [heap] {mb:.1} MB; scan {scan:?} in {scan_ms:.1} ms; walk then scan {find:?} in {find_ms:.1} ms"
         );
      }
   });
}
