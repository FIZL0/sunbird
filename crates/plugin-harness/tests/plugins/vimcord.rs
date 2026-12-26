use plugin_harness::{
   Host,
   scenario,
};

// Only Linux takes plain keys and sends keys on. Elsewhere a held Ctrl+K would
// keep Discord's quick switcher shut (task B186).
scenario!(holds_keys_only_where_it_can_send_them_on, |app| {
   let held = app.shortcuts();
   let logged = app.logged();
   if matches!(app.host(), Host::Linux) {
      for key in ["ctrl+K", "J", "K", "Z", "shift+/", "\\r"] {
         assert!(held.iter().any(|name| name == key), "{key} is not held: {held:?}");
      }
      assert!(
         !logged.iter().any(|line| line.contains("needs Linux desktop")),
         "{logged:#?}"
      );
      return;
   }
   assert!(held.is_empty(), "held where no key can be sent on: {held:?}");
   assert_eq!(logged.len(), 1, "{logged:#?}");
   assert!(logged[0].contains("needs Linux desktop"), "{logged:#?}");
});
