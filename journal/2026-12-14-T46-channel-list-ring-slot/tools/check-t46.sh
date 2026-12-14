# shellcheck shell=sh
# T46 probe steps (only the source line and the probe thread were never merged): ring-row on a server's channel list, and the newly opened row's key after j.
# Run under R30's launcher.py with R30_AREA=t46, signed in (LIBDISCORD_DATA_DIR=~/.local/share/discord-phoenix);
# sourced through a temporary line in vimcord-check.sh. Needs B97's probe thread
# (../../2026-12-14-B97-ring-row-id-per-start/tools/probe.rs) pasted into ring_slot.rs and started in start().

# shellcheck source=../../2026-12-14-B97-ring-row-id-per-start/tools/check-b97.sh
. "$REPO/journal/2026-12-14-B97-ring-row-id-per-start/tools/check-b97.sh"

t46_key() {
   check_step "$1" -k "$1" || exit 1
   sleep 1
}

# Reads the ring at +0.3 s and +1.3 s after a write, then after a pointer move over the list and away.
t46_after_write() {
   sleep 0.3
   r30_read "$1: +0.3 s"
   sleep 1
   r30_read "$1: +1.3 s"
   check_pointer move "$CHECK_DM_LIST_X" "$CHECK_DM_LIST_Y" wait 800 >/dev/null 2>&1
   r30_read "$1: pointer over the list"
   check_pointer move $((CHECK_W - 2)) 2 wait 500 >/dev/null 2>&1
   r30_read "$1: pointer away"
}

check_t46_steps() {
   check_step "Escape" -k Escape || exit 1
   check_step "Ctrl+Alt+Down" -M ctrl -M alt -k Down -m alt -m ctrl || exit 1
   check_step "Ctrl+Alt+Down" -M ctrl -M alt -k Down -m alt -m ctrl || exit 1
   check_bar_changes "2: the channel list" -k 2 || exit 1
   sleep 1
   r30_read "chan: 2 (ring on the open channel)"
   open=$(b97_key)
   t46_key Down
   r30_read "chan: Down (the row below the open one)"
   below=$(b97_key)
   t46_key Up
   t46_key Up
   t46_key Up
   r30_read "chan: 2 Up from the open channel"
   up2=$(b97_key)
   echo "T46 keys: open $open, below $below, 2 above $up2"
   [ -n "$below" ] && [ "$below" != 0 ] || { echo "T46 FAIL: no key read"; exit 1; }
   # (1) The write on the channel list, ring 2 above the open row: write the row below the open one.
   b97_go "$below"
   t46_after_write "wrote the row below ($below) from 2 above"
   t46_key Down
   r30_read "Down after that write"
   # (2) j opens the next channel (the row below the open one); then write its key.
   t46_key 2
   r30_read "2 again"
   check_title_changes "j: the next channel opens" -k j || exit 1
   sleep 1
   r30_read "after j"
   b97_go "$below"
   t46_after_write "after j, wrote the newly opened row ($below)"
   t46_key Down
   r30_read "Down after the write after j"
   check_step "Escape" -k Escape || exit 1
}
