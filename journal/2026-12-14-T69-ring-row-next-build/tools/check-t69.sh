# shellcheck shell=sh
# T69 probe (never merged into the check): holds Discord open after the check's start, so keys, snapshots, peeks and
# pokes can be sent from outside with drive.sh and R30's ctl.py. Sourced through a temporary line in
# vimcord-check.sh; run as R30_AREA=t69 under R30's launcher.py.
check_t69_steps() {
   printf 'WAYLAND_DISPLAY=%s\nSWAYSOCK=%s\nexport WAYLAND_DISPLAY SWAYSOCK\n' "$WAYLAND_DISPLAY" "$SWAYSOCK" >"$R30_DIR/env"
   touch "$R30_DIR/hold"
   echo "T69 holding: delete $R30_DIR/hold to go on"
   n=0
   while [ -e "$R30_DIR/hold" ] && [ "$n" -lt "${T69_HOLD:-3000}" ]; do
      sleep 1
      n=$((n + 1))
   done
   echo "T69 hold ended after $n s"
}
