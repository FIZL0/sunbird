# shellcheck shell=sh
# F51 probe (sourced through a temporary line in vimcord-check.sh, reverted afterwards): R51's probe with an explicit
# plan, for a count control: the channel list ring slot alone N times, then the slot's group of 40 without the slot
# N times, in one start; then the slot plus each single other word of its group, then the full group.
# Plan tokens (F51_PLAN, space separated, run in order): o = the slot alone, n = the group without the slot,
# g = the full group (slot plus its 39 other words), sI = the slot plus the group's other word at position I;
# with setf51.py: c = the slot plus the words that are not pointer upper halves, pI = the I-th pointer half alone,
# f = the slot plus the words at 4 mod 8 that are not pointer halves, aI = the I-th 8-aligned word alone.
# Run: R30_AREA=f51 F51_PLAN="o o n n" python3 journal/2026-12-10-R30-ring-row-miss/tools/launcher.py <work dir> <repo>
R30_TOOLS="$REPO/journal/2026-12-10-R30-ring-row-miss/tools"
R51_TOOLS="$REPO/journal/2026-12-15-R51-bisect-slot-group-crash/tools"
F51_TOOLS="$REPO/journal/2026-12-15-F51-count-control/tools"

f51_ring() {
   grim -o HEADLESS-1 "$CHECK_DIR/f51.png" 2>/dev/null
   python3 "$R30_TOOLS/ring.py" "$CHECK_DIR/f51.png" 2>/dev/null
}

f51_y() { f51_ring | sed 's/.*\[(\([0-9]*\),.*/\1/'; }

f51_key() {
   check_step "$1" -k "$1" || { echo "F51 DEAD after key $1 in test $F51_N ($F51_T)"; exit 1; }
   sleep 1
}

f51_chain() {
   json=$(python3 "$R30_TOOLS/ctl.py" chain)
   F51_PAGES=$(printf '%s' "$json" | jq -r '.pages|length')
   F51_SLOT=$(printf '%s' "$json" | jq -r '.slot_addr // ""')
   F51_VAL=$(printf '%s' "$json" | jq -r '.slot_value // "none"')
}

f51_at() {
   f51_chain
   for _r in 1 2 3 4 5; do
      [ "$F51_PAGES" = 1 ] && break
      sleep 2
      f51_chain
   done
   echo "F51 [$1] pages=$F51_PAGES slot=$F51_SLOT val=$F51_VAL ring y=$(f51_y)"
   # At p0 (before the first Down) the page may not exist yet: snapshot anyway, the slot comes from p1d.
   [ "$F51_PAGES" = 1 ] || {
      echo "F51 MISS at $1: chain A named no slot: $(printf '%s' "$json" | jq -c '{array_len, entries_reaching_z, pages, pps: [.entries[].pp]}')"
      case $1 in p0*) ;; *) exit 1 ;; esac
   }
   echo "F51 [$1] snap: $(python3 "$R30_TOOLS/ctl.py" snap "$1")"
}

check_f51_steps() {
   F51_N=0
   F51_T=setup
   check_step "Escape" -k Escape || exit 1
   check_step "Ctrl+Alt+Down" -M ctrl -M alt -k Down -m alt -m ctrl || exit 1
   check_step "Ctrl+Alt+Down" -M ctrl -M alt -k Down -m alt -m ctrl || exit 1
   check_bar_changes "2: the channel list" -k 2 || exit 1
   sleep 2
   f51_at p0a
   f51_at p0b
   f51_key Down
   f51_at p1a
   f51_at p1b
   Y1=$(f51_y)
   f51_key Down
   f51_at p2a
   f51_at p2b
   echo "F51 ring y p1=$Y1 p2=$(f51_y)"
   f51_key Up
   f51_at p1c
   f51_key Down
   f51_key Up
   f51_at p1d
   echo "F51 build: $(python3 "$R51_TOOLS/set51.py" build "$R30_DIR" "${F51_SLOT#0x}")"
   SG=$(python3 "$R51_TOOLS/set51.py" slotgroup "$R30_DIR" "${F51_SLOT#0x}")
   echo "F51 slotgroup=$SG"
   [ "$SG" != none ] || { echo "F51 MISS: slot not in the set"; exit 1; }
   echo "F51 group words: $(python3 "$F51_TOOLS/setf51.py" count "$R30_DIR" "$SG" "${F51_SLOT#0x}")"
   for F51_T in $F51_PLAN; do
      F51_N=$((F51_N + 1))
      set=$R51_TOOLS/set51.py
      case $F51_T in
         o) mode=only ;;
         n) mode=skip ;;
         g) mode=sub:0:39 ;;
         s*) i=${F51_T#s}; mode="sub:$i:$((i + 1))" ;;
         c) mode=clean; set=$F51_TOOLS/setf51.py ;;
         p*) mode="ptr:${F51_T#p}"; set=$F51_TOOLS/setf51.py ;;
         f) mode=safe; set=$F51_TOOLS/setf51.py ;;
         a*) mode="al8:${F51_T#a}"; set=$F51_TOOLS/setf51.py ;;
         *) echo "F51 bad token $F51_T"; exit 1 ;;
      esac
      echo "F51 test $F51_N $F51_T ($mode)"
      python3 "$set" write "$R30_DIR" new "$SG" "$mode" "${F51_SLOT#0x}"
      f51_key Down
      f51_key Up
      y=$(f51_y)
      f51_chain
      echo "F51 RESULT $F51_N $F51_T: ring y=$y (p1 y=$Y1) slot=$F51_VAL pages=$F51_PAGES"
      python3 "$set" write "$R30_DIR" old "$SG" "$mode" "${F51_SLOT#0x}" >/dev/null
      f51_key Down
      f51_key Up
      for _t in 1 2 3 4; do
         y=$(f51_y)
         [ "$y" = "$Y1" ] && break
         if [ -n "$y" ] && [ "$y" -gt "$Y1" ]; then f51_key Up; else f51_key Down; fi
      done
      f51_chain
      echo "F51 after reset $F51_N: ring y=$(f51_y) slot=$F51_VAL"
   done
   echo "F51 done"
   check_step "Escape" -k Escape || exit 1
}
