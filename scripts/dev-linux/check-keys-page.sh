# shellcheck shell=sh
# vimcord-check's steps for vimcord's ? keys page. Sourced by
# vimcord-check.sh.

check_keys_page_steps() {
   check_main_changes "?: the vimcord keys page opens" -M shift -k slash -m shift || exit 1
   # vimcord holds Escape while its page is open and closes the page itself:
   # after the steps before these, Discord took a passed-on Escape for
   # something else and left the page open (task B17).
   check_main_changes "Escape closes the keys page" -k Escape || exit 1
   # Again, so letting go of Escape and holding it once more both work.
   check_main_changes "? again: the keys page opens" -M shift -k slash -m shift || exit 1
   check_main_changes "Escape closes the keys page again" -k Escape || exit 1
}
