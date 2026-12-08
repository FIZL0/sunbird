# shellcheck shell=sh
# vimcord-check's steps for the TUI look: a frame around each of Discord's
# four panels with its number 1-4 in its border, the focused one lit. Sourced
# by vimcord-check.sh.

# A checksum of the headless output above the status bar, which names the
# pane too: a change there is the frames (or Discord's own ring).
check_look_shot() {
   grim -g "0,0 ${CHECK_W}x$((CHECK_H - 20))" - 2>/dev/null | cksum | cut -d ' ' -f 1
}

# Sends keys and fails when nothing above the status bar changed: a pane key
# lights another frame.
check_look_changes() {
   what="$1"
   shift
   before=$(check_look_shot)
   check_step "$what" "$@" || return 1
   if [ "$before" = "$(check_look_shot)" ]; then
      check_fail "'$what' changed nothing on screen"
   else
      echo "   screen changed"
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
      check_fail "turning the TUI look off changed nothing on screen"
   else
      echo "   screen changed"
   fi
   echo "-- the TUI look setting on again"
   if ! check_look_set true; then
      check_fail "could not turn the TUI look setting back on"
      exit 1
   fi
   sleep 1.5
   check_snap "look on again"
   check_alive "the TUI look setting on again" || exit 1
   # A clock or an animated emoji can change the screen meanwhile, so this
   # only says what it saw.
   if [ "$before" != "$(check_look_shot)" ]; then
      echo "   screen not as before (look at the screenshot)"
   else
      echo "   screen as before"
   fi
}
