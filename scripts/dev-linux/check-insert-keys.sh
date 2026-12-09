# shellcheck shell=sh
# vimcord-check's steps for vim's other INSERT keys (task F40): A, I, o and
# O enter INSERT with the caret at the end or start of the message box, or
# on a new line below or above. The box's text is read by selecting it all
# and copying it (Ctrl+A Ctrl+C in INSERT) into the headless sway's own
# clipboard, read with wl-paste and never printed. Nothing is sent: no
# Return, and the box is emptied after. Starts and ends in NORMAL with the
# message box empty and focused, as check_box_steps leaves it. Sourced by
# vimcord-check.sh.

# The message box's text, copied in INSERT, in lower case; back in NORMAL
# after. Lower case because wtype's Shift does not always reach Discord in
# the headless sway: X can arrive as x (seen in vimcord-check, task F40).
check_box_text() {
   check_keys -M ctrl -k a -k c -m ctrl -s 300 -k Escape || return 1
   sleep 0.5
   check_clipboard | tr '[:upper:]' '[:lower:]'
}

# Says what the box read when it is only the letters the check typed (no
# one's text), else only its size.
check_box_said() {
   case "$1" in
      *[!a-z"
"]*) echo "$(echo "$1" | wc -l) lines, $(echo "$1" | wc -c) bytes" ;;
      *) echo "it reads '$(echo "$1" | tr '\n' '/')'" ;;
   esac
}

check_insert_keys_steps() {
   if ! command -v wl-paste >/dev/null 2>&1; then
      echo "-- A, I, o, O: skipped, no wl-paste to read the message box"
      return 0
   fi
   check_step "i a b Escape: ab in the box" -k i -k a -k b -s 300 -k Escape || exit 1
   check_step "I X Escape: X at the start" -M shift -k i -m shift -s 300 \
      -M shift -k x -m shift -s 300 -k Escape || exit 1
   check_step "A Y Escape: Y at the end" -M shift -k a -m shift -s 300 \
      -M shift -k y -m shift -s 300 -k Escape || exit 1
   check_step "o Z: Z on a new line below" -k o -s 300 -M shift -k z -m shift || exit 1
   want=$(printf 'xaby\nz')
   got=$(check_box_text)
   if [ "$got" = "$want" ]; then
      echo "   the box reads XabY, then Z on the next line"
   else
      check_fail "A, I, o: the box does not read XabY then Z on the next line: $(check_box_said "$got")"
   fi
   check_step "O W: W on a new line above Z" -M shift -k o -m shift -s 300 -M shift -k w -m shift || exit 1
   want=$(printf 'xaby\nw\nz')
   got=$(check_box_text)
   if [ "$got" = "$want" ]; then
      echo "   the box reads XabY, W, Z on three lines"
   else
      check_fail "O: the box does not read XabY, W, Z on three lines: $(check_box_said "$got")"
   fi
   check_step "empty the message box" -k i -M ctrl -k a -m ctrl -k BackSpace -s 300 -k Escape || exit 1
}
