# shellcheck shell=sh
# Offline test that vimcord-check presses Return in the quick switcher, and
# clicks beside it, only while it is open (task B159b), with no Discord:
# wtype, the pointer, the window title, the screen and the debug shell are
# stand-ins. It runs every place that opens the switcher for a Return or that
# click, with a switcher that never opens although the screen changes, that
# cannot be read, that stops opening after the first time, and that opens.
# A Return or a click with none open fails, and the check must end there.
# Run: sh scripts/dev-linux/check-switcher-return-test.sh
# CHECK_REPO runs it against another checkout's scripts.

HERE=$(cd "$(dirname "$0")/../.." && pwd)
REPO="${CHECK_REPO:-$HERE}"
WORK=$(mktemp -d "${TMPDIR:-/tmp}/check-switcher-return-test.XXXXXX")
trap 'rm -f "$WORK/sent" "$WORK/shots" "$WORK/title" "$WORK/up" "$WORK/opens" "$WORK/stuck"; rmdir "$WORK"' EXIT
# shellcheck source=vimcord-check.sh
. "$REPO/scripts/dev-linux/vimcord-check.sh"

TEST_FAILED=0
WALK="#walk | Home - Discord"
LONG="#long-chat | Srv - Discord"
OTHER="#other | Srv - Discord"

# --- The stand-in Discord -------------------------------------------------

# State is in files, as the check reads it in subshells. up is there while
# the switcher is open; opens is how many more times it opens.
fake_switcher() {
   fake_left=$(cat "$WORK/opens")
   [ "$fake_left" -gt 0 ] || return 0
   echo $((fake_left - 1)) >"$WORK/opens"
   : >"$WORK/up"
}

fake_key() {
   case "$1" in
      ctrl+k | "space space" | "space f")
         if [ -e "$WORK/up" ]; then
            rm -f "$WORK/up"
         else
            fake_switcher
         fi
         ;;
      # Live, Escape can leave it open after a Return that opened nothing.
      Escape) [ -e "$WORK/stuck" ] || rm -f "$WORK/up" ;;
      Return)
         if [ -e "$WORK/up" ]; then
            echo "Return in the switcher" >>"$WORK/sent"
            if [ -e "$WORK/stuck" ]; then
               # Opens nothing, once.
               [ "$(wc -l <"$WORK/sent")" -gt 1 ] || return 0
               rm -f "$WORK/stuck"
            fi
            rm -f "$WORK/up"
            # Its top row: the channel open before, or the typed name's.
            case "$SEARCH $(cat "$WORK/title")" in
               "#long-chat "*) echo "$LONG" ;;
               *" $WALK") echo "$OTHER" ;;
               *) echo "$WALK" ;;
            esac >"$WORK/title.new"
            mv "$WORK/title.new" "$WORK/title"
         else
            echo "BARE Return" >>"$WORK/sent"
         fi
         SEARCH=""
         ;;
   esac
}

check_keys() {
   mods=""
   last=""
   while [ $# -gt 0 ]; do
      case "$1" in
         -M)
            mods="$mods$2+"
            shift 2
            ;;
         -m)
            mods=""
            shift 2
            ;;
         -k)
            case "$last $2" in
               "space space" | "space f")
                  fake_key "$last $2"
                  last=""
                  ;;
               *)
                  fake_key "$mods$2"
                  last=$2
                  ;;
            esac
            shift 2
            ;;
         -s | -d | -P | -p) shift 2 ;;
         *)
            if [ -e "$WORK/up" ]; then
               SEARCH=$1
            else
               echo "BARE text" >>"$WORK/sent"
            fi
            shift
            ;;
      esac
   done
}
check_pointer() {
   if [ -e "$WORK/up" ]; then
      echo "click beside the switcher" >>"$WORK/sent"
      rm -f "$WORK/up"
   else
      echo "BARE click" >>"$WORK/sent"
   fi
}
check_switcher_open() {
   if [ "$UNREADABLE" = 1 ]; then
      echo "an unreadable screen"
   elif [ -e "$WORK/up" ]; then
      echo open
   fi
}
check_title() { cat "$WORK/title"; }
# Every shot differs, as with a GIF or a new message: a changed screen is no
# proof of an open switcher.
check_shot() {
   echo >>"$WORK/shots"
   wc -l <"$WORK/shots"
}
check_main() { check_shot; }
# Only the check from before the fix calls it (CHECK_REPO).
check_wait_switcher() { return 0; }
check_box_shots() { echo box; }
check_mode_block() { echo NORMAL; }
check_search_open() { :; }
check_snap() { :; }
check_alive() { :; }
sleep() { :; }
check_big_await() { echo "ok long-chat Srv"; }
# The held keys themselves are check-cursor-walk-*-test.sh's.
check_cursor_hold_key() { CHECK_HOLD_MOVED=5; }
check_walk_quiet() { :; }
swaymsg() { :; }

