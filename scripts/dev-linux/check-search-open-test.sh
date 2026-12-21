# shellcheck shell=sh
# Offline test of what the panels steps see of Discord's search and settings
# (tasks B156, B177), with no Discord: grim is a stand-in that draws the
# search box, its focus ring, the Filters popup, the 'Add to Channel List'
# banner of a channel outside the account's channel list, and the settings
# panel, at the places, widths and colors measured live in a window 1280
# wide. Discord 2.0.100825 and 2.0.101652 draw all of them alike.
# Run: sh scripts/dev-linux/check-search-open-test.sh

REPO=$(cd "$(dirname "$0")/../.." && pwd)
# shellcheck source=check-lib.sh
. "$REPO/scripts/dev-linux/check-lib.sh"
# shellcheck source=check-panels.sh
. "$REPO/scripts/dev-linux/check-panels.sh"

TEST_FAILED=0
SHOW=""

# The part of the screen that -g names, as a PPM, with what SHOW names on
# it. Bytes are printed in octal: 024 is the background's 20, 035 the fill's
# 29, 046 the grey border's 38, 006 the dimmed screen around settings.
grim() {
   while [ $# -gt 0 ]; do
      if [ "$1" = -g ]; then look=$2; fi
      shift
   done
   # shellcheck disable=SC2059 # The awk's output is octal escapes.
   printf "$(awk -v show="$SHOW" -v look="$look" '
   # Whether x, y is on the edge of the rectangle l, t to r, b.
   function on_edge(l, t, r, b) {
      return x >= l && x <= r && y >= t && y <= b && (x == l || x == r || y == t || y == b)
   }
   BEGIN {
      split(look, at, /[ ,x]/)
      printf "P6\\n%d %d\\n255\\n", at[3], at[4]
      back = "\\024\\024\\024"; fill = "\\035\\035\\035"; blue = "\\130\\145\\362"
      grey = "\\046\\046\\046"; dim = "\\006\\006\\006"; text = "\\200\\200\\200"
      # The search box: beside a member list, in a DM, or at the right edge.
      left = 0; top = 77
      if (show ~ /box/) { left = 763; right = 1006 }
      if (show ~ /DM box/) left = 706
      if (show ~ /DM box/) right = 949
      if (show ~ /edge box/) { left = 1028; right = 1270 }
      if (show ~ /expires/) top = 128
      for (y = at[2]; y < at[2] + at[4]; y++) {
         line = ""
         for (x = at[1]; x < at[1] + at[3]; x++) {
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
            if (left) {
               # The header line, across the panes, is the box bottom.
               if (y == top + 30) p = grey
               else if (on_edge(left, top, right, top + 30)) p = show ~ /focused/ ? blue : grey
               # Its text; a chip when it has a scope.
               if (y > top + 9 && y < top + 22 && x > left + 20 && x < left + 200 && x % 3 == 0) p = text
               if (show ~ /scope/ && on_edge(left + 14, top + 8, left + 210, top + 22)) p = text
            }
            # A pane without the ring: its frame is as grey as the box.
            if (show ~ /grey frame/ && (x == 1007 || x == 1008) && y >= 67) p = grey
            if (show ~ /line across/ && y == 77) p = grey
            if (show ~ /card/ && y == 77 && x >= 763 && x <= 1006) p = grey
            if (show ~ /settings/) {
               p = dim
               if (x >= 42 && x <= 1237 && y >= 66) p = on_edge(42, 66, 1237, 757) ? grey : back
            }
            if (show ~ /switcher/ && x >= 300 && x <= 979 && y >= 90) p = on_edge(300, 90, 979, 500) ? grey : back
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

# expect_look <function> <what is on screen> <what it must print>
expect_look() {
   SHOW=$2
   got=$("$1")
   if [ "$got" = "$3" ]; then
      echo "ok: $1: '$2' reads as '$3'"
   else
      echo "FAIL: $1: '$2' reads as '$got', not '$3'" >&2
      TEST_FAILED=1
   fi
}

# Where the search box is (task B177), and its text there.
expect_look check_search_box "box" "763 77"
expect_look check_search_box "focused box" "763 77"
expect_look check_search_box "box, grey frame" "763 77"
expect_look check_search_box "DM box" "706 77"
expect_look check_search_box "edge box" "1028 77"
expect_look check_search_box "focused edge box, expires" "1028 128"
expect_look check_search_box "" ""
expect_look check_search_box "line across" ""
expect_look check_search_box "card" ""
expect_look check_search_box "settings" ""
expect_look check_search_label "" none
for place in "box" "DM box" "edge box"; do
   SHOW=$place
   closed=$(check_search_label)
   expect_look check_search_label "focused $place" "$closed"
   SHOW="focused $place, scope"
   if [ "$(check_search_label)" = "$closed" ]; then
      echo "FAIL: check_search_label: '$SHOW' reads as the closed box" >&2
      TEST_FAILED=1
   else
      echo "ok: check_search_label: '$SHOW' is unlike the closed box"
   fi
done

# Discord's settings, by their panel's frame (task B177).
expect_look check_settings_open "settings" open
expect_look check_settings_open "" ""
expect_look check_settings_open "box, line across" ""
expect_look check_settings_open "switcher" ""

# shellcheck disable=SC2329 # The looks call it.
grim() { return 1; }
expect "no picture" "an unreadable screen"
expect_look check_settings_open "no picture" "an unreadable screen"

[ "$TEST_FAILED" -eq 0 ] && echo "check-search-open-test passed"
exit "$TEST_FAILED"
