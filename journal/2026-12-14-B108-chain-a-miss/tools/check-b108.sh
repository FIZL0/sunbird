# shellcheck shell=sh
# B108 probe steps (sourced through a temporary line in vimcord-check.sh; never merged): where chain A stands on the
# DM list, two heap snapshots with the ring on two rows (to find the ring page by the slot that changed), then a hold
# for reads from outside while Discord still runs.
# Run under R30's launcher.py with R30_AREA=b108, signed in, with B97's probe thread
# (../../2026-12-14-B97-ring-row-id-per-start/tools/probe.rs) pasted into ring_slot.rs and started in start().
# B108_SNAP=0 skips the snapshots; B108_HOLD is the hold's limit in seconds (default 900): the hold ends early when
# $R30_DIR/b108-hold is deleted.

# shellcheck source=../../2026-12-14-B97-ring-row-id-per-start/tools/check-b97.sh
. "$REPO/journal/2026-12-14-B97-ring-row-id-per-start/tools/check-b97.sh"

b108_snap() {
   [ "${B108_SNAP:-1}" = 0 ] && return 0
   echo "B108 snap $1: $(python3 "$R30_TOOLS/ctl.py" snap "$1")"
}

check_b108_steps() {
   check_step "Escape" -k Escape || exit 1
   check_bar_changes "1: the servers pane" -k 1 || exit 1
   check_step "Return: the DMs open" -k Return || exit 1
   check_step "2: the DM list" -k 2 || exit 1
   sleep 1
   r30_read "DM list: 2"
   echo "B108 DM list key p0: $(b97_key)"
   b108_snap p0
   check_step "Down" -k Down || exit 1
   sleep 1
   r30_read "DM list: Down"
   echo "B108 DM list key p1: $(b97_key)"
   b108_snap p1
   check_step "Down" -k Down || exit 1
   sleep 1
   r30_read "DM list: Down 2"
   echo "B108 DM list key p2: $(b97_key)"
   b108_snap p2
   echo "B108 holding: delete $R30_DIR/b108-hold to go on"
   touch "$R30_DIR/b108-hold"
   n=0
   while [ -e "$R30_DIR/b108-hold" ] && [ "$n" -lt "${B108_HOLD:-900}" ]; do
      sleep 1
      n=$((n + 1))
   done
   echo "B108 hold ended after $n s"
   check_step "Escape" -k Escape || exit 1
}

# Walks servers (Ctrl+Alt+Down) until ringed_row reads no key, then takes snapshots with the ring on three rows and
# holds, so the slot can be found where it moved to (B108 start t79-2: the kept page and the scan both missed from
# the third server on).
check_b108miss_steps() {
   check_pointer move $((CHECK_W - 2)) 2 wait 300 >/dev/null 2>&1
   for s in 1 2 3 4 5 6 7 8 9 10 11 12; do
      check_step "Escape" -k Escape || exit 1
      check_step "Ctrl+Alt+Down (server $s)" -M ctrl -M alt -k Down -m alt -m ctrl || exit 1
      check_step "2: server $s's channel list" -k 2 || exit 1
      sleep 1
      key=$(b97_key)
      echo "B108 server $s key: $key"
      [ -n "$key" ] && [ "$key" != 0 ] && continue
      echo "B108 server $s: no key read"
      b108_hold_here
      break
   done
   check_step "Escape" -k Escape || exit 1
}

# Snapshots with the ring on the row it is on and the two below, then the hold.
b108_hold_here() {
   b108_snap p0
   check_step "Down" -k Down || exit 1
   sleep 1
   b108_snap p1
   check_step "Down" -k Down || exit 1
   sleep 1
   b108_snap p2
   echo "B108 holding: delete $R30_DIR/b108-hold to go on"
   touch "$R30_DIR/b108-hold"
   n=0
   while [ -e "$R30_DIR/b108-hold" ] && [ "$n" -lt "${B108_HOLD:-900}" ]; do
      sleep 1
      n=$((n + 1))
   done
   echo "B108 hold ended after $n s"
}

# T79's steps (its check-t79.sh, sourced too), with the hold at the first server whose keys do not read: B108 start
# t79-2 read no key from its third server on, after the writes and j on the first two.
check_b108t79_steps() {
   check_pointer move $((CHECK_W - 2)) 2 wait 300 >/dev/null 2>&1
   done_wait=0
   for s in 1 2 3 4 5 6; do
      check_step "Escape" -k Escape || exit 1
      check_step "Ctrl+Alt+Down (server $s)" -M ctrl -M alt -k Down -m alt -m ctrl || exit 1
      check_step "2: server $s's channel list" -k 2 || exit 1
      sleep 1
      below=""
      t79_keys "server $s" || true
      if [ -z "$below" ] || [ "$below" = 0 ]; then
         echo "T79 server $s: MISS (no key read)"
         b108_hold_here
         break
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
   check_step "Escape" -k Escape || exit 1
}
