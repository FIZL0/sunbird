# shellcheck shell=sh
# vimcord-check's steps for vimcord's ? keys page. Sourced by
# vimcord-check.sh.

check_keys_page_steps() {
   # Space waits for the next key, and the which-key box over the bottom right
   # of the message list lists them; Escape drops Space and hides the box.
   before_box=$(check_main)
   check_main_changes "Space: the which-key box shows" -k space || exit 1
   check_main_changes "Escape hides the which-key box" -k Escape || exit 1
   if [ "$before_box" = "$(check_main)" ]; then
      echo "   screen as before Space"
   else
      # New messages or a typing line can change the list meanwhile.
      echo "   screen not as before Space (the list may have moved)"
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
