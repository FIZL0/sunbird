# shellcheck shell=sh
# B124 probe (never merged): heap snapshots with the DM list's ring on three rows, then a hold for peeks and pokes.
# Sourced through a temporary line in vimcord-check.sh; run as R30_AREA=b124 under R30's launcher.py.

B124_TOOLS="$REPO/journal/2026-12-10-R30-ring-row-miss/tools"

b124_snap() {
   [ "${B124_SNAP:-1}" = 0 ] && return 0
   echo "B124 snap $1: $(python3 "$B124_TOOLS/ctl.py" snap "$1")"
}

check_b124_steps() {
   check_step "Escape" -k Escape || exit 1
   check_bar_changes "1: the servers pane" -k 1 || exit 1
   check_step "Return: the DMs open" -k Return || exit 1
   check_step "2: the DM list" -k 2 || exit 1
   sleep 1
   b124_snap p0
   check_step "Down" -k Down || exit 1
   sleep 1
   b124_snap p1
   check_step "Down" -k Down || exit 1
   sleep 1
   b124_snap p2
   check_step "Up" -k Up || exit 1
   sleep 1
   b124_snap p1b
   echo "B124 holding: delete $R30_DIR/b124-hold to go on"
   touch "$R30_DIR/b124-hold"
   n=0
   while [ -e "$R30_DIR/b124-hold" ] && [ "$n" -lt "${B124_HOLD:-1500}" ]; do
      sleep 1
      n=$((n + 1))
   done
   echo "B124 hold ended after $n s"
   check_step "Escape" -k Escape || exit 1
}
