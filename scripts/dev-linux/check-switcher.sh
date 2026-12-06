# shellcheck shell=sh
# vimcord-check's steps for the quick switcher. Sourced by vimcord-check.sh.

check_switcher_steps() {
   check_screen_changes "Space Space" -k space -k space || exit 1
   check_screen_changes "Escape" -k Escape || exit 1
   # The text goes into the quick switcher's search, never a message box.
   check_step "Ctrl+K, i hello Escape" -M ctrl -k k -m ctrl -s 800 \
      -k i -k h -k e -k l -k l -k o -s 300 -k Escape || exit 1
   # The Escape above only emptied the quick switcher's search; this one
   # closes it.
   check_step "Escape closes the quick switcher" -k Escape || exit 1
   # Back in NORMAL, k scrolls and types nothing. Not j: the channel opens at
   # its newest message, where Page Down has nowhere to go.
   check_screen_changes "k after Escape" -k k -k k -k k || exit 1
}
