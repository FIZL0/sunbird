# shellcheck shell=sh
# Runs vimcord-check in system24's colors, whatever Colors the person picked
# in vimcord's settings (task T117): the steps look for system24's greys on
# screen, and on another near-black palette they said a search box or a media
# viewer was missing that was there. Sourced by vimcord-check.sh.
#
# Both functions edit $DATA/plugins.json while no Discord runs, so the first
# frame has the colors already and Discord cannot write the file again after.
# The person's Colors wait in CHECK_COLORS_KEPT beside it: a check killed
# hard, whose cleanup never ran, leaves that file for the next one to use.
CHECK_COLORS_KEPT="$DATA/vimcord-check-colors.json"

# The saved Colors as JSON, or null when none is saved.
check_colors_saved() {
   jq -c '.settings.vimcord.colors' "$DATA/plugins.json"
}

# Saves Colors as <JSON value>; null takes the saved value away.
check_colors_write() {
   # Written in place, not renamed over, so the file keeps its mode.
   colors_new=$(jq -c --argjson value "$1" 'if $value == null
      then (if .settings.vimcord then del(.settings.vimcord.colors) else . end)
      else .settings.vimcord.colors = $value end' "$DATA/plugins.json") || return 1
   [ -n "$colors_new" ] || return 1
   printf '%s' "$colors_new" >"$DATA/plugins.json"
}

# Keeps the person's Colors and saves system24. Fails, with the settings as
# they were, when it cannot.
check_colors_pin() {
   mkdir -p "$DATA" || return 1
   if [ ! -s "$DATA/plugins.json" ]; then
      # Nothing saved yet: vimcord starts with its default, system24. The
      # look area may save a pick, which check_colors_restore takes away.
      echo null >"$CHECK_COLORS_KEPT"
      return
   fi
   colors_now=$(check_colors_saved) || return 1
   # A kept file from a check killed hard holds the person's Colors only
   # while that check's system24 is still saved: another value is newer.
   if [ ! -s "$CHECK_COLORS_KEPT" ] || [ "$colors_now" != '"system24"' ]; then
      printf '%s\n' "$colors_now" >"$CHECK_COLORS_KEPT" || return 1
   fi
   check_colors_write '"system24"' || return 1
   echo "Colors: system24 for the check; yours are put back after it"
}

# Puts the person's Colors back, from vimcord_check_cleanup, once Discord
# has exited. Does nothing when check_colors_pin kept none.
check_colors_restore() {
   [ -s "$CHECK_COLORS_KEPT" ] || return 0
   if [ ! -s "$DATA/plugins.json" ] || check_colors_write "$(cat "$CHECK_COLORS_KEPT")"; then
      rm -f "$CHECK_COLORS_KEPT"
      echo "Colors: yours are back"
   else
      echo "Could not put your Colors back in $DATA/plugins.json: pick them in Settings -> Sunbird -> vimcord (kept in $CHECK_COLORS_KEPT)" >&2
   fi
}
