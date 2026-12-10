# shellcheck shell=sh
# vimcord-check's steps for + (react): it opens Discord's own reaction picker
# on the message under the cursor in typing mode, t h u search it, Escape
# switches to moving (the status bar shows NORMAL), l moves the selection,
# i types again and Escape moves again. Then a second Escape closes the
# picker, and nothing is picked: a reaction on a real message is a change to
# the account others see. With VIMCORD_CHECK_REACT_ENTER=1 it presses Return
# instead, which reacts, and then takes the reaction back with the same keys
# (+ t h u Escape l Return on an emoji already reacted removes it). Up is
# never pressed (in the message box it opens an edit of your last message).
# Sourced by vimcord-check.sh.

# How many lines the log has now.
check_react_lines() {
   wc -l <"$LOG" 2>/dev/null || echo 0
}

# Whether the log says the picker opened after line $1.
check_react_opened() {
   tail -n "+$(($1 + 1))" "$LOG" 2>/dev/null | grep -q 'reaction picker: opened on message'
}

# + opens the picker and t h u search it; Escape moves, l moves the
# selection right.
check_react_to_l() {
   lines=$(check_react_lines)
   shot=$(check_shot)
   check_bar_changes "+: Discord's reaction picker on the message, INSERT (typing)" \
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
   check_main_changes "t h u: the picker's search shows thu's emoji" -k t -k h -k u || exit 1
   check_bar_changes "Escape: moving in the picker, NORMAL" -k Escape || exit 1
   check_main_changes "l: the picker's selection moves right" -k l || exit 1
}

check_react_steps() {
   check_step "G then k: the cursor on a message" -M shift -k g -m shift -s 300 -k k || exit 1
   check_react_to_l
   check_bar_changes "i: typing in the picker again, INSERT" -k i || exit 1
   check_bar_changes "Escape: moving in the picker again, NORMAL" -k Escape || exit 1
   if [ "${VIMCORD_CHECK_REACT_ENTER:-0}" = 1 ]; then
      check_main_changes "Return: reacts with the selected emoji, the picker closes" \
         -k Return || exit 1
      check_step "G then k: the cursor back on that message" \
         -M shift -k g -m shift -s 300 -k k || exit 1
      check_react_to_l
      check_main_changes "Return: takes the reaction back" -k Return || exit 1
      return
   fi
   check_main_changes "Escape again: the picker closed, NORMAL" -k Escape || exit 1
}
