# shellcheck shell=sh
# vimcord-check's steps for vimcord's ? keys page. Sourced by
# vimcord-check.sh.

# A checksum of the window's bottom right above the status bar, where the
# which-key box shows. It lies right of check_main's area, over the member
# list when that is open, whose ticking timers can only make a step pass.
check_corner() {
   grim -g "$((CHECK_W - 300)),$((CHECK_H - 300)) 300x280" - 2>/dev/null | cksum | cut -d ' ' -f 1
}

check_corner_changes() {
   what="$1"
   shift
   before=$(check_corner)
   check_step "$what" "$@" || return 1
   if [ "$before" = "$(check_corner)" ]; then
      check_fail "'$what' left the window's bottom right as it was"
   else
      echo "   bottom right changed"
   fi
}

check_keys_page_steps() {
   # Space waits for the next key, and the which-key box at the bottom right
   # lists them; Escape drops Space and hides the box.
   before_box=$(check_corner)
   check_corner_changes "Space: the which-key box shows" -k space || exit 1
   check_corner_changes "Escape hides the which-key box" -k Escape || exit 1
   if [ "$before_box" = "$(check_corner)" ]; then
      echo "   bottom right as before Space"
   else
      # The member list's timers or a new message can change it meanwhile.
      echo "   bottom right not as before Space (the member list may have ticked)"
   fi
   check_main_changes "?: the vimcord keys page opens" -M shift -k slash -m shift || exit 1
   # vimcord holds Escape while its page is open and closes the page itself:
   # after the steps before these, Discord took a passed-on Escape for
   # something else and left the page open (task B17).
   check_main_changes "Escape closes the keys page" -k Escape || exit 1
   # Again, so letting go of Escape and holding it once more both work.
   check_main_changes "? again: the keys page opens" -M shift -k slash -m shift || exit 1
   check_main_changes "Escape closes the keys page again" -k Escape || exit 1
}
