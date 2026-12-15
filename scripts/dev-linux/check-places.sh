# shellcheck shell=sh
# vimcord-check's steps for moving between channels and servers, and back and
# forward. Sourced by vimcord-check.sh.

# A move that must change the title. When it opens a server's honeypot
# channel (task B109), says so; the next move leaves it, and nothing but
# move keys is pressed there.
check_places_move() {
   check_title_changes "$@" || exit 1
   check_honeypot_moved || true
}

check_places_steps() {
   check_places_move "J" -M shift -k j -m shift
   check_places_move "K" -M shift -k k -m shift
   check_places_move "gt" -k g -k t
   check_places_move "gT" -k g -M shift -k t -m shift
   # Back to the server gt left, then forward again.
   check_places_move "Ctrl-o: back" -M ctrl -k o -m ctrl
   check_title_changes "Ctrl-i: forward" -M ctrl -k i -m ctrl || exit 1
   # The next area presses its keys where this one leaves Discord: never in
   # a honeypot channel.
   check_honeypot_leave
}
