# shellcheck shell=sh
# Offline test that vimcord-check never presses Return where Discord could
# send a draft with it (task B159c), with no Discord: wtype, the window title,
# the screen and time are stand-ins. In the stand-in, 1 and 2 pick a list
# pane, where Return opens a row and goes back to the messages pane; there,
# Return reaches the message box. The open steps run with a full and an
# empty box; the panels, list_hold and dm_ring steps run with pane keys that
# stop working after 0, 1, 2... of them, so each Return is once the one with
# its pane key lost. Any Return in the messages pane fails those.
# Run: sh scripts/dev-linux/check-bare-return-test.sh
# CHECK_SCRIPTS runs it against another copy of scripts/dev-linux.

REPO=$(cd "$(dirname "$0")/../.." && pwd)
SCRIPTS="${CHECK_SCRIPTS:-$REPO/scripts/dev-linux}"
WORK=$(mktemp -d "${TMPDIR:-/tmp}/check-bare-return-test.XXXXXX")
trap 'rm -f "$WORK"/*; rmdir "$WORK"' EXIT
LOG="$WORK/log"
: >"$LOG"
VIMCORD_CHECK_EFFECT_WAIT=0
for file in lib box panels open list-hold dm-ring bare-return; do
   # shellcheck source=/dev/null
   [ ! -f "$SCRIPTS/check-$file.sh" ] || . "$SCRIPTS/check-$file.sh"
done
PANELS_MAYBE_WAIT=0
CHECK_DIR="$WORK"

# --- The stand-in Discord -------------------------------------------------

# fake_reset <pane keys that work, then none does>
fake_reset() {
   PANE=messages
   PANE_KEYS=$1
   KEYS=0
   ROW=0
   PLACE=0
   NAME=start
   # Returns in the messages pane, and in a list pane.
   BARE=0
   LISTED=0
   CHECK_FAILED=0
}

fake_pane() {
   [ "$PANE_KEYS" -gt 0 ] || return 0
   PANE_KEYS=$((PANE_KEYS - 1))
   PANE=$1
}

fake_key() {
   KEYS=$((KEYS + 1))
   case "$1" in
      1) fake_pane servers ;;
      2) fake_pane channels ;;
      3 | Escape) PANE=messages ;;
      j) ROW=$((ROW + 1)) ;;
      Return)
         if [ "$PANE" = messages ]; then
            BARE=$((BARE + 1))
         else
            LISTED=$((LISTED + 1))
            [ "$PANE" = servers ] && NAME=$SERVERS_OPEN || NAME=Friends
            # Every other row of the server list is a server folder.
            [ "$PANE" = servers ] && [ $((ROW % 2)) -eq 1 ] || PLACE=$((PLACE + 1))
         fi
         PANE=messages
         ;;
   esac
}

check_keys() {
   while [ $# -gt 0 ]; do
      [ "$1" != -k ] || fake_key "$2"
      shift 2
   done
}

# The place open: its name by the pane whose Return opened it, and a number.
check_title() { echo "$NAME $PLACE"; }
check_pane_label() { echo "NORMAL $PANE"; }
check_bar() { echo "$PANE $KEYS"; }
check_bar_hints() { check_pane_label; }
check_dm_ring_pane() { check_pane_label; }
check_main() { echo "$KEYS"; }
check_snap() { :; }
check_alive() { :; }
sleep() { :; }
grim() { :; }
swaymsg() { :; }
panels_settle() { :; }
panels_moved() { :; }
check_open_side() { :; }
check_honeypot_title_moved() { :; }
check_honeypot_moved() { return 1; }
check_honeypot_leave() { :; }

# Steps with no Return of their own, and what only measures.
check_channel_keys() { :; }
check_side_pane_steps() { :; }
check_folder_back() { :; }
check_strip_learn() { :; }
check_strip_forget() { :; }
check_hold_key() { :; }
check_hold_at_end() { :; }
check_pane_jumps() { :; }
check_dm_open() { :; }
check_dm_list_at_end() { :; }
check_ring_scrolls() { :; }
check_pointer() { :; }
check_list_ring_moves() { :; }
check_walk_step() { check_step "$@"; }
check_dm_list_first_gg() { :; }
check_dm_ring_opens() { :; }

# The message box: BOX_READS holds what each look at it finds, in order, the
# last for good: text or empty, or unread when it cannot be read.
check_box_has_text() {
   # shellcheck disable=SC2086 # BOX_READS is a word list on purpose.
   set -- $BOX_READS
   [ $# -le 1 ] || BOX_READS="${BOX_READS#* }"
   case "$1" in
      text) return 0 ;;
      empty) return 1 ;;
      *) return 2 ;;
   esac
}

