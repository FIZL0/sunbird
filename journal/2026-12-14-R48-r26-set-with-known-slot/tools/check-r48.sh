# shellcheck shell=sh
# R48 probe (sourced through a temporary line in vimcord-check.sh, reverted afterwards): R26's small-word write test in a
# start where chain A names the slot. Run: R30_AREA=r48 python3 journal/2026-12-10-R30-ring-row-miss/tools/launcher.py <work dir> <repo>
R30_TOOLS="$REPO/journal/2026-12-10-R30-ring-row-miss/tools"
R48_TOOLS="$REPO/journal/2026-12-14-R48-r26-set-with-known-slot/tools"

r48_ring() {
   grim -o HEADLESS-1 "$CHECK_DIR/r48.png" 2>/dev/null
   python3 "$R30_TOOLS/ring.py" "$CHECK_DIR/r48.png" 2>/dev/null
}

r48_y() { r48_ring | sed 's/.*\[(\([0-9]*\),.*/\1/'; }

r48_key() {
   check_step "$1" -k "$1" || exit 1
   sleep 1
}

r48_chain() {
   json=$(python3 "$R30_TOOLS/ctl.py" chain)
   R48_PAGES=$(printf '%s' "$json" | jq -r '.pages|length')
   R48_SLOT=$(printf '%s' "$json" | jq -r '.slot_addr // ""')
   R48_VAL=$(printf '%s' "$json" | jq -r '.slot_value // "none"')
}

r48_at() {
   r48_chain
   echo "R48 [$1] pages=$R48_PAGES slot=$R48_SLOT val=$R48_VAL ring y=$(r48_y)"
   [ "$R48_PAGES" = 1 ] || { echo "R48 MISS at $1: chain A named no slot"; exit 1; }
   echo "R48 [$1] snap: $(python3 "$R30_TOOLS/ctl.py" snap "$1")"
}

check_r48_steps() {
   check_step "Escape" -k Escape || exit 1
   check_step "Ctrl+Alt+Down" -M ctrl -M alt -k Down -m alt -m ctrl || exit 1
   check_step "Ctrl+Alt+Down" -M ctrl -M alt -k Down -m alt -m ctrl || exit 1
   check_bar_changes "2: the channel list" -k 2 || exit 1
   sleep 2
   r48_at p0a
   SLOT0=$R48_SLOT
   r48_at p0b
   r48_key Down
   r48_at p1a
   r48_at p1b
   Y1=$(r48_y)
   r48_key Down
   r48_at p2a
   r48_at p2b
   [ "$(r48_y)" != "$Y1" ] || { echo "R48 SKIP: ring y at p2 equals p1 (list clipped), the ring cannot tell them apart"; exit 1; }
   r48_key Up
   r48_at p1c
   r48_key Down
   r48_key Up
   r48_at p1d
   echo "R48 slot same address everywhere: $SLOT0 / $R48_SLOT; ring y at p1: $Y1"
   echo "R48 build: $(python3 "$R48_TOOLS/set26.py" build "$R30_DIR" "${R48_SLOT#0x}")"
   N=$(python3 "$R48_TOOLS/set26.py" ngroups "$R30_DIR")
   SG=$(python3 "$R48_TOOLS/set26.py" slotgroup "$R30_DIR" "${R48_SLOT#0x}")
   echo "R48 groups=$N slotgroup=$SG"
   # Slot group first, then the rest in order.
   # Slot alone, the slot group without the slot, the slot group, then the other groups.
   order=""
   if [ "$SG" != none ]; then order="$SG:only $SG:skip $SG:all"; fi
   i=0
   while [ "$i" -lt "$N" ]; do [ "$i" = "$SG" ] || order="$order $i:all"; i=$((i + 1)); done
   moved=""
   for t in $order; do
      g=${t%%:*}; mode=${t##*:}
      echo "R48 test group $g ($mode)"
      python3 "$R48_TOOLS/set26.py" write "$R30_DIR" new "$g" "$mode" "${R48_SLOT#0x}" >/dev/null
      r48_key Down
      r48_key Up
      y=$(r48_y)
      r48_chain
      echo "R48 group $g ($mode): ring y=$y (p1 y=$Y1) slot=$R48_VAL"
      python3 "$R48_TOOLS/set26.py" write "$R30_DIR" old "$g" "$mode" "${R48_SLOT#0x}" >/dev/null
      if [ "$y" != "$Y1" ]; then
         moved="$moved $t"
         echo "R48 group $g ($mode) MOVED the ring"
         for _t in 1 2 3 4; do
            y=$(r48_y)
            [ "$y" = "$Y1" ] && break
            if [ -n "$y" ] && [ "$y" -gt "$Y1" ]; then r48_key Up; else r48_key Down; fi
         done
         echo "R48 after reset: ring y=$(r48_y)"
      fi
   done
   echo "R48 done; groups that moved the ring:${moved:- none}"
   check_step "Escape" -k Escape || exit 1
}
