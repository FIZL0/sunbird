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
}
