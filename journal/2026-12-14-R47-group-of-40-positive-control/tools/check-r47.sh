# shellcheck shell=sh
# R47 probe (sourced through a temporary line in vimcord-check.sh, reverted afterwards): positive control for R26's group-of-40 write.
# Run: R30_AREA=r47 python3 journal/2026-12-10-R30-ring-row-miss/tools/launcher.py <work dir> <repo>, signed in.
R30_TOOLS="$REPO/journal/2026-12-10-R30-ring-row-miss/tools"
R47_TOOLS="$REPO/journal/2026-12-14-R47-group-of-40-positive-control/tools"

r47_ring() {
   grim -o HEADLESS-1 "$CHECK_DIR/r47.png" 2>/dev/null
   python3 "$R30_TOOLS/ring.py" "$CHECK_DIR/r47.png" 2>/dev/null
}

r47_slot() {
   json=$(python3 "$R30_TOOLS/ctl.py" chain)
   echo "R47 chain: $(printf '%s' "$json" | jq -c '{pages,hdr,x0,array_len,entries_reaching_z,slot_addr}' | cut -c1-300)"
   [ "$(printf '%s' "$json" | jq -r '.pages|length')" = 1 ] || echo "R47 miss: $(printf '%s' "$json" | jq -c '.entries' | cut -c1-600)"
   R47_SLOT=$(printf '%s' "$json" | jq -r '.slot_addr // ""')
   R47_VAL=$(printf '%s' "$json" | jq -r '.slot_value // "none"')
}

r47_key() {
   check_step "$1" -k "$1" || exit 1
   sleep 1
}

# $1 label, $2.. the grp.py write arguments after "new": writes, Down, Up, reports slot value and ring; restores; back to p1.
r47_test() {
   label=$1; shift
   r47_slot
   echo "R47 [$label] before: slot=$R47_VAL ring=$(r47_ring)"
   python3 "$R47_TOOLS/grp.py" write "$R30_DIR" new "$@"
   r47_key Down
   r47_key Up
   r47_slot
   echo "R47 [$label] after Down,Up: slot=$R47_VAL ring=$(r47_ring)"
   python3 "$R47_TOOLS/grp.py" write "$R30_DIR" old "$@"
   # Back to p1 from any state: 2 rings the open row again, Down steps to p1.
   for _try in 1 2 3 4; do
      y=$(r47_ring | sed 's/.*\[(\([0-9]*\),.*/\1/')
      [ "$y" = "$R47_Y1" ] && break
      if [ -n "$y" ] && [ "$y" -gt "$R47_Y1" ]; then r47_key Up; else r47_key Down; fi
      r47_slot
      echo "R47 [$label] reset try $_try: slot=$R47_VAL ringy=$(r47_ring | sed 's/.*\[(\([0-9]*\),.*/\1/')"
   done
   echo "R47 [$label] restored: slot=$R47_VAL ring=$(r47_ring)"
}

check_r47_steps() {
   check_step "Escape" -k Escape || exit 1
   check_step "Ctrl+Alt+Down" -M ctrl -M alt -k Down -m alt -m ctrl || exit 1
   check_step "Ctrl+Alt+Down" -M ctrl -M alt -k Down -m alt -m ctrl || exit 1
   check_bar_changes "2: the channel list" -k 2 || exit 1
   sleep 2
   r47_key Down
   r47_slot; R47_P1=$R47_VAL; R47_Y1=$(r47_ring | sed 's/.*\[(\([0-9]*\),.*/\1/'); echo "R47 p1 slot=$R47_SLOT val=$R47_P1 ring=$(r47_ring)"
   echo "R47 snap p1: $(python3 "$R30_TOOLS/ctl.py" snap p1)"
   r47_key Down
   r47_slot; R47_P2=$R47_VAL; echo "R47 p2 slot=$R47_SLOT val=$R47_P2 ring=$(r47_ring)"
   echo "R47 snap p2: $(python3 "$R30_TOOLS/ctl.py" snap p2)"
   r47_key Up
   r47_slot; echo "R47 back at p1: val=$R47_VAL ring=$(r47_ring)"
   python3 "$R47_TOOLS/grp.py" pick "$R30_DIR" "${R47_SLOT#0x}" 40 || exit 1
   # Control 1: the slot alone. Control 2: group of 40 holding the slot. Control 3: 39 words without the slot.
   r47_test slot-alone only_slot "${R47_SLOT#0x}"
   r47_test group40 all
   r47_test group39-no-slot skip_slot "${R47_SLOT#0x}"
   check_step "Escape" -k Escape || exit 1
}
