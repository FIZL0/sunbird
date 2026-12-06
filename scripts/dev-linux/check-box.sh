# shellcheck shell=sh
# vimcord-check's steps for the message box and the modes (NORMAL, INSERT).
# Sourced by vimcord-check.sh.

check_box_steps() {
   # The message box has focus now, as it has by default. With text in it,
   # NORMAL's keys must leave it alone: k must not open the last message to
   # edit, gg and G must not move the cursor, so x lands after abc. Look at
   # the screenshots: the status bar shows the mode, the box reads abcx.
   # Nothing is sent: no Return, and the box is emptied after.
   check_step "i abc Escape in the message box" -k i -k a -k b -k c -s 300 -k Escape || exit 1
   check_step "gg with text in the message box" -k g -k g || exit 1
   check_step "G with text in the message box" -M shift -k g -m shift || exit 1
   check_step "k with text in the message box" -k k || exit 1
   check_step "j with text in the message box" -k j || exit 1
   check_bar_changes "i: the status bar shows INSERT" -k i || exit 1
   check_bar_changes "x Escape: the box reads abcx, the bar NORMAL" -k x -s 300 -k Escape || exit 1
   check_bar_changes "g: the status bar shows g pending" -k g || exit 1
   check_bar_changes "j clears the pending g" -k j || exit 1
   check_step "empty the message box" -k i -M ctrl -k a -m ctrl -k BackSpace -s 300 -k Escape || exit 1
   # NORMAL holds every printable key, bound or not, so none of them types
   # into the empty message box: the screen stays as it was. INSERT still
   # types, and the box is emptied again after.
   check_screen_same "xyz123; X ! in NORMAL: the box stays empty" -k x -k y -k z -k 1 -k 2 -k 3 \
      -k semicolon -M shift -k x -k 1 -m shift || exit 1
   check_screen_changes "i def: INSERT still types" -k i -k d -k e -k f || exit 1
   check_step "empty the message box again" -M ctrl -k a -m ctrl -k BackSpace -s 300 -k Escape || exit 1
   # Escape after i only comes back to NORMAL: Discord's own Escape would
   # jump the scrolled-up message list back to the newest message.
   check_step "k: scroll the messages up a page" -k k || exit 1
   check_screen_same "i Escape after k: the message list stays put" -k i -s 300 -k Escape || exit 1
   check_step "j: back down a page" -k j || exit 1
}
