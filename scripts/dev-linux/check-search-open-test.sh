# shellcheck shell=sh
# Offline test of what check_search_open sees of Discord's search (task
# B156), with no Discord: grim is a stand-in that draws the search box's
# focus ring, the Filters popup and the 'Add to Channel List' banner of a
# channel outside the account's channel list, at the places and widths
# measured live in a window 1280 wide.
# Run: sh scripts/dev-linux/check-search-open-test.sh

REPO=$(cd "$(dirname "$0")/../.." && pwd)
# shellcheck source=check-lib.sh
. "$REPO/scripts/dev-linux/check-lib.sh"
# shellcheck source=check-panels.sh
. "$REPO/scripts/dev-linux/check-panels.sh"

TEST_FAILED=0
SHOW=""

# The 700x200 px at 580,20 as a PPM, with what SHOW names on them. Bytes
# are printed in octal: 024 is the background's 20, 035 the fill's 29.
grim() {
   printf 'P6\n700 200\n255\n'
   # shellcheck disable=SC2059 # The awk's output is octal escapes.
   printf "$(awk -v show="$SHOW" 'BEGIN {
      back = "\\024\\024\\024"; fill = "\\035\\035\\035"; blue = "\\130\\145\\362"
      for (y = 20; y < 220; y++) {
         line = ""
         for (x = 580; x < 1280; x++) {
            p = back
            # The banner: its text breaks the fill, its button sits right.
            if (show ~ /banner/ && y >= 108 && y <= 155 && x <= 1271) {
               p = fill
               if (y >= 116 && y <= 147 && x >= 1052 && x <= 1263) p = back
               if (y >= 126 && y <= 137 && x >= 602 && x <= 744 && (x + y) % 3 == 0) p = back
            }
            # The popup, over the banner, with a dark edge and its text.
            if (show ~ /popup/ && y >= 116 && x >= 915 && x <= 1270) {
               p = (y == 116 || x == 915 || x == 1270) ? back : fill
               if (y >= 135 && y <= 155 && x >= 932 && x <= 1187 && x % 2) p = back
            }
            if (show ~ /ring/ && y == 77 && x >= 1028 && x <= 1270) p = blue
            line = line p
         }
         printf "%s", line
      }
   }')"
}

# expect <what is on screen> <what check_search_open must print>
expect() {
   SHOW=$1
   got=$(check_search_open)
   if [ "$got" = "$2" ]; then
      echo "ok: '$1' reads as '$2'"
   else
      echo "FAIL: '$1' reads as '$got', not '$2'" >&2
      TEST_FAILED=1
   fi
}

expect "" ""
expect "banner" ""
expect "ring popup" "ring popup"
expect "banner ring popup" "ring popup"
expect "popup" "popup"
expect "banner popup" "popup"
expect "ring" "ring"
expect "banner ring" "ring"

# shellcheck disable=SC2329 # check_search_open calls it.
grim() { return 1; }
expect "no picture" "an unreadable screen"

[ "$TEST_FAILED" -eq 0 ] && echo "check-search-open-test passed"
exit "$TEST_FAILED"
