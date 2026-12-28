# shellcheck shell=sh
# Offline test of how vimcord-check's open area tells the media viewer over
# the channel list (task T152), with no Discord: made pictures of a channel
# list, before and under the viewer's dimming. Needs ImageMagick.
# Run: sh scripts/dev-linux/check-open-covered-test.sh
# CHECK_SCRIPTS runs it against another copy of scripts/dev-linux.

REPO=$(cd "$(dirname "$0")/../.." && pwd)
SCRIPTS="${CHECK_SCRIPTS:-$REPO/scripts/dev-linux}"
command -v magick >/dev/null 2>&1 || { echo "check-open-covered-test needs magick" >&2; exit 1; }
WORK=$(mktemp -d "${TMPDIR:-/tmp}/check-open-covered-test.XXXXXX")
trap 'rm -f "$WORK"/*; rmdir "$WORK"' EXIT
# shellcheck source=check-open.sh
. "$SCRIPTS/check-open.sh"

# test_list <name> <ground> <text> <avatar>: a channel list of 8 rows, saved
# as <name>.png, and as <name>-viewer.png dimmed as the media viewer dims it.
test_list() {
   rows=""
   for y in 20 80 140 200 260 320 380 440; do
      rows="$rows rectangle 60,$y 180,$((y + 8))"
   done
   magick -size 280x540 "xc:$2" -fill "$3" -draw "$rows" \
      -fill "$4" -draw "circle 32,300 32,316" "$WORK/$1.png"
   magick "$WORK/$1.png" -evaluate multiply 0.09 "$WORK/$1-viewer.png"
}

TEST_FAILED=0
# test_case <case> <picture before> <picture now> <answer wanted>
test_case() {
   said=$(check_open_covered "$WORK/$2.png" "$WORK/$3.png")
   if [ "$said" = "$4" ]; then
      echo "ok $1"
   else
      echo "FAIL $1: $said, wanted $4"
      TEST_FAILED=1
   fi
}

test_list dark "#141414" "#808080" "#303030"
test_list dark-avatar "#141414" "#808080" "#ffffff"
test_list black "#000000" "#808080" "#303030"
test_list light "#f2f3f5" "#4e5058" "#303030"
: >"$WORK/empty.png"
echo "not a picture" >"$WORK/broken.png"

test_case "dark theme: the viewer" dark dark-viewer yes
test_case "dark theme: nothing over the list" dark dark no
test_case "dark theme: an avatar lights up" dark dark-avatar no
test_case "dark theme: an avatar goes dark" dark-avatar dark no
test_case "dark theme: the viewer, and the avatar changed" dark dark-avatar-viewer yes
test_case "black theme: the viewer" black black-viewer yes
test_case "light theme: the viewer" light light-viewer yes
test_case "light theme: nothing over the list" light light no
test_case "an empty picture" dark empty error
test_case "a missing picture" missing dark error
test_case "a picture that cannot be read" dark broken error

if [ "$TEST_FAILED" -ne 0 ]; then
   echo "check-open-covered-test failed" >&2
   exit 1
fi
echo "check-open-covered-test passed"
