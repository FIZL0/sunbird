# shellcheck shell=sh
# R30 probe (never merged): the ring slot read and written in the DM list, with the ring's pixel position.
# Sourced by vimcord-check.sh through a temporary line; run as VIMCORD_CHECK_AREAS=r30ring under launcher.py.

R30_TOOLS="$REPO/journal/2026-12-10-R30-ring-row-miss/tools"

# Prints one line: what chain A finds now and the ring's y range, tagged $1.
r30_read() {
   json=$(python3 "$R30_TOOLS/ctl.py" chain)
   if ! printf '%s' "$json" | jq -e . >/dev/null 2>&1; then
      echo "R30 [$1] chain call failed: $json"
      R30_SLOT=""
      return 0
   fi
   n=$(printf '%s' "$json" | jq -r '.pages | length')
   val=$(printf '%s' "$json" | jq -r '.slot_value // "none"')
   page=$(printf '%s' "$json" | jq -r '.pages | join(",")')
   grim -o HEADLESS-1 "$CHECK_DIR/r30.png" 2>/dev/null
   ring=$(python3 "$R30_TOOLS/ring.py" "$CHECK_DIR/r30.png" 2>/dev/null)
   hdr=$(printf '%s' "$json" | jq -r '.hdr // "none"')
   echo "R30 [$1] pages=$n page=$page hdr=$hdr slot=$val ring=$ring title=$(check_title | cut -c1-1)"
   echo "R30 [$1] words before/at/after slot: $(printf '%s' "$json" | jq -c '.words_around[12:20]')"
   if [ "$n" != 1 ]; then
      echo "R30 [$1] MISS detail: $(printf '%s' "$json" | jq -c '{base,x0,array_hdr,array_len,entries_reaching_z,pages,entries:(.entries|map(select(.hdr!=null))|.[0:8])}')"
   fi
   R30_SLOT=$(printf '%s' "$json" | jq -r '.slot_addr // ""')
}

# Writes id $2 (decimal) to the slot found by the last r30_read.
r30_write() {
   [ -n "$R30_SLOT" ] || { echo "R30 no slot to write"; return 1; }
   hex=$(printf '%08x' "$2" | sed 's/\(..\)\(..\)\(..\)\(..\)/\4\3\2\1/')
   echo "R30 write $2 at $R30_SLOT: $(python3 "$R30_TOOLS/ctl.py" poke "${R30_SLOT#0x}" "$hex")"
}

check_r30ring_steps() {
   check_bar_changes "1: the servers pane" -k 1 || exit 1
   check_step "Return: the DMs open" -k Return || exit 1
   check_bar_changes "2: the DM list" -k 2 || exit 1
   r30_read "start"
   check_step "g g" -k g -k g || exit 1
   check_step "Return: Friends" -k Return || exit 1
   check_step "2" -k 2 || exit 1
   sleep 1
   r30_read "after g g, Return, 2 (ring on Friends, list top)"
   check_step "G" -M shift -k g -m shift || exit 1
   sleep 1
   r30_read "after G (ring on last DM)"
   check_step "Return after G" -k Return || exit 1
   check_step "2" -k 2 || exit 1
   sleep 1
   r30_read "after G, Return, 2"
   # What does one Up say about the neighbour's id?
   check_step "Up" -k Up || exit 1
   sleep 1
   r30_read "after one Up"
   check_step "Down" -k Down || exit 1
   sleep 1
   r30_read "after Down (back)"
   # The write itself.
   r30_write x 105
   for t in 0 1 3; do
      sleep "$t"
      r30_read "write 105 +${t}s more"
   done
   check_step "Up after the write" -k Up || exit 1
   sleep 1
   r30_read "after the write and one Up"
   check_step "Down" -k Down || exit 1
   sleep 1
   r30_read "after Down"
   # vimcord's own refocus: Shift+Tab, Tab, as it rings a row.
   check_step "Shift+Tab" -M shift -k Tab -m shift || exit 1
   sleep 1
   r30_read "after Shift+Tab"
   check_step "Tab" -k Tab || exit 1
   sleep 1
   r30_read "after Tab"
   # Write with the list at its top and Friends visible, for comparison.
   check_step "g g" -k g -k g || exit 1
   sleep 1
   r30_read "after g g (the walk)"
   check_step "Down" -k Down || exit 1
   sleep 1
   r30_read "after g g, Down"
   r30_write x 105
   sleep 2
   r30_read "write 105 on a visible Friends +2s"
   check_step "Down" -k Down || exit 1
   sleep 1
   r30_read "after that write and one Down"
}

# Second run: with the list at its top, learn the ids of the rows below Friends by walking, then write one and
# try what draws it.
check_r30b_steps() {
   check_bar_changes "1: the servers pane" -k 1 || exit 1
   check_step "Return: the DMs open" -k Return || exit 1
   check_bar_changes "2: the DM list" -k 2 || exit 1
   check_step "g g" -k g -k g || exit 1
   sleep 1
   r30_read "top: g g"
   for n in 1 2 3 4; do
      check_step "Down" -k Down || exit 1
      sleep 1
      r30_read "top: Down $n"
   done
   # Shop (or whatever row 4 is) is ringed: its id is in the slot now.
   shop=$(python3 "$R30_TOOLS/ctl.py" chain | jq -r '.slot_value' | xargs printf '%d')
   echo "R30 row 4 id $shop"
   check_step "g g" -k g -k g || exit 1
   sleep 1
   r30_read "back on Friends"
   r30_write x "$shop"
   sleep 2
   r30_read "wrote row 4's id, +2s"
   check_pointer move "$CHECK_DM_LIST_X" "$CHECK_DM_LIST_Y" wait 800 >/dev/null 2>&1
   r30_read "after the pointer moved over the list"
   check_pointer move $((CHECK_W - 2)) 2 wait 500 >/dev/null 2>&1
   r30_read "after the pointer left"
   check_step "Down" -k Down || exit 1
   sleep 1
   r30_read "Down after the write (row 5 if the slot is the cursor)"
   check_step "Up" -k Up || exit 1
   sleep 1
   r30_read "Up"
}
