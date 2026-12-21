# shellcheck shell=sh
# What vimcord-check looks at before it presses Return without the quick
# switcher (task B159c). In the messages pane, Return with no message cursor
# on screen is Discord's own Enter, which sends what is in the message box: a
# draft of the person's. So Return is pressed there only with the box read as
# empty, and in a list pane only while the status bar names that pane;
# vimcord then sends its Enter to Discord only while the list has Discord's
# focus. Else the check ends here. Sourced by vimcord-check.sh.

# The status bar's mode and pane ("NORMAL", "2 channels") in the servers and
# the channels pane, as check_bare_return_learn saw them.
CHECK_PANE_SERVERS=""
CHECK_PANE_CHANNELS=""

# A checksum of the status bar's left 200 px: the mode and the pane's name,
# without the open channel's name at the right end. It was the same in a pane
# wherever the ring was (task B159c's journal). Nothing when grim took no
# picture, which names no pane.
check_pane_label() {
   grim -g "0,$((CHECK_H - 20)) 200x20" - 2>/dev/null | cksum | awk '$2 > 0 { print $1 }'
}

# Ends the check, as the next key could send a draft.
check_bare_return_end() {
   check_fail "$1: Return is not pressed"
   echo "   the check ends here: a Return in the messages pane could send a draft" >&2
   exit 1
}

# Waits up to 5 s for check_pane_label to read $1; returns 1 when it does not.
check_pane_await() {
   for _ in 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 20 21 22 23 24 25; do
      [ "$(check_pane_label)" != "$1" ] || return 0
      sleep 0.2
   done
   return 1
}

# As check_pane_await, for a label that differs from $1; keeps it in
# pane_other.
check_pane_await_other() {
   for _ in 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 20 21 22 23 24 25; do
      pane_other=$(check_pane_label)
      [ -z "$pane_other" ] || [ "$pane_other" = "$1" ] || return 0
      sleep 0.2
   done
   return 1
}

# Learns what the status bar shows in the servers and the channels pane, for
# check_bare_return_pane. Run in NORMAL, before an area's first pane key; it
# ends in the messages pane. Goes back with 3, never Escape, which marks the
# channel read when the pane key before it was lost. The channels pane comes
# last: Discord's focus then leaves the server list, whose tooltip can cover
# the bar. Ends the check when a pane key does not show.
check_bare_return_learn() {
   check_step "3: the messages pane, to learn what the status bar shows" -k 3 || exit 1
   pane_messages=$(check_pane_label)
   [ -n "$pane_messages" ] || check_bare_return_end "the status bar could not be read (grim)"
   check_step "1: the servers pane, to learn its name" -k 1 || exit 1
   check_pane_await_other "$pane_messages" \
      || check_bare_return_end "1 left the status bar's pane as it was"
   CHECK_PANE_SERVERS=$pane_other
   check_step "3: back to the messages pane" -k 3 || exit 1
   check_pane_await "$pane_messages" \
      || check_bare_return_end "3 did not bring back the status bar of the messages pane"
   check_step "2: the channels pane, to learn its name" -k 2 || exit 1
   check_pane_await_other "$pane_messages" \
      || check_bare_return_end "2 left the status bar's pane as it was"
   CHECK_PANE_CHANNELS=$pane_other
   check_step "3: the messages pane again" -k 3 || exit 1
   check_pane_await "$pane_messages" \
      || check_bare_return_end "3 did not bring back the status bar of the messages pane"
   if [ "$CHECK_PANE_SERVERS" = "$CHECK_PANE_CHANNELS" ]; then
      check_bare_return_end "the status bar shows the same for the servers and the channels pane"
   fi
}

# Ends the check unless the status bar names the pane $1 (servers or
# channels). Call it right before each Return in a list pane, after the keys
# that ring the row, so no other key comes between.
check_bare_return_pane() {
   case "$1" in
      servers) pane_wanted=$CHECK_PANE_SERVERS ;;
      *) pane_wanted=$CHECK_PANE_CHANNELS ;;
   esac
   [ -n "$pane_wanted" ] || check_bare_return_end "what the status bar shows in the $1 pane was not learned"
   check_pane_await "$pane_wanted" || check_bare_return_end "the status bar does not name the $1 pane"
}

# Ends the check unless the message box reads as empty, twice: wtype's Shift
# can get lost on its way, and a draft then reads as empty (task B158). An
# attached file is not seen. The message cursor hides meanwhile and comes
# back with NORMAL.
check_bare_return_box() {
   for _ in 1 2; do
      box_text=0
      check_box_has_text || box_text=$?
      case $box_text in
         0) check_bare_return_end "the message box holds text (a draft?), left as it is" ;;
         1) ;;
         *) check_bare_return_end "the message box could not be read" ;;
      esac
   done
}
