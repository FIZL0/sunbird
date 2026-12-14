# shellcheck shell=sh
# B97 probe (never merged): the DM list's ring moved with ring-row, from Friends.
# Run under R30's launcher.py with R30_AREA=b97; sourced through a temporary line in vimcord-check.sh.
# Needs the temporary b97_probe thread (tools/probe.rs: paste into ring_slot.rs and call it at the top of
# runtime-desktop's start()). It reads $R30_DIR/b97-go: "read" writes ringed_row()'s key to
# $R30_DIR/b97-key; a number calls ring_row(<number>). Run 3 used an earlier probe on main's ring_row(u32).
# B97_MODE=id (run 3, main's code): writes the bare row id read from the slot, as T41 did.
# B97_MODE=key (run 5, the fix): writes the row key ringed_row read in this start.

# shellcheck source=../../2026-12-10-R30-ring-row-miss/tools/check-r30ring.sh
. "$REPO/journal/2026-12-10-R30-ring-row-miss/tools/check-r30ring.sh"

b97_slot() {
   v=$(python3 "$R30_TOOLS/ctl.py" chain | jq -r '.slot_value // empty')
   [ -n "$v" ] && printf '%d' "$v"
}

b97_go() {
   rm -f "$R30_DIR/b97-key"
   echo "$1" >"$R30_DIR/b97-go"
   n=0
   while [ -e "$R30_DIR/b97-go" ] && [ "$n" -lt 40 ]; do
      sleep 0.1
      n=$((n + 1))
   done
   echo "B97 asked $1, go file gone after $n x 0.1 s"
}

# The ringed row's key, through the runtime's ringed_row.
b97_key() {
   b97_go read >/dev/null
   cat "$R30_DIR/b97-key" 2>/dev/null
}

# Where chain A stands at each state, before the writes (runs 1 and 2 missed at the top with Friends
# open when the first read came after g g).
b97_states() {
   r30_read "start (after 2)"
   check_walk_step "G (states)" -M shift -k g -m shift || exit 1
   sleep 1
   r30_read "states: after G"
   check_step "Return on the last DM" -k Return || exit 1
   sleep 1
   check_step "2 (states)" -k 2 || exit 1
   sleep 1
   r30_read "states: last DM open, 2"
}

b97_after_write() {
   sleep 0.3
   r30_read "$1: +0.3 s"
   sleep 1
   r30_read "$1: +1.3 s"
   check_pointer move "$CHECK_DM_LIST_X" "$CHECK_DM_LIST_Y" wait 800 >/dev/null 2>&1
   r30_read "$1: pointer over the list"
   check_pointer move $((CHECK_W - 2)) 2 wait 500 >/dev/null 2>&1
   r30_read "$1: pointer away"
   check_step "Down after ($1)" -k Down || exit 1
   sleep 1
   r30_read "$1: after Down"
}

# What the run writes for the row ringed now.
b97_target() {
   if [ "${B97_MODE:-key}" = id ]; then b97_slot; else b97_key; fi
}

check_b97_steps() {
   check_bar_changes "1: the servers pane" -k 1 || exit 1
   check_step "Return: the DMs open" -k Return || exit 1
   check_bar_changes "2: the DM list" -k 2 || exit 1
   b97_states
   check_walk_step "g g" -k g -k g || exit 1
   sleep 1
   r30_read "top (Friends)"
   friends=$(b97_target)
   check_step "Down" -k Down || exit 1
   sleep 1
   r30_read "Down 1 (Message Requests)"
   requests=$(b97_target)
   check_step "Down" -k Down || exit 1
   sleep 1
   r30_read "Down 2"
   check_step "Down" -k Down || exit 1
   sleep 1
   r30_read "Down 3 (Shop?)"
   shop=$(b97_target)
   echo "B97 mode ${B97_MODE:-key}, this start: Friends $friends, Message Requests $requests, row 4 $shop"
   [ -n "$requests" ] && [ -n "$shop" ] || { echo "B97 FAIL: nothing read"; exit 1; }
   check_walk_step "g g (back to Friends)" -k g -k g || exit 1
   sleep 1
   r30_read "back on Friends"
   b97_go "$requests"
   b97_after_write "wrote Message Requests' $requests from Friends"
   check_walk_step "g g (Friends again)" -k g -k g || exit 1
   sleep 1
   r30_read "Friends again"
   b97_go "$shop"
   b97_after_write "wrote row 4's $shop from Friends"
}