# --- The places -----------------------------------------------------------

place_open_channel() { check_open_channel; }
place_open_stuck() {
   : >"$WORK/stuck"
   check_open_channel
}
place_steps() { check_switcher_steps; }
place_click() { check_switcher_clicked_away; }
place_long() { check_walk_open_long; }
# The long channel is open already and a retry is asked for: it leaves first.
place_leave_long() {
   echo "$LONG" >"$WORK/title"
   CHECK_WALK_LOSE_FIRST=nothing
   check_walk_open_long
}
# The first try's decoy opens another channel, and the check goes back.
place_long_back() { check_walk_switch_to long-chat Srv "$WALK" decoy; }
place_hold_end() { check_cursor_hold_steps; }

# test_place <what> <times the switcher opens> <1: the screen cannot be
# read> <ends: yes when the check must stop there> <least Returns and clicks
# with the switcher open> <the place's function>
test_place() {
   echo "$WALK" >"$WORK/title"
   echo "$2" >"$WORK/opens"
   UNREADABLE=$3
   : >"$WORK/sent"
   : >"$WORK/shots"
   rm -f "$WORK/up" "$WORK/stuck"
   out=$(CHECK_FAILED=0; SEARCH=""; CHECK_WALK_LOSE_FIRST=0; CHECK_WALK_ABOVE=""; "$6" 2>&1; echo "the check goes on")
   why=""
   if grep -q BARE "$WORK/sent"; then
      why="sent with no switcher open: $(grep BARE "$WORK/sent" | tr '\n' ',')"
   fi
   guided=$(grep -vc BARE "$WORK/sent")
   [ "$guided" -ge "$5" ] || why="$why; $guided Returns or clicks with the switcher open, not $5"
   case "$4 $out" in
      "yes "*"the check goes on"*) why="$why; the check went on" ;;
      "yes "*"the quick switcher is not open"*) ;;
      "yes "*) why="$why; no line says the switcher is not open" ;;
      "no "*"FAIL: "*) why="$why; a FAIL line" ;;
      "no "*"the check goes on"*) ;;
      "no "*) why="$why; the check stopped" ;;
   esac
   if [ -n "$why" ]; then
      echo "FAIL $1: $why" >&2
      TEST_FAILED=1
   else
      echo "ok $1"
   fi
}

for place in place_open_channel place_steps place_click place_long place_leave_long place_long_back place_hold_end; do
   test_place "$place: the switcher never opens" 0 0 yes 0 "$place"
   test_place "$place: the screen cannot be read" 99 1 yes 0 "$place"
done
# check_switcher_steps opens it four times before its first Return: with
# Space Space, Ctrl+K and Space f, and for the click.
test_place "place_steps: no switcher for the click" 3 0 yes 0 place_steps
test_place "place_steps: no switcher for the first Return" 4 0 yes 1 place_steps
test_place "place_steps: no switcher for the second Return" 5 0 yes 2 place_steps
test_place "place_long_back: no switcher to go back with" 1 0 yes 1 place_long_back
test_place "place_leave_long: no switcher after leaving" 1 0 yes 1 place_leave_long
test_place "place_hold_end: no switcher to go back with" 1 0 yes 1 place_hold_end
test_place "place_open_channel: the switcher opens" 99 0 no 1 place_open_channel
test_place "place_open_stuck: Escape leaves the switcher open, the second try opens a channel" 99 0 no 2 place_open_stuck
test_place "place_steps: the switcher opens" 99 0 no 3 place_steps
test_place "place_click: the switcher opens" 99 0 no 1 place_click
test_place "place_long: the switcher opens" 99 0 no 1 place_long
test_place "place_long_back: the switcher opens" 99 0 no 2 place_long_back
test_place "place_hold_end: the switcher opens" 99 0 no 2 place_hold_end

if [ "$TEST_FAILED" -ne 0 ]; then
   echo "check-switcher-return-test failed" >&2
   exit 1
fi
echo "check-switcher-return-test passed"
