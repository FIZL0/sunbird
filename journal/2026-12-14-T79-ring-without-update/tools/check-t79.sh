# shellcheck shell=sh
# T79 probe steps (sourced through a temporary line; the probe thread is never merged): does ring-row draw with no list
# update after the write, and does it draw on a second server's channel list.
# Run under R30's launcher.py with R30_AREA=t79, signed in (LIBDISCORD_DATA_DIR=~/.local/share/discord-phoenix);
# sourced through a temporary line in vimcord-check.sh. Needs B97's probe thread
# (../../2026-12-14-B97-ring-row-id-per-start/tools/probe.rs) pasted into ring_slot.rs and started in start().

# shellcheck source=../../2026-12-14-T46-channel-list-ring-slot/tools/check-t46.sh
. "$REPO/journal/2026-12-14-T46-channel-list-ring-slot/tools/check-t46.sh"

# No input at all after the write: reads at +0.3, +1.3, +5 and +10 s. Then Down with the pointer left where it was
# (top right, off the list): a key is the only update.
t79_no_update() {
   sleep 0.3
   r30_read "$1: +0.3 s"
   sleep 1
   r30_read "$1: +1.3 s"
   sleep 3.7
   r30_read "$1: +5 s"
   sleep 5
   r30_read "$1: +10 s"
   check_step "Down, no pointer move ($1)" -k Down || exit 1
   sleep 1
   r30_read "$1: Down, no pointer move"
   check_step "Up, no pointer move ($1)" -k Up || exit 1
   sleep 1
   r30_read "$1: Up, no pointer move"
}

# The open, below and 2-above keys of the channel list that 2 rings now, printed with tag $1.
t79_keys() {
   r30_read "$1: 2 (ring on the open channel)"
   open=$(b97_key)
   t46_key Down
   r30_read "$1: Down (the row below the open one)"
   below=$(b97_key)
   t46_key Up
   t46_key Up
   t46_key Up
   r30_read "$1: 2 Up from the open channel"
   up2=$(b97_key)
   echo "T79 $1 keys: open $open, below $below, 2 above $up2"
}

# The wait-only test (1), and the same after j (2), on the list that 2 rings now, keys from t79_keys.
t79_no_update_tests() {
   # (1) No update after the write: from 2 above, write the row below the open one, then only wait.
   b97_go "$below"
   t79_no_update "$1: wrote the row below ($below) from 2 above"
   # (2) The same after j: the pointer stays off the list the whole time.
   t46_key 2
   r30_read "$1: 2 again"
   check_title_changes "j: the next channel opens" -k j || exit 1
   sleep 1
   # B110: never press keys in a honeypot channel (one where any message sent gets the account banned).
   if check_honeypot_moved; then
      check_step "Escape" -k Escape || exit 1
      echo "T79 $1: j opened a honeypot channel; the test after j is skipped"
      return 0
   fi
   r30_read "$1: after j"
   t46_key Up
   t46_key Up
   r30_read "$1: 2 Up after j"
   b97_go "$below"
   t79_no_update "$1: after j, wrote the row below the first open one ($below)"
}

# Runs 1 and 2 of T79 missed chain A on every read of the first server's list, so this walks six servers with
# Ctrl+Alt+Down (Discord's next server), says hit or miss on each, runs the wait-only tests on the first that hits
# and the pointer test (T46's) on the others. With no server hit, the wait-only tests run on the DM list.
check_t79_steps() {
   check_pointer move $((CHECK_W - 2)) 2 wait 300 >/dev/null 2>&1
   done_wait=0
   for s in 1 2 3 4 5 6; do
      check_step "Escape" -k Escape || exit 1
      check_step "Ctrl+Alt+Down (server $s)" -M ctrl -M alt -k Down -m alt -m ctrl || exit 1
      check_step "2: server $s's channel list" -k 2 || exit 1
      sleep 1
      if check_honeypot_moved; then
         echo "T79 server $s: SKIPPED (honeypot channel open)"
         continue
      fi
      below=""
      t79_keys "server $s" || true
      if [ -z "$below" ] || [ "$below" = 0 ]; then
         echo "T79 server $s: MISS (no key read)"
         continue
      fi
      echo "T79 server $s: HIT"
      if [ "$done_wait" = 0 ]; then
         t79_no_update_tests "server $s"
         done_wait=1
      else
         b97_go "$below"
         t46_after_write "server $s: wrote the row below ($below) from 2 above"
         t46_key Down
         r30_read "server $s: Down after that write"
      fi
   done
   if [ "$done_wait" = 0 ]; then
      echo "T79: no server hit; the wait-only tests run on the DM list"
      check_step "Escape" -k Escape || exit 1
      check_bar_changes "1: the servers pane" -k 1 || exit 1
      check_step "Return: the DMs open" -k Return || exit 1
      check_step "2: the DM list" -k 2 || exit 1
      sleep 1
      below=""
      t79_keys "DM list" || true
      [ -n "$below" ] && [ "$below" != 0 ] && t79_no_update_tests "DM list"
   fi
   check_step "Escape" -k Escape || exit 1
}
