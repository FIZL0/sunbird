# shellcheck shell=sh
# T137 probe (never merged into the check): the write control in a server's channel list on Discord 2.0.101652.
# Sourced through a temporary line in vimcord-check.sh; run as R30_AREA=t137 under R30's launcher.py. Needs B97's
# probe thread (its tools/probe.rs in ring_slot.rs, started in lib.rs's start). Only the ring is moved: no Return,
# j or k in the list, so no channel is opened or joined there.

# shellcheck source=../../2026-12-14-B97-ring-row-id-per-start/tools/check-b97.sh
. "$REPO/journal/2026-12-14-B97-ring-row-id-per-start/tools/check-b97.sh"
T137_TOOLS="$REPO/journal/2026-12-21-T137-channel-list-write-control/tools"

# Prints the slot (T137_KEY is set to its key) and the ring's pixel rows, tagged $1.
t137_read() {
   t137_slot=$(python3 "$T137_TOOLS/slot.py" read)
   T137_KEY=${t137_slot%% *}
   grim -o HEADLESS-1 "$R30_DIR/ring.png"
   echo "T137 [$1] $t137_slot ring=$(python3 "$R30_TOOLS/ring.py" "$R30_DIR/ring.png")"
}

t137_key() {
   check_step "$1" -k "$1" || exit 1
   t137_read "after $1"
}

# From the row the ring is on, writes key $2 by way $1 (mem or api), then presses $3.
t137_write() {
   if [ "$1" = mem ]; then
      python3 "$T137_TOOLS/slot.py" write "$2" >/dev/null
   else
      b97_go "$2"
   fi
   sleep 1
   t137_read "wrote $2 by $1, +1 s"
   t137_key "$3"
}

check_t137_steps() {
   check_step "Escape" -k Escape || exit 1
   check_title_changes "Ctrl+Alt+Down" -M ctrl -M alt -k Down -m alt -m ctrl || exit 1
   check_title_changes "Ctrl+Alt+Down" -M ctrl -M alt -k Down -m alt -m ctrl || exit 1
   check_bar_changes "2: the channel list" -k 2 || exit 1
   t137_read "row 0"
   check_snap "t137-start"
   # Five rows on, each with its key: row0 .. row5.
   row0=$T137_KEY
   t137_key Down; row1=$T137_KEY
   t137_key Down; row2=$T137_KEY
   t137_key Down; row3=$T137_KEY
   t137_key Down; row4=$T137_KEY
   t137_key Down; row5=$T137_KEY
   echo "T137 rows: $row0 $row1 $row2 $row3 $row4 $row5; ringed_row says $(b97_key)"
   # From row 5, each write names a row at least two away: Up must land on the row above the written one.
   t137_write mem "$row2" Up
   t137_expect "mem, Up" "$row1" "$T137_KEY"
   t137_write mem "$row4" Down
   t137_expect "mem, Down" "$row5" "$T137_KEY"
   t137_write api "$row2" Up
   t137_expect "ring_row, Up" "$row1" "$T137_KEY"
   t137_write api "$row4" Down
   t137_expect "ring_row, Down" "$row5" "$T137_KEY"
   # The write drawn by a pointer move over the list, with no key.
   b97_go "$row2"
   check_pointer move "$CHECK_DM_LIST_X" "$CHECK_DM_LIST_Y" wait 800 >/dev/null 2>&1
   check_pointer move $((CHECK_W - 2)) 2 wait 500 >/dev/null 2>&1
   t137_read "wrote row 2 by ring_row, pointer over the list and away"
   check_snap "t137-end"
}

t137_expect() {
   if [ "$2" = "$3" ]; then
      echo "T137 PASS $1: stepped from the written row"
   else
      echo "T137 MISS $1: expected $2, got $3"
      check_fail "T137 $1"
   fi
}
