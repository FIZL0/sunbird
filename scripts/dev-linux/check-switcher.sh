# shellcheck shell=sh
# vimcord-check's steps for the quick switcher. Sourced by vimcord-check.sh.

# A checksum of the status bar's mode block, at its left end: NORMAL and
# INSERT differ in label and fill.
check_mode_block() {
   grim -g "0,$((CHECK_H - 20)) 110x20" - 2>/dev/null | cksum | cut -d ' ' -f 1
}

# Fails, and returns 1, when the mode block differs from $1, the one taken in
# NORMAL.
check_mode_normal() {
   if [ "$(check_mode_block)" = "$1" ]; then
      echo "   status bar at NORMAL"
   else
      check_fail "'$2' left the status bar out of NORMAL"
      return 1
   fi
}

# Fails when the keys leave the screen left of the member list as it was,
# blinking caret or not: no checksum after them matches one from before.
check_main_differs() {
   what="$1"
   shift
   before=$(check_shots)
   check_step "$what" "$@" || return 1
   if check_shots_meet "$before" "$(check_shots)"; then
      check_fail "'$what' changed nothing on screen"
   else
      echo "   screen changed"
   fi
}

# Whether Discord's quick switcher shows: 'open' when rows of its top edge
# are its panel's fill for 600 px on end, else nothing. The panel is centred
# in the window, over the channel list and the messages, so no such run is
# there without it. Its top edge is 186 px above the window's middle at
# every height from 700 to 1200 (task B159a).
check_switcher_open() {
   grim -t ppm -g "$((CHECK_W / 2 - 340)),$((CHECK_H / 2 - 188)) 680x30" - 2>/dev/null | tail -c $((680 * 30 * 3)) \
      | od -An -v -tu1 -w3 | awk '
      (NR - 1) % 680 == 0 { fill = 0 }
      {
         fill = ($1 == 29 && $2 == 29 && $3 == 29) ? fill + 1 : 0
         if (fill == 600) open = "open"
      }
      # A failed or short capture must not read as a closed switcher.
      END { if (NR < 680 * 30) print "an unreadable screen"; else print open }'
}

# One Escape with the quick switcher open: fails when it still shows after it
# (task B130: a changed screen alone passed with only the text gone). Fails
# too when it does not see it before, as it could then not see it stay.
# Usage: check_switcher_escape <what>
check_switcher_escape() {
   switcher_what="$1"
   switcher_was=$(check_switcher_open)
   if [ "$switcher_was" != open ]; then
      check_fail "'$switcher_what': the quick switcher is not open before it, or check_switcher_open cannot see it (saw '${switcher_was:-nothing}')"
   fi
   check_step "$switcher_what" -k Escape || return 1
   switcher_left=$(check_switcher_open)
   if [ -n "$switcher_left" ]; then
      check_fail "'$switcher_what' left the quick switcher: $switcher_left"
      # Close it, so the next steps' keys do not type into it.
      check_step "Escape again, to close the quick switcher left open" -k Escape || return 1
   else
      echo "   quick switcher closed"
   fi
}

# Ends the check unless the quick switcher shows, within 5 s: with none open,
# Return sends the message box's draft and a click lands on the message list,
# where a reaction can be (task B159b). Call it right before that key or
# click. Usage: check_switcher_must <what>
check_switcher_must() {
   if ! check_switcher_await; then
      check_fail "'$1': the quick switcher is not open (saw '${guard_saw:-nothing}'), so it is not done: the check stops"
      exit 1
   fi
}

# Return in the quick switcher, after the keys that open it.
# Usage: check_switcher_return <what>
check_switcher_return() {
   check_switcher_must "$1"
   check_step "$1" -k Return
}

# Escape after a click closed the quick switcher, which vimcord does not see:
# its keys must leave the message box as it was and no search open.
check_switcher_clicked_away() {
   check_step "Ctrl+K, to click away" -M ctrl -k k -m ctrl || return 1
   check_switcher_must "how in the quick switcher"
   check_step "how, to click away" -k h -k o -k w || return 1
   check_switcher_must "a click beside the quick switcher"
   if ! check_pointer move $((CHECK_W / 2 + 20)) 700 wait 200 click wait 500; then
      check_fail "the virtual pointer could not click beside the quick switcher"
   fi
   if [ -n "$(check_switcher_open)" ]; then
      check_fail "a click beside the quick switcher did not close it"
   fi
   check_box_same "Escape after a click closed the quick switcher" -k Escape || return 1
   search_left=$(check_search_open)
   if [ -n "$search_left" ]; then
      check_fail "Escape after a click closed the quick switcher left search open: $search_left"
      check_step "Escape again, to close the search left open" -k Escape || return 1
   fi
}

check_switcher_steps() {
   check_screen_changes "Space Space" -k space -k space || exit 1
   check_switcher_escape "Escape" || exit 1
   # Discord's own Ctrl+K enters INSERT as Space Space does, so the letters
   # go into the quick switcher's search. They are keys vimcord does nothing
   # with in NORMAL, so on a vimcord that stayed in NORMAL they change nothing.
   check_step "Ctrl+K" -M ctrl -k k -m ctrl || exit 1
   check_main_differs "how after Ctrl+K" -k h -k o -k w || exit 1
   # One Escape closes it, text and all, and vimcord comes back to NORMAL.
   check_switcher_escape "Escape with text in the quick switcher" || exit 1
   check_step "Space f how" -k space -k f -s 800 -k h -k o -k w || exit 1
   check_switcher_escape "Escape with text after Space f" || exit 1
   check_switcher_clicked_away || exit 1
   # Back in NORMAL, k scrolls and types nothing. Not j: the channel opens at
   # its newest message, where Page Down has nowhere to go.
   check_screen_changes "k after Escape" -k k -k k -k k || exit 1
   # Return picks a channel in the quick switcher and comes back to NORMAL.
   # Twice, so it goes to the most recent channel and back to this one.
   normal=$(check_mode_block)
   check_step "Space Space" -k space -k space || exit 1
   check_switcher_return "Space Space Return" || exit 1
   check_mode_normal "$normal" "Space Space Return" || exit 1
   check_step "Space Space again" -k space -k space || exit 1
   check_switcher_return "Space Space Return again" || exit 1
   check_mode_normal "$normal" "Space Space Return again" || exit 1
}
