# shellcheck shell=sh
# vimcord-check's steps for + (react): it opens Discord's own reaction picker
# on the message under the cursor, the step's screenshot shows it, and Escape
# closes it. Nothing is picked: Return and the arrows are never pressed, so no
# reaction is added, and Up is never pressed (in the message box it opens an
# edit of your last message). Sourced by vimcord-check.sh.

# How many lines the log has now.
check_react_lines() {
   wc -l <"$LOG" 2>/dev/null || echo 0
}

# Whether the log says the picker opened after line $1.
check_react_opened() {
   tail -n "+$(($1 + 1))" "$LOG" 2>/dev/null | grep -q 'reaction picker: opened on message'
}

check_react_steps() {
   check_step "G then k: the cursor on a message" -M shift -k g -m shift -s 300 -k k || exit 1
   lines=$(check_react_lines)
   shot=$(check_shot)
   check_bar_changes "+: Discord's reaction picker on the message, INSERT" \
      -M shift -k equal -m shift || exit 1
   if ! check_react_opened "$lines"; then
      check_fail "+ did not open the reaction picker (log: $LOG)"
      grep -n 'reaction picker' "$LOG" | tail -n 5 | cut -c 1-300 >&2
   else
      echo "   the log says the picker opened"
   fi
   if [ "$shot" = "$(check_shot)" ]; then
      check_fail "+ left the screen as it was"
   else
      echo "   screen changed"
   fi
   shot=$(check_shot)
   check_bar_changes "Escape: the picker closed, NORMAL" -k Escape || exit 1
   if [ "$shot" = "$(check_shot)" ]; then
      check_fail "Escape left the picker on screen"
   else
      echo "   screen changed"
   fi
}
