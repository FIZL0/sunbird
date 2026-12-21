# shellcheck shell=sh
# Offline test that vimcord-check's insert_keys area, run alone, leaves a
# draft in the person's message box alone (task B166), with no Discord:
# wtype, the read of the box and time are stand-ins. When the box holds text
# or cannot be read, the area must end the check with a failure and send no
# key at all. When it reads empty, the steps run and empty the box after.
# How the box is read has its own test, check-box-draft-test.sh.
# Run: sh scripts/dev-linux/check-insert-keys-draft-test.sh
# CHECK_REPO=<checkout> tests another checkout's scripts.

REPO=${CHECK_REPO:-$(cd "$(dirname "$0")/../.." && pwd)}
WORK=$(mktemp -d "${TMPDIR:-/tmp}/check-insert-keys-draft-test.XXXXXX")
# shellcheck source=check-lib.sh
. "$REPO/scripts/dev-linux/check-lib.sh"
# shellcheck source=check-box.sh
. "$REPO/scripts/dev-linux/check-box.sh"
# shellcheck source=check-insert-keys.sh
. "$REPO/scripts/dev-linux/check-insert-keys.sh"

# Every key sent and every read of the box, in order.
check_keys() {
   mods=""
   while [ $# -gt 0 ]; do
      case "$1" in
         -M) mods="$mods$2+" ;;
         -m) mods="" ;;
         -k) printf ' %s' "$mods$2" >>"$WORK/sent" ;;
      esac
      shift 2
   done
}

# Answers with READS' next number (0 text, 1 empty, 2 cannot be read), and
# with its last one from then on.
check_box_has_text() {
   printf ' READ' >>"$WORK/sent"
   answer=${READS%% *}
   READS=${READS#* }
   return "$answer"
}
check_clipboard() { echo ab; }
wl-paste() { :; }
check_snap() { :; }
check_alive() { :; }
sleep() { :; }

TEST_FAILED=0
# run_area <reads>: runs the area. Sets sent and ended ("stopped" when the
# area ended the check, else "went on"), with said holding what it printed.
run_area() {
   : >"$WORK/sent"
   READS=$1
   CHECK_FAILED=0
   ended=stopped
   said=$( (check_insert_keys_steps && echo "area went on") 2>&1)
   case "$said" in *"area went on"*) ended="went on" ;; esac
   sent=$(cat "$WORK/sent")
}

# test_case <case> <problem, or empty>
test_case() {
   if [ -z "$2" ]; then
      echo "ok $1"
   else
      echo "FAIL $1: $2"
      TEST_FAILED=1
   fi
}

# test_left_alone <case> <reads> <what is sent and read>
test_left_alone() {
   run_area "$2"
   problem=""
   case "$said" in *FAIL:*) ;; *) problem="it said no FAIL" ;; esac
   [ "$ended" = stopped ] || problem="the check went on"
   [ "$sent" = "$3" ] || problem="sent$sent"
   test_case "$1" "$problem"
}
test_left_alone "the box holds text" "0" " READ"
test_left_alone "the box holds text, seen only in the second read" "1 0" " READ READ"
test_left_alone "the box cannot be read" "2" " READ"

run_area "1"
problem=""
[ "$ended" = "went on" ] || problem="the check stopped"
case "$sent" in
   " READ READ i a b Escape "*" i ctrl+a BackSpace Escape") ;;
   *) problem="sent$sent" ;;
esac
test_case "an empty box: typed in, and emptied after" "$problem"

rm -r "$WORK"
if [ "$TEST_FAILED" -ne 0 ]; then
   echo "check-insert-keys-draft-test failed" >&2
   exit 1
fi
echo "check-insert-keys-draft-test passed"
