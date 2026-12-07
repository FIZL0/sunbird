# shellcheck shell=sh
# vimcord-check's steps for Discord's own panels and unread channels. Sourced
# by vimcord-check.sh.

check_panels_steps() {
   # Discord's own panels. ]u needs an unread channel, which the account may
   # not have, so it only says what it saw. Mute, deafen, disconnect and
   # mark-read change the account and are never sent here.
   check_title_note "]u: next unread channel" -k bracketright -k u || exit 1
   check_title_note "[u: back to the previous unread channel" -k bracketleft -k u || exit 1
   check_main_changes "Space i: the inbox opens" -k space -k i || exit 1
   check_main_changes "Escape closes the inbox" -k Escape || exit 1
   check_main_changes "Space p: the pins open" -k space -k p || exit 1
   check_main_changes "Escape closes the pins" -k Escape || exit 1
   # / opens search in INSERT; Escape goes to Discord too, as vimcord opened it.
   check_main_changes "/: search opens" -k slash || exit 1
   check_main_changes "Escape leaves search" -k Escape || exit 1
   # Discord's settings show the account's email and phone, so their
   # screenshots are deleted as soon as each step ends.
   check_private_step "Space comma: Discord settings open" -k space -k comma
   check_private_step "Escape closes Discord settings" -k Escape
   # Space backtick goes to the last server (or the DMs) and back again.
   check_title_changes "Space backtick: the last server" -k space -k grave || exit 1
   check_title_changes "Space backtick: back again" -k space -k grave || exit 1
   check_pane_steps
}

# The panes: 2 picks the channel list (the status bar names it) and puts
# Discord's focus there, ringing the open channel; j moves the ring to the
# next row without opening it (the title stays) and k moves it back. Return
# opens the ringed row, but a ringed voice channel would be joined, so Return
# is checked in the servers pane instead: 1 rings the row Discord remembers
# in the server list (the DMs, or a server rung or opened before), j moves
# the ring and k moves it back. Return opens the remembered row, or the first
# server after it when that row is a folder (check_server_opens), and Space
# backtick goes back, so the steps after start in the same channel.
# Return leaves the list for the messages pane, from which Tab steps to the
# members pane and Escape goes back.
check_pane_steps() {
   check_bar_changes "2: the status bar shows the channels pane" -k 2 || exit 1
   check_ring_moves "j in the channels pane: the ring moves, the title stays" -k j || exit 1
   check_ring_moves "k in the channels pane: the ring moves back" -k k || exit 1
   check_bar_changes "1: the servers pane" -k 1 || exit 1
   check_ring_moves "j in the servers pane: the ring moves, the title stays" -k j || exit 1
   check_ring_moves "k in the servers pane: the ring moves back" -k k || exit 1
   check_server_opens "Return in the servers pane: the ringed row opens" || exit 1
   check_title_changes "Space backtick: back to the channel before" -k space -k grave || exit 1
   check_bar_changes "Tab: the members pane" -k Tab || exit 1
   check_bar_changes "Escape: back to the messages pane" -k Escape || exit 1
}

# For a key that moves Discord's ring in a list: fails when the window title
# changes (something opened) or when nothing changes on screen (no ring
# moved). The member list is outside check_main's strip, so its timers count
# for nothing.
check_ring_moves() {
   what="$1"
   shift
   before=$(check_title)
   before_main=$(check_main)
   check_step "$what" "$@" || return 1
   if [ "$before" != "$(check_title)" ]; then
      check_fail "'$what' changed the window title: it opened something"
   elif [ "$before_main" = "$(check_main)" ]; then
      check_fail "'$what' changed nothing on screen: no ring moved"
   else
      echo "   title unchanged, screen changed"
   fi
}

# Return in the servers pane, which opens the ringed row. The ring may be on
# a server folder (it is when the check starts in a server just below one, or
# in a list of folders), and Return there leaves the title as it was: it
# opens the folder, or seemingly does nothing (both were seen). So while the
# title stays, 1 rings that row again, j moves the ring to the row after it
# (the folder's first server when it opened) and Return opens that, for up to
# eight rows. Once a server opens, 1 rings it, k the row before it, whose
# Return opened nothing, and Return there again closes the folder it opened,
# so Discord's list looks as before. Fails when no row changes the title.
check_server_opens() {
   # check_step sets what, so the step's own name is kept apart.
   server_what="$1"
   before=$(check_title)
   check_step "$server_what" -k Return || return 1
   rows=0
   while [ "$before" = "$(check_title)" ] && [ "$rows" -lt 8 ]; do
      echo "   title unchanged: the ringed row is a server folder"
      rows=$((rows + 1))
      check_step "1 j: the ring moves to the next row" -k 1 -k j || return 1
      check_step "Return: the ringed row opens" -k Return || return 1
   done
   if [ "$before" = "$(check_title)" ]; then
      check_fail "'$server_what' left the window title as it was, on $((rows + 1)) rows"
      return 0
   fi
   echo "   title changed"
   if [ "$rows" -gt 0 ]; then
      check_title_same "1 k Return: a folder Return opened closes again" -k 1 -k k -k Return || return 1
   fi
}

# For a key that must not open anything: fails when the window title changes.
check_title_same() {
   what="$1"
   shift
   before=$(check_title)
   check_step "$what" "$@" || return 1
   if [ "$before" = "$(check_title)" ]; then
      echo "   title unchanged"
   else
      check_fail "'$what' changed the window title: it opened something"
   fi
}

# check_main_changes for a step whose screen shows private account details:
# deletes the step's screenshot whether it passed or not, then exits on a
# failure as the other steps do.
check_private_step() {
   check_main_changes "$@"
   private_status=$?
   private_name=$(printf '%02d-%s' "$SHOT_N" "$1" | tr -c 'A-Za-z0-9-' '_')
   rm -f "$SHOT_DIR/$private_name.png"
   [ "$private_status" -eq 0 ] || exit 1
}
