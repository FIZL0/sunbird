# shellcheck shell=sh
# vimcord-check's steps for Return in NORMAL with no message cursor on
# screen (task B125): it goes on to Discord, which sends what is in the
# message box, and shows no toast. Run only when named
# (VIMCORD_CHECK_AREAS=return_key), as the first area: no j or k was pressed
# yet, so no message cursor shows. A real message is never sent: Return is
# pressed only once the box was read back empty. Sourced by vimcord-check.sh.

# How many times the log holds the toast of a message key with no cursor.
check_no_cursor_toasts() {
   grep -c '\[toast\] Put the cursor on a message first' "$LOG" 2>/dev/null || true
}

check_return_key_steps() {
   if ! command -v wl-paste >/dev/null 2>&1 || ! command -v wl-copy >/dev/null 2>&1; then
      check_fail "Return with no cursor: needs wl-copy and wl-paste to see that the message box is empty"
      return 0
   fi
   # The letters read back show that the place has a message box, with the
   # focus, so that nothing read after it is emptied means an empty box. Not
   # check_box_place: in a DM its pixels take in the profile beside the box.
   check_step "empty the message box, then type ab" -k i -M ctrl -k a -m ctrl -k BackSpace -s 300 -k a -k b || exit 1
   if [ "$(check_box_text)" != "ab" ]; then
      check_fail "the message box does not read ab: Return is not pressed"
      return 0
   fi
   check_step "empty the message box" -k i -M ctrl -k a -m ctrl -k BackSpace -s 300 -k Escape || exit 1
   wl-copy --clear
   check_step "i: to read the message box" -k i || exit 1
   if [ -n "$(check_box_text)" ]; then
      check_fail "the message box did not empty: Return is not pressed"
      return 0
   fi
   toasts=$(check_no_cursor_toasts)
   check_step "Return with no message cursor, the message box empty" -k Return || exit 1
   if [ "$(check_no_cursor_toasts)" = "$toasts" ]; then
      echo "   no toast"
   else
      check_fail "Return with no message cursor showed the toast 'Put the cursor on a message first'"
   fi
   # The other message keys keep the toast: y i only copies.
   toasts=$(check_no_cursor_toasts)
   check_step "y i with no message cursor" -k y -k i || exit 1
   if [ "$(check_no_cursor_toasts)" = "$toasts" ]; then
      check_fail "y i with no message cursor showed no toast"
   else
      echo "   the toast shows"
   fi
}
