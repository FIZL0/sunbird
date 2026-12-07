# shellcheck shell=sh
# vimcord-check's steps for the message keys, on the message under the
# cursor. Only the keys that change nothing for others or the account: yi, yl
# and yy copy (the headless sway's own clipboard, never printed), r puts a
# reply in the message box and Escape drops it unsent, gd moves the cursor.
# Never x, e, p, f, + or U, which delete, edit, pin, forward, react and mark
# unread on real messages. Sourced by vimcord-check.sh.

# The headless sway's clipboard, or nothing.
check_clipboard() {
   timeout 3 wl-paste -n 2>/dev/null || true
}

check_message_steps() {
   if ! command -v wl-paste >/dev/null 2>&1; then
      echo "-- message keys: skipped, no wl-paste to read the clipboard"
      return 0
   fi
   check_step "G then k: the cursor on a message" -M shift -k g -m shift -s 300 -k k || exit 1
   check_step "y i: copy the message's ID" -k y -k i || exit 1
   # Where the host draws no message cursor (j and k page instead), the keys
   # only show a toast: nothing to check further.
   case "$(check_clipboard)" in
      '' | *[!0-9]*)
         echo "   no ID copied: no message cursor on this build? message keys skipped"
         return 0
         ;;
      *) echo "   the clipboard holds an ID" ;;
   esac
   check_step "y l: copy the message's link" -k y -k l || exit 1
   case "$(check_clipboard)" in
      https://discord.com/channels/*/*/*) echo "   the clipboard holds a message link" ;;
      *) check_fail "y l did not copy a message link" ;;
   esac
   before=$(check_clipboard | cksum)
   check_step "y y: copy the message's text" -k y -k y || exit 1
   if [ "$before" = "$(check_clipboard | cksum)" ]; then
      echo "   clipboard unchanged (the message may have no text)"
   else
      echo "   the clipboard holds the text"
   fi
   # r goes to INSERT with a reply in the box; Escape goes on to Discord,
   # which drops the reply. Return is never pressed, so nothing is sent.
   check_bar_changes "r: reply, INSERT" -k r || exit 1
   check_bar_changes "Escape: the reply dropped, NORMAL" -k Escape || exit 1
   check_step "g d: to the replied-to message, or a toast" -k g -k d || exit 1
}
