# shellcheck shell=sh
# vimcord-check's steps for the bundled collapse-channels plugin (task B150):
# Ctrl+Shift+B collapses the channel list and brings it back, three times,
# with Discord still up after each. The plugin is packed from this checkout,
# installed through the debug shell, and removed once the check's Discord exits.
# Only when named: VIMCORD_CHECK_AREAS=collapse. Sourced by vimcord-check.sh.

CHECK_COLLAPSE_PLUGIN=collapse-channels

# Inside the channel list at its default width, past the server rail: the
# channel names, not the header above nor the account's panel below.
CHECK_COLLAPSE_LIST="90,140 180x400"

check_collapse_list() {
   grim -g "$CHECK_COLLAPSE_LIST" - 2>/dev/null | cksum | cut -d ' ' -f 1
}

# Checksums of the channel list, one every 0.2 s for 1.6 s.
check_collapse_shots() {
   for _ in 1 2 3 4 5 6 7 8; do
      check_collapse_list
      sleep 0.2
   done
}

# Puts back what the area changed: the plugin, its saved state and the list of
# plugins that are on. vimcord_check_cleanup calls this once Discord has
# exited, while CHECK_COLLAPSE_INSTALLED is 1, so a crash cleans up the same
# way and Discord cannot write its list again after.
check_collapse_restore() {
   rm -f "$DATA/plugins/$CHECK_COLLAPSE_PLUGIN.wasm" "$DATA/storage/$CHECK_COLLAPSE_PLUGIN.json"
   rmdir "$DATA/storage" 2>/dev/null
   if mv -f "$CHECK_DIR/plugins.json" "$DATA/plugins.json"; then
      echo "The $CHECK_COLLAPSE_PLUGIN plugin was removed"
   else
      echo "Could not put back $DATA/plugins.json: turn $CHECK_COLLAPSE_PLUGIN off in Settings -> Sunbird" >&2
   fi
}

check_collapse_steps() {
   if [ -e "$DATA/plugins/$CHECK_COLLAPSE_PLUGIN.wasm" ] \
      || [ -e "$DATA/storage/$CHECK_COLLAPSE_PLUGIN.json" ]; then
      check_fail "$CHECK_COLLAPSE_PLUGIN or its saved state is there already; the area would remove it, so it does not run"
      return 0
   fi
   echo "-- install the $CHECK_COLLAPSE_PLUGIN plugin"
   if ! (cd "$REPO" && cargo run --quiet --release -p plugin-pack -- --dev \
      "plugins/$CHECK_COLLAPSE_PLUGIN" --out "$CHECK_DIR/collapse" >/dev/null); then
      check_fail "could not pack plugins/$CHECK_COLLAPSE_PLUGIN"
      return 0
   fi
   if ! cp "$DATA/plugins.json" "$CHECK_DIR/plugins.json"; then
      check_fail "could not copy $DATA/plugins.json, to put it back after"
      return 0
   fi
   CHECK_COLLAPSE_INSTALLED=1
   check_double_click_api PUT "/plugins/$CHECK_COLLAPSE_PLUGIN" \
      --data-binary "@$CHECK_DIR/collapse/$CHECK_COLLAPSE_PLUGIN.wasm" >/dev/null \
      || check_fail "could not install $CHECK_COLLAPSE_PLUGIN through the debug shell"
   rm -f "$CHECK_DIR/collapse/$CHECK_COLLAPSE_PLUGIN.wasm"
   rmdir "$CHECK_DIR/collapse" 2>/dev/null || true
   if ! enable_plugin "$CHECK_COLLAPSE_PLUGIN"; then
      check_fail "could not turn $CHECK_COLLAPSE_PLUGIN on"
      return 0
   fi
   grep -o 'channel sidebar: .*' "$LOG" | sed 's/^/   /' || true
   sleep 2
   for round in 1 2 3; do
      open=$(check_collapse_shots)
      check_step "Ctrl+Shift+B: the channel list collapses ($round)" \
         -M ctrl -M shift -k b -m shift -m ctrl || exit 1
      if check_shots_meet "$open" "$(check_collapse_shots)"; then
         check_fail "Ctrl+Shift+B left the channel list as it was"
      else
         echo "   the channel list collapsed"
      fi
      # The render that skips the handle runs again and again meanwhile.
      check_step "k and j: Discord draws with the channel list collapsed ($round)" \
         -k k -s 300 -k k -s 300 -k j -s 300 -k j || exit 1
      check_step "Ctrl+Shift+B: the channel list comes back ($round)" \
         -M ctrl -M shift -k b -m shift -m ctrl || exit 1
      if check_shots_meet "$open" "$(check_collapse_shots)"; then
         echo "   the channel list is back as it was"
      else
         check_fail "the channel list did not come back as it was"
      fi
   done
}
