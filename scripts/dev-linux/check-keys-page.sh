# shellcheck shell=sh
# vimcord-check's steps for vimcord's ? keys page. Sourced by
# vimcord-check.sh.

# A checksum of the window's bottom right above the status bar, where the
# which-key box shows. It lies right of check_main's area, over the member
# list when that is open, whose ticking timers can only make a step pass.
check_corner() {
   grim -g "$((CHECK_W - 300)),$((CHECK_H - 300)) 300x280" - 2>/dev/null | cksum | cut -d ' ' -f 1
}

# A checksum of a patch above the status bar about 1000 px left of the
# window's right edge: the box with every binding reaches it, a prefix box
# does not.
check_far_left() {
   grim -g "$((CHECK_W - 1100)),$((CHECK_H - 200)) 100x150" - 2>/dev/null | cksum | cut -d ' ' -f 1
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
   # Down drops Space too and hides the box: vimcord holds Enter, Tab and
   # the arrows while a prefix waits, so Discord never scrolls the list.
   check_corner_changes "Space again: the which-key box shows" -k space || exit 1
   list=$(check_list)
   check_corner_changes "Down hides the which-key box" -k Down || exit 1
   if [ "$list" = "$(check_list)" ]; then
      echo "   message list did not move"
   elif check_list_still "after Down"; then
      check_fail "Down with Space waiting reached Discord: the message list moved"
   else
      echo "   message list animates by itself: cannot tell whether Down moved it"
   fi
   # ? opens the which-key box with every binding, grouped by prefix in
   # columns, at the bottom right. vimcord holds Escape while it is open and
   # closes it itself: after the steps before these, Discord took a
   # passed-on Escape for something else (task B17).
   far_left=$(check_far_left)
   check_corner_changes "?: the which-key box with every binding shows" \
      -M shift -k slash -m shift || exit 1
   check_all_keys_box_shown "?" || exit 1
   # Every binding takes about six columns, far wider than any prefix box.
   if [ "$far_left" = "$(check_far_left)" ]; then
      check_fail "'?' left the window ~1000 px from its right edge as it was: not every binding shows"
   else
      echo "   the box reaches ~1000 px from the right edge (every column)"
   fi
   # A prefix typed while the box is open adds no prefix box beside it: a
   # second part would be drawn in the same right-anchored box and move its
   # columns. g g then finishes it (the oldest message), the box still open.
   # A patch inside the box only, so the member list's timers cannot change it.
   before=$(grim -g "$((CHECK_W - 250)),$((CHECK_H - 200)) 200x150" - 2>/dev/null | cksum)
   check_step "g with the ? box open: no prefix box beside it" -k g || exit 1
   if [ "$before" = "$(grim -g "$((CHECK_W - 250)),$((CHECK_H - 200)) 200x150" - 2>/dev/null | cksum)" ]; then
      echo "   bottom right as it was"
   else
      check_fail "g with the ? box open changed the window's bottom right"
   fi
   check_step "g again: the oldest message, the ? box stays" -k g || exit 1
   check_corner_changes "Escape hides the box ? opened" -k Escape || exit 1
   # Again, so letting go of Escape and holding it once more both work, and
   # ? a second time closes the box too.
   check_corner_changes "? again: the box shows" -M shift -k slash -m shift || exit 1
   check_all_keys_box_shown "? again" || exit 1
   check_corner_changes "? once more hides the box" -M shift -k slash -m shift || exit 1
}

# Fails when vimcord fell back to the keys page for ?, which it does only
# where the host refused the which-key box (it says so in the log).
check_all_keys_box_shown() {
   if grep -n 'no which-key box for ?' "$LOG" >/dev/null 2>&1; then
      check_fail "'$1' opened the keys page: the host refused the which-key box"
      return 1
   fi
   echo "   the which-key box, not the keys page"
}