# --- The cases ------------------------------------------------------------

TEST_FAILED=0
# test_case <case> <problem, or empty>
test_case() {
   if [ -z "$2" ]; then
      echo "ok $1"
   else
      echo "FAIL $1: $2"
      TEST_FAILED=1
   fi
}

# fake_run <steps>...: runs them as dev-linux.sh does, and sets ENDED, BARE
# and LISTED to how they ended and the Returns they pressed.
fake_run() {
   ENDED=0
   (
      set -eu
      trap 'echo "$BARE $LISTED" >"$WORK/returns"' EXIT
      "$@"
   ) >"$WORK/said" 2>&1 || ENDED=$?
   read -r BARE LISTED <"$WORK/returns"
}

# test_open <case> <box reads> <Returns wanted> <ends the run: 1 or 0>
VIMCORD_CHECK_OPEN_TRIES=3
test_open() {
   fake_reset 0
   BOX_READS=$2
   fake_run check_open_steps
   problem=""
   [ "$BARE" -eq "$3" ] || problem="$BARE Returns pressed, wanted $3"
   [ "$ENDED" -eq "$4" ] || problem="$problem; ended with $ENDED, wanted $4"
   test_case "$1" "${problem#; }"
}
test_open "open: a full message box" text 0 1
test_open "open: text seen only by the second look" "empty text" 0 1
test_open "open: a message box that cannot be read" unread 0 1
test_open "open: text there after the first Return" "empty empty text" 1 1
test_open "open: an empty message box" empty 3 0

# test_panes <case> <what the server list opens> <last count of working pane keys> <steps>...: no
# Return in the messages pane however many pane keys work, the run ended
# when none does, and Returns pressed in the lists when all do.
test_panes() {
   panes_case=$1
   SERVERS_OPEN=$2
   panes_last=$3
   shift 3
   BOX_READS=text
   problem=""
   works=0
   while [ "$works" -le "$panes_last" ]; do
      fake_reset "$works"
      fake_run "$@"
      if [ "$BARE" -gt 0 ]; then
         problem="$problem; $BARE Returns in the messages pane when $works pane keys work"
      elif [ "$works" -eq 0 ] && [ "$ENDED" -eq 0 ]; then
         problem="$problem; went on with no pane key working"
      fi
      works=$((works + 1))
   done
   fake_reset 1000
   fake_run "$@"
   [ "$BARE" -eq 0 ] || problem="$problem; $BARE Returns in the messages pane when all pane keys work"
   [ "$LISTED" -gt 0 ] || problem="$problem; no Return in a list when all pane keys work"
   [ "$ENDED" -eq 0 ] || problem="$problem; ended with $ENDED when all pane keys work: $(grep FAIL "$WORK/said" | head -n 1)"
   test_case "$panes_case" "${problem#; }"
}
test_panes "panels" "#general | Srv" 12 check_pane_steps
test_panes "list_hold" "#general | Srv" 12 check_list_hold_steps
test_panes "dm_ring" "@pal" 6 check_dm_ring_steps

# The screen cannot be read in the servers pane: a failed picture must not
# pass as that pane's name. Runs the real check_pane_label.
grim() { [ "$PANE" = servers ] || echo "$PANE"; }
unreadable_steps() {
   # shellcheck source=/dev/null
   . "$SCRIPTS/check-bare-return.sh"
   check_dm_ring_steps
}
fake_reset 1000
SERVERS_OPEN="@pal"
fake_run unreadable_steps
problem=""
[ $((BARE + LISTED)) -eq 0 ] || problem="$((BARE + LISTED)) Returns pressed with no pane seen"
[ "$ENDED" -ne 0 ] || problem="$problem; went on"
test_case "the servers pane's bar cannot be read" "${problem#; }"

if [ "$TEST_FAILED" -ne 0 ]; then
   echo "check-bare-return-test failed" >&2
   exit 1
fi
echo "check-bare-return-test passed"
