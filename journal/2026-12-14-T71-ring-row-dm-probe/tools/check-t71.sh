# shellcheck shell=sh
# T71 probe (never merged): R30's DM-list-after-G probe through the real ring-row call. vimcord's temporary
# t71_probe (tools/probe.patch) runs after each G walk ends. Order A queues the refocus Tabs and writes at once
# (F47b's order; run 1, id 106), B queues the Tabs and writes 1 s later, C writes with no Tabs (run 2, id 1, as saved). The runtime's temporary
# lines log the slot read back over 3 s and when the queued keys are drained. Run under R30's launcher.py with
# R30_AREA=t71; sourced through a temporary line in vimcord-check.sh.

# shellcheck source=../../2026-12-10-R30-ring-row-miss/tools/check-r30ring.sh
. "$REPO/journal/2026-12-10-R30-ring-row-miss/tools/check-r30ring.sh"

t71_round() {
   check_walk_step "g g ($1)" -k g -k g || exit 1
   sleep 1
   r30_read "$1: top after g g"
   check_step "Down ($1)" -k Down || exit 1
   sleep 1
   r30_read "$1: after one Down (Message Requests?)"
   check_step "Up ($1)" -k Up || exit 1
   sleep 1
   r30_read "$1: back up"
   check_walk_step "G ($1)" -M shift -k g -m shift || exit 1
   sleep 0.3
   r30_read "$1: G ended +0.3 s"
   sleep 1.5
   r30_read "$1: +1.8 s"
   sleep 2
   r30_read "$1: +3.8 s"
   check_pointer move "$CHECK_DM_LIST_X" "$CHECK_DM_LIST_Y" wait 800 >/dev/null 2>&1
   r30_read "$1: pointer over the list"
   check_pointer move $((CHECK_W - 2)) 2 wait 500 >/dev/null 2>&1
   check_step "Down after ($1)" -k Down || exit 1
   sleep 1
   r30_read "$1: after Down"
}

check_t71_steps() {
   check_bar_changes "1: the servers pane" -k 1 || exit 1
   check_step "Return: the DMs open" -k Return || exit 1
   check_bar_changes "2: the DM list" -k 2 || exit 1
   r30_read "start"
   # Run 1 (A first) lost the list after A, so run 2 starts at B (the probe counts from 1 then).
   t71_round "B tabs, 1 s, write"
   t71_round "C write alone"
}
