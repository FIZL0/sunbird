# shellcheck shell=sh
# vimcord-check's steps for x, the delete dialog (task B133a): x opens it on
# the message under the cursor and Escape closes it at once, deleting
# nothing. x runs in a deferred call, outside its key press, so the Escape
# after it must not wait for the dialog's answer. Run only when named
# (VIMCORD_CHECK_AREAS=delete_dialog), as the dialog is on a real message:
# only Escape is pressed while it can be open, never Return, Space or Tab.
# When it does not open or close in time the whole check ends there, so no
# later key can reach a dialog still open or late. Any change in the middle of
# the window counts as the dialog: look at the screenshots.
# A busy machine can stall Discord's main thread for seconds, and Escape then
# closes the dialog late with or without vimcord's waiting: look for 'main
# thread stall' in the log before you blame the keys.
# Sourced by vimcord-check.sh, after check-message.sh.

# How long the dialog may take to open and to close, in tenths of a second.
# Closing must stay below the 2 s that keys wait for a plugin at most
# (key_order.rs), or an Escape held back for x would pass too.
CHECK_DELETE_OPEN=50
CHECK_DELETE_CLOSE=15

# The middle of the window, where the dialog shows, at 1280x800. Not the
# toasts at the bottom right: a busy Discord draws y i's late and keeps it up
# for longer, so it came and went between the pictures.
CHECK_DELETE_AREA="300,280 680x260"

# A checksum of that part of the window. Ends the check when no picture can be
# taken, which would pass for a change.
check_delete_area() {
   delete_sum=$(grim -g "$CHECK_DELETE_AREA" - 2>/dev/null | cksum)
   [ "${delete_sum##* }" != 0 ] || return 1
   echo "${delete_sum%% *}"
}

# Milliseconds since the epoch.
check_now_ms() {
   date +%s%3N
}

# Waits up to $2 tenths of a second for CHECK_DELETE_AREA to match the
# checksum $1 ($3 = same) or not to ($3 = other).
check_delete_wait() {
   delete_end=$(($(check_now_ms) + $2 * 100))
   while :; do
      delete_now=$(check_delete_area) || {
         check_fail "x: no picture of the window"
         exit 1
      }
      if [ "$1" = "$delete_now" ]; then
         [ "$3" = same ] && return 0
      else
         [ "$3" = other ] && return 0
      fi
      [ "$(check_now_ms)" -ge "$delete_end" ] && return 1
      sleep 0.05
   done
}

# The ID of the message under the cursor, or nothing after 10 s. Never
# printed. The clipboard is overwritten first, so the ID is a new copy.
check_delete_id() {
   wl-copy "$CHECK_DELETE_MARK" 9>&- || return 1
   check_keys -k y -k i || return 1
   for _ in 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 20; do
      sleep 0.5
      delete_copied=$(check_clipboard)
      if [ "$delete_copied" != "$CHECK_DELETE_MARK" ]; then
         echo "$delete_copied"
         return 0
      fi
   done
}
CHECK_DELETE_MARK="vimcord-check: nothing copied"

check_delete_dialog_steps() {
   if ! command -v wl-paste >/dev/null 2>&1 || ! command -v wl-copy >/dev/null 2>&1; then
      check_fail "x: needs wl-copy and wl-paste to see that the message is still there"
      return 0
   fi
   check_step "G then k: the cursor on a message" -M shift -k g -m shift -s 300 -k k || exit 1
   delete_id=$(check_delete_id)
   case "$delete_id" in
      '' | *[!0-9]*)
         check_fail "x: y i copied no message ID, so x is not pressed"
         return 0
         ;;
   esac
   # y i ran after k, so the cursor has moved: time to draw it, then the
   # picture to compare with.
   sleep 3
   check_snap "before x"
   delete_before=$(check_delete_area) || {
      check_fail "x: no picture of the window, so x is not pressed"
      exit 1
   }
   for delete_round in 1 2 3; do
      echo "-- x: the delete dialog, round $delete_round"
      check_keys -k x || exit 1
      if ! check_delete_wait "$delete_before" "$CHECK_DELETE_OPEN" other; then
         check_fail "x: no dialog in $((CHECK_DELETE_OPEN / 10)) s"
         exit 1
      fi
      sleep 1
      check_snap "x the delete dialog $delete_round"
      check_alive "x" || exit 1
      delete_start=$(check_now_ms)
      check_keys -k Escape || exit 1
      if check_delete_wait "$delete_before" "$CHECK_DELETE_CLOSE" same; then
         echo "   Escape closed it, seen $(($(check_now_ms) - delete_start)) ms after it was sent"
      else
         check_fail "Escape did not close the delete dialog in $((CHECK_DELETE_CLOSE * 100)) ms"
         check_snap "Escape after x $delete_round"
         exit 1
      fi
      check_snap "Escape after x $delete_round"
      check_alive "Escape after x" || exit 1
   done
   if [ "$(check_delete_id)" = "$delete_id" ]; then
      echo "   the message is still there, under the cursor"
   else
      check_fail "x then Escape: y i no longer copies the same message's ID"
   fi
   if grep -q 'Deleted the message\|did not let you delete it\|Could not delete it' "$LOG"; then
      check_fail "x then Escape sent a delete request (its toast is in the log)"
   else
      echo "   no delete request's toast in the log"
   fi
}
