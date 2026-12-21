# shellcheck shell=sh
# Offline test of what check_switcher_open sees of Discord's quick switcher
# (task B175), with no Discord: grim is a stand-in that draws the panel in
# each Discord build's colors, and the closed screens that must not read as
# it, at the places and widths measured live in a window 1280x800.
# Run: sh scripts/dev-linux/check-switcher-look-test.sh

REPO=$(cd "$(dirname "$0")/../.." && pwd)
# shellcheck source=check-lib.sh
. "$REPO/scripts/dev-linux/check-lib.sh"
# shellcheck source=check-switcher.sh
. "$REPO/scripts/dev-linux/check-switcher.sh"

CHECK_W=1280
CHECK_H=800
TEST_FAILED=0
SHOW=""

# The part of the screen that -g names, as a PPM, with what SHOW names on
# it. Bytes are printed in octal: 006 is the dimmed screen behind the panel,
# 024 a fill of 20, 035 a fill of 29, 046 the border's 38.
grim() {
   [ "$SHOW" != "no capture" ] || return 1
   while [ $# -gt 0 ]; do
      if [ "$1" = -g ]; then look=$2; fi
      shift
   done
   # shellcheck disable=SC2059 # The awk's output is octal escapes.
   printf "$(awk -v show="$SHOW" -v look="$look" 'BEGIN {
      split(look, at, /[ ,x]/)
      dim = "\\006\\006\\006"; dark = "\\024\\024\\024"
      light = "\\035\\035\\035"; border = "\\046\\046\\046"
      printf "P6\\n%d %d\\n255\\n", at[3], at[4]
      # The odd window is 1281 wide: the panel may land a pixel to the right.
      left = 300 + (show ~ /odd/)
      for (y = at[2]; y < at[2] + at[4]; y++) {
         line = ""
         for (x = at[1]; x < at[1] + at[3]; x++) {
            p = dim
            if (show ~ /panel/ && y >= 213 && x >= left && x < left + 680) {
               p = show ~ /2.0.101652/ ? dark : light
               if (y == 213 || x == left || x == left + 679) p = border
               # The search field in it, whose fill is dark on both.
               if (y >= 234 && x >= left + 21 && x < left + 659) p = y == 234 ? border : dark
            }
            # The messages pane, 591 px wide, or the whole window.
            if (show ~ /messages/ && x >= 374 && x < 965) p = dark
            if (show ~ /wide/) p = dark
            if (show ~ /line/ && y == 213) p = border
            line = line p
         }
         printf "%s", line
      }
   }')"
}

# expect <what is on screen> <what check_switcher_open must print>
expect() {
   SHOW=$1
   got=$(check_switcher_open)
   if [ "$got" = "$2" ]; then
      echo "ok: '$1' reads as '$2'"
   else
      echo "FAIL: '$1' reads as '$got', not '$2'" >&2
      TEST_FAILED=1
   fi
}

expect "panel of 2.0.100825" open
expect "panel of 2.0.101652" open
expect "messages pane" ""
expect "wide messages pane" ""
expect "wide messages pane with a line across" ""
expect "no capture" "an unreadable screen"
CHECK_W=1281
expect "panel of 2.0.100825, odd window" open
expect "panel of 2.0.101652, odd window" open

if [ "$TEST_FAILED" -ne 0 ]; then
   echo "check-switcher-look-test failed" >&2
   exit 1
fi
echo "check-switcher-look-test passed"
