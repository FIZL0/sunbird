# shellcheck shell=sh
# vimcord-check's steps for the TUI look: a frame around each of Discord's
# four panels with its number 1-4 in its border, the focused one lit. Sourced
# by vimcord-check.sh.

# A checksum of the strip the frames' labels lie in: under sway's 26 px title
# and Discord's 32 px one, 14 px tall, right of the server rail. Discord's
# ring and the status bar are outside it, and each pane key lights or unlights
# a label in it (the rail's own label is left of it, but going to or from
# pane 1 always changes another frame's).
check_look_shot() {
   grim -g "80,58 $((CHECK_W - 80))x14" - 2>/dev/null | cksum | cut -d ' ' -f 1
}

# Sends keys and fails when the frames' labels did not change: a pane key
# lights another frame.
check_look_changes() {
   what="$1"
   shift
   before=$(check_look_shot)
   check_step "$what" "$@" || return 1
   if [ "$before" = "$(check_look_shot)" ]; then
      check_fail "'$what' left the frames' labels as they were: no frame lit or unlit"
   else
      echo "   labels changed"
   fi
}

# Turns vimcord's TUI look setting on or off through the debug shell.
# Usage: check_look_set true|false
check_look_set() {
   tok=$(cat "$DATA/debug-shell-token" 2>/dev/null || true)
   curl -fsS -X POST -H "X-Sunbird-Token: $tok" -H 'Content-Type: application/json' \
      -d "{\"key\":\"tui\",\"value\":$1}" "http://127.0.0.1:4242/plugins/vimcord/setting" >/dev/null
}

check_look_steps() {
   check_snap "look: four labelled panels, the messages one lit"
   check_look_changes "1: the servers frame lights up" -k 1 || exit 1
   check_look_changes "2: the channels frame lights up" -k 2 || exit 1
   check_look_changes "3: the messages frame lights up" -k 3 || exit 1
   check_look_changes "4: the members frame lights up" -k 4 || exit 1
   check_look_changes "Escape: back to the messages frame" -k Escape || exit 1
   before=$(check_look_shot)
   echo "-- the TUI look setting off: Discord's own layout"
   if ! check_look_set false; then
      check_fail "could not turn the TUI look setting off"
      exit 1
   fi
   sleep 1.5
   check_snap "look off: Discord's own layout"
   check_alive "the TUI look setting off" || exit 1
   if [ "$before" = "$(check_look_shot)" ]; then
      check_fail "turning the TUI look off left the frames' labels on screen"
   else
      echo "   labels changed"
   fi
   echo "-- the TUI look setting on again"
   if ! check_look_set true; then
      check_fail "could not turn the TUI look setting back on"
      exit 1
   fi
   sleep 1.5
   check_snap "look on again"
   check_alive "the TUI look setting on again" || exit 1
   if [ "$before" != "$(check_look_shot)" ]; then
      check_fail "the frames' labels are not back as before the TUI look went off"
   else
      echo "   labels as before"
   fi
}
