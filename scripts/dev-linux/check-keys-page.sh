# shellcheck shell=sh
# vimcord-check's steps for vimcord's ? keys page. Sourced by
# vimcord-check.sh.

check_keys_page_steps() {
   check_main_changes "?: the vimcord keys page opens" -M shift -k slash -m shift || exit 1
   check_main_changes "Escape closes the keys page" -k Escape || exit 1
}
