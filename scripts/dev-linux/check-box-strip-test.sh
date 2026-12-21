# shellcheck shell=sh
# Offline test of the strip vimcord-check compares for the message box
# (CHECK_BOX, task T113), with no Discord: wtype, grim and time are
# stand-ins. The stand-in window is a DM, 1280 wide: the profile panel, from
# x PANEL_X on, looks different in every grab, and so does what lies above
# and below the message box. The box itself changes only with its text. The
# box checks must see the text's whole height and nothing outside the box.
# Run: sh scripts/dev-linux/check-box-strip-test.sh

REPO=$(cd "$(dirname "$0")/../.." && pwd)
WORK=$(mktemp -d "${TMPDIR:-/tmp}/check-box-strip-test.XXXXXX")
# The rows below are those of a window 800 high.
VIMCORD_CHECK_H=800
# shellcheck source=check-lib.sh
. "$REPO/scripts/dev-linux/check-lib.sh"
# shellcheck source=check-box.sh
. "$REPO/scripts/dev-linux/check-box.sh"

# Where a DM's profile panel starts (seen live, task B126a), and where the
# box's typed text starts and one letter of it ends.
PANEL_X=969
TEXT_X=440
TEXT_END=450
# The rows of the text and of the box's inside (measured live, task T113).
TEXT_TOP=726
TEXT_BOTTOM=743
BOX_TOP=707
BOX_BOTTOM=762

INSERT=0
BOXTEXT=""
: >"$WORK/grabs"

# grim -g "X,Y WxH" -: what the strip covers of the box's text, the panel
# and what is above and below the box. Grabs are counted in a file, as they
# run in subshells.
grim() {
   echo grab >>"$WORK/grabs"
   left=${2%%,*}
   size=${2#* }
   right=$((left + ${size%x*}))
   top=${2%% *}
   top=${top#*,}
   bottom=$((top + ${size#*x} - 1))
   [ "$left" -le "$TEXT_X" ] && [ "$right" -ge "$TEXT_END" ] \
      && [ "$top" -le "$TEXT_TOP" ] && [ "$bottom" -ge "$TEXT_BOTTOM" ] && echo "box:$BOXTEXT"
   [ "$top" -lt "$BOX_TOP" ] && echo "above:$(wc -l <"$WORK/grabs")"
   [ "$bottom" -gt "$BOX_BOTTOM" ] && echo "below:$(wc -l <"$WORK/grabs")"
   [ "$right" -gt "$PANEL_X" ] && echo "panel:$(wc -l <"$WORK/grabs")"
   return 0
}

# i types, Escape stops, Ctrl+A BackSpace empties the box, and in INSERT
# any other key lands in it. LEAK=1 lets NORMAL's keys land there too.
LEAK=0
check_keys() {
   while [ $# -gt 0 ]; do
      case "$1" in
         -k)
            case "$2" in
               Escape) INSERT=0 ;;
               BackSpace) BOXTEXT="" ;;
               i) [ "$INSERT" -eq 1 ] && BOXTEXT="${BOXTEXT}i" || INSERT=1 ;;
               *) [ "$INSERT$LEAK" != 00 ] && BOXTEXT="$BOXTEXT$2" ;;
            esac
            ;;
      esac
      shift 2
   done
   return 0
}
check_snap() { :; }
check_alive() { :; }
sleep() { :; }
# Reading the box for a draft (task B158) has its own test,
# check-box-draft-test.sh: here it only looks at BOXTEXT, and never at the
# real clipboard.
check_box_has_text() { [ -n "$BOXTEXT" ]; }
check_box_reads_q() { [ "$BOXTEXT" = q ]; }

TEST_FAILED=0
# test_case <case> <wanted CHECK_FAILED>: judges the check just run.
test_case() {
   if [ "$CHECK_FAILED" -eq "$2" ]; then
      echo "ok $1"
   else
      echo "FAIL $1"
      TEST_FAILED=1
   fi
   CHECK_FAILED=0
   INSERT=0
   BOXTEXT=""
   LEAK=0
}

CHECK_FAILED=0
check_box_same "q in NORMAL" -k q
test_case "box_same: the box stays, the profile panel changes" 0

LEAK=1
check_box_same "q in NORMAL, typed into the box" -k q 2>/dev/null
test_case "box_same: fails when the box changes" 1

check_box_changes "i q" -k i -k q
test_case "box_changes: the box changes" 0

check_box_changes "q in NORMAL" -k q 2>/dev/null
test_case "box_changes: fails when only the profile panel changes" 1

check_box_probe || CHECK_FAILED=1
test_case "box_probe: finds the box in a DM" 0

[ "$(check_caret_looks)" -eq 1 ] || CHECK_FAILED=1
test_case "caret_looks: an empty box in NORMAL holds still" 0

rm -r "$WORK"
if [ "$TEST_FAILED" -ne 0 ]; then
   echo "check-box-strip-test failed" >&2
   exit 1
fi
echo "check-box-strip-test passed"
