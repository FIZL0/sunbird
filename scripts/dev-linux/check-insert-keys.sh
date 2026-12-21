# shellcheck shell=sh
# vimcord-check's steps for vim's other INSERT keys (task F40): A, I, o and
# O enter INSERT with the caret at the end or start of the message box, or
# on a new line below or above. The box's text is read by selecting it all
# and copying it (Ctrl+A Ctrl+C in INSERT) into the headless sway's own
# clipboard, read with wl-paste. Nothing is sent: no Return, and the box is
# emptied after. Starts and ends in NORMAL with the message box empty and
# focused, as check_box_steps leaves it. Run alone, the box can hold a draft
# of the person's: the area then ends the check. Sourced by vimcord-check.sh.
#
# The letters typed in INSERT are lower case (x, y, z, w for the brief's X,
# Y, Z, W): wtype's Shift does not always reach Discord's message box in the
# headless sway, so a typed X arrived as x (seen in vimcord-check, task F40).
# The box is then compared exactly.

# The message box's text, copied in INSERT; back in NORMAL after.
check_box_text() {
   check_keys -M ctrl -k a -k c -m ctrl -s 300 -k Escape || return 1
   sleep 0.5
   check_clipboard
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

# Ends the check unless the message box reads as empty, twice: wtype's Shift
# can get lost on its way, and a draft then reads as empty (task B158). The
# steps empty the box with Ctrl+A, so a draft would be deleted (task B166).
check_insert_keys_box() {
   echo "-- is the message box empty?"
   for _ in 1 2; do
      has_text=0
      check_box_has_text || has_text=$?
      case $has_text in
         0)
            check_fail "the message box holds text (a draft?): left as it is, A, I, o, O not checked"
            exit 1
            ;;
         1) ;;
         *)
            check_fail "the message box could not be read: A, I, o, O not checked"
            exit 1
            ;;
      esac
   done
}

check_insert_keys_steps() {
   if ! command -v wl-paste >/dev/null 2>&1; then
      echo "-- A, I, o, O: skipped, no wl-paste to read the message box"
      return 0
   fi
   check_insert_keys_box
   check_step "i a b Escape: ab in the box" -k i -k a -k b -s 300 -k Escape || exit 1
   check_step "I x Escape: x at the start" -M shift -k i -m shift -s 300 -k x -s 300 -k Escape || exit 1
   check_step "A y Escape: y at the end" -M shift -k a -m shift -s 300 -k y -s 300 -k Escape || exit 1
   check_step "o z: z on a new line below" -k o -s 300 -k z || exit 1
   want=$(printf 'xaby\nz')
   got=$(check_box_text)
   if [ "$got" = "$want" ]; then
      echo "   the box reads xaby, then z on the next line"
   else
      check_fail "A, I, o: the box does not read xaby then z on the next line: $(check_box_said "$got")"
   fi
   check_step "O w: w on a new line above z" -M shift -k o -m shift -s 300 -k w || exit 1
   want=$(printf 'xaby\nw\nz')
   got=$(check_box_text)
   if [ "$got" = "$want" ]; then
      echo "   the box reads xaby, w, z on three lines"
   else
      check_fail "O: the box does not read xaby, w, z on three lines: $(check_box_said "$got")"
   fi
   check_step "empty the message box" -k i -M ctrl -k a -m ctrl -k BackSpace -s 300 -k Escape || exit 1
   check_fast_mode_steps || exit 1
}

# Task B133: keys typed with no gap around a mode change, while the plugin
# still handles the i or the Escape. Three rounds (VIMCORD_CHECK_FAST_ROUNDS
# sets another number, to see how often a key is lost), each types i hello
# Escape j k i x Escape in one go, and the box must read hellox. On an idle
# machine this passed before the fix too (wtype leaves a few ms per key). It
# failed live only with Discord alone slowed, its threads pinned to one core
# full of busy loops (task B133a's journal). The race itself is tested in
# shortcuts/linux/tests/key_order.rs.
check_fast_mode_steps() {
   for fast_round in $(seq "${VIMCORD_CHECK_FAST_ROUNDS:-3}"); do
      check_step "ihello Escape jk ix Escape with no gap, round $fast_round" \
         -k i -k h -k e -k l -k l -k o -k Escape -k j -k k -k i -k x -k Escape || return 1
      got=$(check_box_text)
      if [ "$got" = "hellox" ]; then
         echo "   the box reads hellox"
      else
         check_fail "typed with no gap: the box does not read hellox: $(check_box_said "$got")"
      fi
      check_step "empty the message box" -k i -M ctrl -k a -m ctrl -k BackSpace -s 300 -k Escape || return 1
   done
}
