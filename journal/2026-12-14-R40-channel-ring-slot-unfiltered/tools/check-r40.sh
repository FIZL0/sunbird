# shellcheck shell=sh
# R40 probe (sourced through a temporary line in vimcord-check.sh, reverted afterwards): R26's eight heap snapshots
# on a server's channel list, plus chain A's slot address and value at each one.
# Run: R30_AREA=r40 python3 journal/2026-12-10-R30-ring-row-miss/tools/launcher.py <work dir> <repo>, signed in.

R30_TOOLS="$REPO/journal/2026-12-10-R30-ring-row-miss/tools"

# Prints chain A's page, slot address and the eight words around the slot, tagged $1; snapshots as $1 when $2 is "snap".
r40_at() {
   json=$(python3 "$R30_TOOLS/ctl.py" chain)
   echo "R40 [$1] $(printf '%s' "$json" | jq -c '{pages,hdr,slot_addr,slot_value,around:.words_around[12:20]}')"
   if [ "${2:-}" = snap ]; then
      echo "R40 [$1] snap: $(python3 "$R30_TOOLS/ctl.py" snap "$1")"
   fi
}

r40_key() {
   check_step "$1" -k "$1" || exit 1
   sleep 1
}

check_r40_steps() {
   check_step "Escape" -k Escape || exit 1
   check_step "Ctrl+Alt+Down" -M ctrl -M alt -k Down -m alt -m ctrl || exit 1
   check_step "Ctrl+Alt+Down" -M ctrl -M alt -k Down -m alt -m ctrl || exit 1
   check_bar_changes "2: the channel list" -k 2 || exit 1
   sleep 2
   r40_at p0a snap
   r40_at p0b snap
   r40_key Down
   r40_at p1a snap
   r40_at p1b snap
   r40_key Down
   r40_at p2a snap
   r40_at p2b snap
   r40_key Up
   r40_at p1c snap
   r40_key Down
   r40_key Up
   r40_at p1d snap
   # One more Up, from p1 back to the open row: read only.
   r40_key Up
   r40_at p0up
   check_step "Escape" -k Escape || exit 1
}
