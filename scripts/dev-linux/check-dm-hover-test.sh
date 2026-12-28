# shellcheck shell=sh
# Offline test of vimcord-check's look at the DM list's end
# (check_dm_list_at_end, task T149), with no Discord: grim is a stand-in that
# draws the DM list's rows, and the pointer's wheel changes what it draws. A
# hover look that stays on the row under the wheel's pointer, moving or not,
# must not count as the list scrolling; a list that scrolls must fail.
# Run: sh scripts/dev-linux/check-dm-hover-test.sh

REPO=$(cd "$(dirname "$0")/../.." && pwd)
WORK=$(mktemp -d "${TMPDIR:-/tmp}/check-dm-hover-test.XXXXXX")
# shellcheck source=check-lib.sh
. "$REPO/scripts/dev-linux/check-lib.sh"
# shellcheck source=check-list-hold.sh
. "$REPO/scripts/dev-linux/check-list-hold.sh"

CHECK_DIR="$WORK/check"
SHOT_DIR="$WORK/shots"
mkdir "$CHECK_DIR" "$SHOT_DIR"
TEST_FAILED=0
sleep() { :; }

# The list scrolled by SCROLL pixels, with the hover look on the row at the
# pointer (y 320 of the picture) while HOVER pictures are left to show it.
# MOVING: its nameplate differs in each picture.
grim() {
   for out in "$@"; do :; done
   DRAWN=$((DRAWN + 1))
   set -- -size 288x590 'xc:#141414'
   row=0
   while [ "$row" -lt 15 ]; do
      y=$((6 + row * 44 - SCROLL))
      if [ "$HOVER" -gt 0 ] && [ "$y" -le 320 ] && [ $((y + 44)) -gt 320 ]; then
         hue=200
         [ "$MOVING" = no ] || hue=$((DRAWN * 67 % 360))
         set -- "$@" -fill "hsl($hue,70%,45%)" -draw "rectangle 4,$y 170,$((y + 41))"
      fi
      set -- "$@" -fill "hsl($((row * 77 % 360)),60%,60%)" \
         -draw "rectangle 12,$((y + 6)) 43,$((y + 37))" \
         -draw "rectangle 52,$((y + 14)) $((80 + row * 37 % 80)),$((y + 26))"
      row=$((row + 1))
   done
   [ "$HOVER" -eq 0 ] || HOVER=$((HOVER - 1))
   magick "$@" "$out"
}
# The wheel leaves what the case says.
check_pointer() {
   case "$1" in
      wheel | wheelup) SCROLL=$WHEEL_SCROLL; HOVER=$WHEEL_HOVER ;;
   esac
}

# expect <name> <pixels the wheel scrolls> <pictures the hover stays for> <moving: yes or no> <pass or fail>
expect() {
   DRAWN=0
   SCROLL=0
   HOVER=0
   WHEEL_SCROLL=$2
   WHEEL_HOVER=$3
   MOVING=$4
   CHECK_FAILED=0
   check_dm_list_at_end wheel "$1" >"$WORK/out" 2>&1
   got=pass
   [ "$CHECK_FAILED" -eq 0 ] || got=fail
   if [ "$got" = "$5" ]; then
      echo "ok: $1: $got"
   else
      echo "FAIL: $1: $got, not $5: $(cat "$WORK/out")" >&2
      TEST_FAILED=1
   fi
}

expect "nothing moves" 0 0 no pass
expect "a hover that goes after a second" 0 3 no pass
expect "a hover that stays" 0 99 no pass
expect "a hover that stays, with a moving nameplate" 0 99 yes pass
expect "the list moves by its padding" 16 0 no pass
expect "the list moves by its padding under a hover" 16 99 yes pass
expect "the list scrolls" 150 0 no fail
expect "the list scrolls a row" 44 0 no fail
expect "the list scrolls under a hover" 150 99 yes fail

rm -r "$WORK"
if [ "$TEST_FAILED" -ne 0 ]; then
   echo "check-dm-hover-test failed" >&2
   exit 1
fi
echo "check-dm-hover-test passed"
