# shellcheck shell=sh
# vimcord-check's steps for the quick switcher. Sourced by vimcord-check.sh.

# A checksum of the status bar's mode block, at its left end: NORMAL and
# INSERT differ in label and fill.
check_mode_block() {
   grim -g "0,$((CHECK_H - 20)) 110x20" - 2>/dev/null | cksum | cut -d ' ' -f 1
}

# Fails, and returns 1, when the mode block differs from $1, the one taken in
# NORMAL.
check_mode_normal() {
   if [ "$(check_mode_block)" = "$1" ]; then
      echo "   status bar at NORMAL"
   else
      check_fail "'$2' left the status bar out of NORMAL"
      return 1
   fi
}

# Fails when the keys leave the screen left of the member list as it was,
# blinking caret or not: no checksum after them matches one from before.
check_main_differs() {
   what="$1"
   shift
   before=$(check_shots)
   check_step "$what" "$@" || return 1
   if check_shots_meet "$before" "$(check_shots)"; then
      check_fail "'$what' changed nothing on screen"
   else
      echo "   screen changed"
   fi
}

check_switcher_steps() {
   check_screen_changes "Space Space" -k space -k space || exit 1
   check_screen_changes "Escape" -k Escape || exit 1
   # Discord's own Ctrl+K enters INSERT as Space Space does, so the letters
   # go into the quick switcher's search. They are keys vimcord does nothing
   # with in NORMAL, so on a vimcord that stayed in NORMAL they change nothing.
   check_step "Ctrl+K" -M ctrl -k k -m ctrl || exit 1
   check_main_differs "how after Ctrl+K" -k h -k o -k w || exit 1
   # The quick switcher came from a key: Escape goes on to Discord, which
   # empties its search, and vimcord comes back to NORMAL. The next Escape, in
   # NORMAL, reaches Discord and closes the quick switcher.
   check_step "Escape empties the quick switcher's search" -k Escape || exit 1
   check_step "Escape closes the quick switcher" -k Escape || exit 1
   # Back in NORMAL, k scrolls and types nothing. Not j: the channel opens at
   # its newest message, where Page Down has nowhere to go.
   check_screen_changes "k after Escape" -k k -k k -k k || exit 1
   # Return picks a channel in the quick switcher and comes back to NORMAL.
   # Twice, so it goes to the most recent channel and back to this one.
   normal=$(check_mode_block)
   check_step "Space Space Return" -k space -k space -s 800 -k Return || exit 1
   check_mode_normal "$normal" "Space Space Return" || exit 1
   check_step "Space Space Return again" -k space -k space -s 800 -k Return || exit 1
   check_mode_normal "$normal" "Space Space Return again" || exit 1
}
