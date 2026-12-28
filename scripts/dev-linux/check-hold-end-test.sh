# shellcheck shell=sh
# Offline test of vimcord-check's step after a held j or k (check_hold_at_end,
# task T150), with no Discord: grim is a stand-in that draws the server list
# 72x780 with its icons, badges and the ring, in the colors and at the places
# measured live. The step must fail when the ring moves or the list scrolls
# under it, and pass when only a badge or an icon changes.
# Run: sh scripts/dev-linux/check-hold-end-test.sh

REPO=$(cd "$(dirname "$0")/../.." && pwd)
WORK=$(mktemp -d "${TMPDIR:-/tmp}/check-hold-end-test.XXXXXX")
# shellcheck source=check-lib.sh
. "$REPO/scripts/dev-linux/check-lib.sh"
# shellcheck source=check-list-hold.sh
. "$REPO/scripts/dev-linux/check-list-hold.sh"

CHECK_DIR="$WORK/check"
SHOT_DIR="$WORK/shots"
mkdir "$CHECK_DIR" "$SHOT_DIR"
TEST_FAILED=0
SHOT_N=1

# Draws the list as LOOK says: "<ring's top y> <list's scroll> <badge|ringbadge|icon|->".
# A blue icon stands at the third row: it must not be taken for the ring.
grim() {
   [ "$LOOK" != "no capture" ] || return 1
   for out in "$@"; do :; done
   # shellcheck disable=SC2086 # three words on purpose.
   set -- $LOOK
   ring=$1
   scroll=$2
   extra=$3
   set -- -size 72x780 'xc:#141414'
   row=0
   while [ "$row" -lt 14 ]; do
      y=$((93 + row * 48 - scroll))
      set -- "$@" -fill "hsl($((row * 77 % 360)),60%,40%)" -draw "rectangle 24,$y 63,$((y + 39))"
      row=$((row + 1))
   done
   set -- "$@" -fill '#5299EF' -draw "rectangle 20,$((185 - scroll)) 67,$((232 - scroll))"
   case "$extra" in
      badge) set -- "$@" -fill '#d83040' -draw 'rectangle 46,350 67,365' -draw 'rectangle 46,450 67,465' ;;
      icon) set -- "$@" -fill '#ffffff' -draw 'rectangle 24,333 63,372' ;;
   esac
   if [ "$ring" != - ]; then
      set -- "$@" -fill '#5299EF' -draw "rectangle 20,$ring 67,$((ring + 47))" \
         -fill '#355984' -draw "rectangle 24,$((ring + 4)) 63,$((ring + 43))" \
         -fill '#171717' -draw "rectangle 28,$((ring + 8)) 59,$((ring + 39))"
   fi
   [ "$extra" != ringbadge ] || set -- "$@" -fill '#d83040' -draw "rectangle 46,$((ring + 28)) 67,$((ring + 43))"
   # The list's lower edge cuts the last row's ring; the line under it.
   magick "$@" -fill '#141414' -draw 'rectangle 0,722 71,779' \
      -fill '#5299EF' -draw 'rectangle 0,779 71,779' "$out"
}
check_step() { LOOK=$AFTER; }

# expect <name> <before> <after> <pass, changed (a pass that keeps the pictures), or the failure's words>
expect() {
   LOOK=$2
   AFTER=$3
   CHECK_FAILED=0
   check_hold_at_end "$1" -k g >"$WORK/out" 2>&1
   said=$(cat "$WORK/out")
   kept=$(find "$SHOT_DIR" -type f | wc -l)
   rm -f "$SHOT_DIR"/*.png
   ok=no
   if [ "$4" = pass ]; then
      [ "$CHECK_FAILED" -eq 0 ] && [ "$kept" -eq 0 ] && ok=yes
   elif [ "$4" = changed ]; then
      [ "$CHECK_FAILED" -eq 0 ] && [ "$kept" -eq 2 ] && ok=yes
   elif [ "$CHECK_FAILED" -eq 1 ] && [ "$kept" -eq "$([ "$2" = "no capture" ] && echo 0 || echo 2)" ]; then
      case "$said" in *"$4"*) ok=yes ;; esac
   fi
   if [ "$ok" = yes ]; then
      echo "ok: $1"
   else
      echo "FAIL: $1: wanted '$4', got: $said" >&2
      TEST_FAILED=1
   fi
}

expect "nothing changes" "685 0 -" "685 0 -" pass
expect "badges come on two rows" "685 0 -" "685 0 badge" changed
expect "an icon changes" "685 0 -" "685 0 icon" changed
expect "a badge comes on the ringed row" "589 0 -" "589 0 ringbadge" changed
expect "the ring moves a row" "589 0 -" "637 0 -" "moved the ring"
expect "the ring moves and a badge comes" "589 0 -" "637 0 badge" "moved the ring"
expect "the list scrolls under the ring" "685 0 -" "685 96 -" "scrolled the server list"
# The key was let go while the ring still moved: not a hold that stopped.
CHECK_HOLD_RESTED=0
expect "the ring was on its way" "589 0 -" "637 0 -" changed
expect "the list was on its way" "685 0 -" "685 96 -" changed
expect "no ring after a ring on its way" "685 0 -" "- 0 -" "no ring"
CHECK_HOLD_RESTED=1
expect "no ring" "- 0 -" "- 0 -" "no ring"
expect "the ring goes" "685 0 -" "- 0 -" "no ring"
expect "no capture" "no capture" "no capture" "could not take"

rm -r "$WORK"
if [ "$TEST_FAILED" -ne 0 ]; then
   echo "check-hold-end-test failed" >&2
   exit 1
fi
echo "check-hold-end-test passed"
