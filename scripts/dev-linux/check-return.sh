# shellcheck shell=sh
# vimcord-check's steps for Return in NORMAL with no message cursor on
# screen (task B125): it goes on to Discord, which sends what is in the
# message box, and shows no toast. Run only when named
# (VIMCORD_CHECK_AREAS=return_key), as the first area: no j or k was pressed
# yet, so no message cursor shows, and nothing was pasted into the Discord
# the check started. Return is pressed only once the box's text was read
# back as empty. That reads no attached file: look at the screenshot of the
# emptied box before you trust a channel that may hold one. Sourced by
# vimcord-check.sh.

# How many times the log holds the toast of a message key with no cursor.
check_no_cursor_toasts() {
   grep -c '\[toast\] Put the cursor on a message first' "$LOG" 2>/dev/null || true
}

# Left on the clipboard before the box is copied: Discord copies nothing
# from an empty box, so reading it back means the box is empty, while a
# clipboard that cannot be read does not.
CHECK_RETURN_MARK="vimcord-check: nothing copied"

# Returns 0 only when the message box was read as empty.
check_box_reads_empty() {
   wl-copy "$CHECK_RETURN_MARK" 9>&- || return 1
   check_step "i: to read the message box" -k i || exit 1
   [ "$(check_box_text)" = "$CHECK_RETURN_MARK" ]
}

check_return_key_steps() {
   if ! command -v wl-paste >/dev/null 2>&1 || ! command -v wl-copy >/dev/null 2>&1; then
      check_fail "Return with no cursor: needs wl-copy and wl-paste to see that the message box is empty"
      return 0
   fi
   if ! check_box_reads_empty; then
      check_fail "the message box is not empty (a draft?): left as it is, Return is not pressed"
      return 0
   fi
   # The letters read back show that the place has a message box, with the
   # focus, so the empty reads mean an empty box. Not check_box_place: in a
   # DM its pixels take in the profile beside the box.
   check_step "i ab in the message box" -k i -k a -k b || exit 1
   if [ "$(check_box_text)" != "ab" ]; then
      check_fail "the message box does not read ab: Return is not pressed"
      return 0
   fi
   check_step "empty the message box" -k i -M ctrl -k a -m ctrl -k BackSpace -s 300 -k Escape || exit 1
   if ! check_box_reads_empty; then
      check_fail "the message box did not empty: Return is not pressed"
      return 0
   fi
   check_return_no_toast "Return with no message cursor, the message box empty" -k Return
   # The other message keys keep the toast: y i only copies.
   toasts=$(check_no_cursor_toasts)
   check_step "y i with no message cursor" -k y -k i || exit 1
   if [ "$(check_no_cursor_toasts)" = "$toasts" ]; then
      check_fail "y i with no message cursor showed no toast"
   else
      echo "   the toast shows"
   fi
   # That the Enter reaches Discord, shown without sending a message: Escape
   # leaves a list pane but Discord keeps its ring there, so its Enter opens
   # the ringed server. A folder has no title to change, so this only notes.
   check_step "1 j Escape: a ringed server, the messages pane" -k 1 -s 1500 -k j -s 300 -k Escape || exit 1
   return_before=$(check_title)
   check_return_no_toast "Return with the ring on a server" -k Return
   if [ "$return_before" = "$(check_title)" ]; then
      echo "   title unchanged (a folder?)"
   else
      echo "   title changed: Discord got the Enter"
   fi
}

# As check_step, and fails when the keys show the toast.
check_return_no_toast() {
   toasts=$(check_no_cursor_toasts)
   check_step "$@" || exit 1
   if [ "$(check_no_cursor_toasts)" = "$toasts" ]; then
      echo "   no toast"
   else
      check_fail "'$1' showed the toast 'Put the cursor on a message first'"
   fi
}
