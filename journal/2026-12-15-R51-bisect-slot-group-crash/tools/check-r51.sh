# shellcheck shell=sh
# R51 probe (sourced through a temporary line in vimcord-check.sh, reverted afterwards): writes the channel list ring slot
# together with subsets of its group of 40 (R26's small-word set), Down, Up, reads the slot's value as the witness.
# Run: R30_AREA=r51 R51_PLAN="0:20 20:39" python3 journal/2026-12-10-R30-ring-row-miss/tools/launcher.py <work dir> <repo>
R30_TOOLS="$REPO/journal/2026-12-10-R30-ring-row-miss/tools"
R51_TOOLS="$REPO/journal/2026-12-15-R51-bisect-slot-group-crash/tools"

r51_ring() {
   grim -o HEADLESS-1 "$CHECK_DIR/r51.png" 2>/dev/null
   python3 "$R30_TOOLS/ring.py" "$CHECK_DIR/r51.png" 2>/dev/null
}

r51_y() { r51_ring | sed 's/.*\[(\([0-9]*\),.*/\1/'; }

r51_key() {
   check_step "$1" -k "$1" || exit 1
   sleep 1
}

r51_chain() {
   json=$(python3 "$R30_TOOLS/ctl.py" chain)
   R51_PAGES=$(printf '%s' "$json" | jq -r '.pages|length')
   R51_SLOT=$(printf '%s' "$json" | jq -r '.slot_addr // ""')
   R51_VAL=$(printf '%s' "$json" | jq -r '.slot_value // "none"')
}

r51_at() {
   r51_chain
   echo "R51 [$1] pages=$R51_PAGES slot=$R51_SLOT val=$R51_VAL ring y=$(r51_y)"
   [ "$R51_PAGES" = 1 ] || { echo "R51 MISS at $1: chain A named no slot"; exit 1; }
   echo "R51 [$1] snap: $(python3 "$R30_TOOLS/ctl.py" snap "$1")"
}

check_r51_steps() {
   check_step "Escape" -k Escape || exit 1
   check_step "Ctrl+Alt+Down" -M ctrl -M alt -k Down -m alt -m ctrl || exit 1
   check_step "Ctrl+Alt+Down" -M ctrl -M alt -k Down -m alt -m ctrl || exit 1
   check_bar_changes "2: the channel list" -k 2 || exit 1
   sleep 2
   r51_at p0a
   r51_at p0b
   r51_key Down
   r51_at p1a
   r51_at p1b
   Y1=$(r51_y)
   r51_key Down
   r51_at p2a
   r51_at p2b
   echo "R51 ring y p1=$Y1 p2=$(r51_y)"
   r51_key Up
   r51_at p1c
   r51_key Down
   r51_key Up
   r51_at p1d
   echo "R51 build: $(python3 "$R51_TOOLS/set51.py" build "$R30_DIR" "${R51_SLOT#0x}")"
   SG=$(python3 "$R51_TOOLS/set51.py" slotgroup "$R30_DIR" "${R51_SLOT#0x}")
   echo "R51 slotgroup=$SG"
   [ "$SG" != none ] || { echo "R51 MISS: slot not in the set"; exit 1; }
   # R51_PLAN: "lo:hi lo:hi ..." positions among the group's other words (slot excluded); "only" always runs first.
   for t in only $R51_PLAN; do
      case $t in only) mode=only ;; n*) t=${t#n}; mode="nos:${t%%:*}:${t##*:}" ;; *) mode="sub:${t%%:*}:${t##*:}" ;; esac
      echo "R51 test $t"
      python3 "$R51_TOOLS/set51.py" write "$R30_DIR" new "$SG" "$mode" "${R51_SLOT#0x}"
      r51_key Down
      r51_key Up
      y=$(r51_y)
      r51_chain
      echo "R51 RESULT $t: ring y=$y (p1 y=$Y1) slot=$R51_VAL pages=$R51_PAGES"
      python3 "$R51_TOOLS/set51.py" write "$R30_DIR" old "$SG" "$mode" "${R51_SLOT#0x}" >/dev/null
      r51_key Down
      r51_key Up
      for _t in 1 2 3 4; do
         y=$(r51_y)
         [ "$y" = "$Y1" ] && break
         if [ -n "$y" ] && [ "$y" -gt "$Y1" ]; then r51_key Up; else r51_key Down; fi
      done
      r51_chain
      echo "R51 after reset: ring y=$(r51_y) slot=$R51_VAL"
   done
   echo "R51 done"
   check_step "Escape" -k Escape || exit 1
}
