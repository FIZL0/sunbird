# shellcheck shell=sh
# vimcord-check's steps for moving between channels and servers, and back and
# forward. Sourced by vimcord-check.sh.

# A move that must change the title. When it opens a server's honeypot
# channel (task B109), says so; the next move leaves it, and nothing but
# move keys is pressed there. The title is read only once it changed: under
# load it changes late (task B117). A title that never changes fails the
# move: the place open cannot be named, so it cannot be checked.
check_places_move() {
   check_places_title_moved "$@" || exit 1
   check_honeypot_moved || true
}

# As check_title_changes, but waits up to 5 s for the title to change.
# Returns 1 when it never did.
check_places_title_moved() {
   pm_what="$1"
   pm_before=$(check_title)
   check_step "$@" || exit 1
   if check_honeypot_title_moved "$pm_before"; then
      echo "   title changed"
   else
      check_fail "'$pm_what' left the window title as it was"
      return 1
   fi
}

check_places_steps() {
   check_places_move "J" -M shift -k j -m shift
   check_places_move "K" -M shift -k k -m shift
   check_places_move "gt" -k g -k t
   check_places_move "gT" -k g -M shift -k t -m shift
   # Back to the server gt left, then forward again.
   check_places_move "Ctrl-o: back" -M ctrl -k o -m ctrl
   # The next area presses its keys where this one leaves Discord: never in
   # a honeypot channel, and never where the title does not yet name the
   # place open.
   check_places_title_moved "Ctrl-i: forward" -M ctrl -k i -m ctrl || exit 1
   check_honeypot_leave
}
