# shellcheck shell=sh
# T47 probe (sourced through a temporary line in vimcord-check.sh, reverted after the runs): a positive control for R26's
# write-then-Down-Up trigger, on the real ring slot of a server's channel list (chain A).
# Run under R30's launcher.py with R30_AREA=t47, signed in. Needs no runtime probe: the slot is read and written
# from /proc through the launcher (ctl.py chain / poke), as R26 and R30 did.

# shellcheck source=../../2026-12-10-R30-ring-row-miss/tools/check-r30ring.sh
. "$REPO/journal/2026-12-10-R30-ring-row-miss/tools/check-r30ring.sh"

# Word $1 of chain A's words_around (15 = the row kind, 16 = the row id at the slot), as decimal.
t47_word() {
   v=$(python3 "$R30_TOOLS/ctl.py" chain | jq -r ".words_around[$1] // empty")
   [ -n "$v" ] && printf '%d' "$v"
}

t47_key() {
   check_step "$1" -k "$1" || exit 1
   sleep 1
}

# Little-endian hex of a u32.
t47_le() {
   printf '%08x' "$1" | sed 's/\(..\)\(..\)\(..\)\(..\)/\4\3\2\1/'
}

# R26's trigger after a write: no update for 0.3 s, then Down, then Up.
t47_trigger() {
   sleep 0.3
   r30_read "$1: +0.3 s, no key yet"
   t47_key Down
   r30_read "$1: Down"
   t47_key Up
   r30_read "$1: Up (where the ring ends)"
   echo "T47 [$1] ends on kind $(t47_word 15) id $(t47_word 16)"
}

# Back to row 1 (id $1) with Up, at most 3 times.
t47_back_to() {
   n=0
   while [ "$(t47_word 16)" != "$1" ] && [ "$n" -lt 3 ]; do
      t47_key Up
      n=$((n + 1))
   done
   r30_read "back on row 1 after $n Up"
}

check_t47_steps() {
   check_step "Escape" -k Escape || exit 1
   check_step "Ctrl+Alt+Down" -M ctrl -M alt -k Down -m alt -m ctrl || exit 1
   check_step "Ctrl+Alt+Down" -M ctrl -M alt -k Down -m alt -m ctrl || exit 1
   check_bar_changes "2: the channel list" -k 2 || exit 1
   sleep 1
   r30_read "row 0: 2 (ring on the open channel)"
   t47_key Down
   r30_read "row 1: Down"
   k1=$(t47_word 15)
   id1=$(t47_word 16)
   t47_key Down
   r30_read "row 2: Down"
   k2=$(t47_word 15)
   id2=$(t47_word 16)
   t47_key Up
   r30_read "row 1 again: Up"
   echo "T47 rows: row 1 kind $k1 id $id1, row 2 kind $k2 id $id2"
   [ -n "$id1" ] && [ -n "$id2" ] && [ "$id1" != "$id2" ] || { echo "T47 FAIL: no ids read"; exit 1; }
   # Negative control: Down, Up with no write ends on row 1.
   t47_key Down
   t47_key Up
   r30_read "no write: Down, Up (where the ring ends)"
   echo "T47 [no write] ends on kind $(t47_word 15) id $(t47_word 16)"
   # T47_ORDER=ab (run 1) writes A first, ba (run 2) B first; A made the ring vanish in run 1.
   if [ "${T47_ORDER:-ab}" = ab ]; then
      t47_a "$id2"
      t47_back_to "$id1"
      t47_b "$k2" "$id2"
   else
      t47_b "$k2" "$id2"
      t47_back_to "$id1"
      t47_a "$id2"
   fi
   check_step "Escape" -k Escape || exit 1
}

# (A) R26's exact write: the id word alone (4 bytes at the slot), row 2's id, ring on row 1.
t47_a() {
   r30_write x "$1"
   t47_trigger "A: id word of row 2"
}

# (B) The whole key, as ring_row writes it: kind then id, 8 bytes from the slot minus 4.
t47_b() {
   [ -n "$R30_SLOT" ] || { echo "T47 no slot to write"; return 1; }
   addr=$(printf '%x' $((R30_SLOT - 4)))
   echo "T47 write key kind $1 id $2 at $addr: $(python3 "$R30_TOOLS/ctl.py" poke "$addr" "$(t47_le "$1")$(t47_le "$2")")"
   t47_trigger "B: whole key of row 2"
}
