# shellcheck shell=sh
# vimcord-check's steps for moving between channels and servers, and back and
# forward. Sourced by vimcord-check.sh.

check_places_steps() {
   check_title_changes "J" -M shift -k j -m shift || exit 1
   check_title_changes "K" -M shift -k k -m shift || exit 1
   check_title_changes "gt" -k g -k t || exit 1
   check_title_changes "gT" -k g -M shift -k t -m shift || exit 1
   # Back to the server gt left, then forward again.
   check_title_changes "Ctrl-o: back" -M ctrl -k o -m ctrl || exit 1
   check_title_changes "Ctrl-i: forward" -M ctrl -k i -m ctrl || exit 1
}
