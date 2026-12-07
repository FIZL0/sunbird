# shellcheck shell=sh
# vimcord-check's steps for Discord's own panels and unread channels. Sourced
# by vimcord-check.sh.

check_panels_steps() {
   # Discord's own panels. ]u needs an unread channel, which the account may
   # not have, so it only says what it saw. Mute, deafen, disconnect and
   # mark-read change the account and are never sent here.
   check_title_note "]u: next unread channel" -k bracketright -k u || exit 1
   check_title_note "[u: back to the previous unread channel" -k bracketleft -k u || exit 1
   check_main_changes "Space i: the inbox opens" -k space -k i || exit 1
   check_main_changes "Escape closes the inbox" -k Escape || exit 1
   check_main_changes "Space p: the pins open" -k space -k p || exit 1
   check_main_changes "Escape closes the pins" -k Escape || exit 1
   # / opens search in INSERT; Escape goes to Discord too, as vimcord opened it.
   check_main_changes "/: search opens" -k slash || exit 1
   check_main_changes "Escape leaves search" -k Escape || exit 1
   # Discord's settings show the account's email and phone, so their
   # screenshots are deleted as soon as each step ends.
   check_private_step "Space comma: Discord settings open" -k space -k comma
   check_private_step "Escape closes Discord settings" -k Escape
   # Space backtick goes to the last server (or the DMs) and back again.
   check_title_changes "Space backtick: the last server" -k space -k grave || exit 1
   check_title_changes "Space backtick: back again" -k space -k grave || exit 1
   check_pane_steps
}

# The panes: 2 picks the channel list (the status bar names it), where j
# opens the next channel and k the one before, so the steps after start in
# the same channel; 3 goes back to messages. Tab steps to the members pane
# and Escape goes back from it.
check_pane_steps() {
   check_bar_changes "2: the status bar shows the channels pane" -k 2 || exit 1
   check_title_changes "j in the channels pane: the next channel" -k j || exit 1
   check_title_changes "k in the channels pane: back to the channel before" -k k || exit 1
   check_bar_changes "3: back to the messages pane" -k 3 || exit 1
   check_bar_changes "Tab: the members pane" -k Tab || exit 1
   check_bar_changes "Escape: back to the messages pane" -k Escape || exit 1
}

# check_main_changes for a step whose screen shows private account details:
# deletes the step's screenshot whether it passed or not, then exits on a
# failure as the other steps do.
check_private_step() {
   check_main_changes "$@"
   private_status=$?
   private_name=$(printf '%02d-%s' "$SHOT_N" "$1" | tr -c 'A-Za-z0-9-' '_')
   rm -f "$SHOT_DIR/$private_name.png"
   [ "$private_status" -eq 0 ] || exit 1
}
