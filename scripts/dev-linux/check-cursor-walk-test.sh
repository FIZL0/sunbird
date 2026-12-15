# shellcheck shell=sh
# Offline test of how vimcord-check's cursor_walk opens its long channel for
# the held k (task B104), with no Discord: wtype, the window title,
# screenshots and the debug shell are stand-ins. The stand-in quick
# switcher can lose the typed "#name" on its first tries, as a switcher
# that is not ready yet does: Return then opens the top of its Previous
# Channels, as in T68's run (#dev-announcements opened). The check must try
# again and open the long channel, or fail after 3 tries, and end back in
# the walk's channel when it gives up.
# Run: sh scripts/dev-linux/check-cursor-walk-test.sh
# CHECK_WALK_FILE runs it against another copy of check-cursor-walk.sh.

REPO=$(cd "$(dirname "$0")/../.." && pwd)
# shellcheck source=check-lib.sh
. "$REPO/scripts/dev-linux/check-lib.sh"
# shellcheck source=check-cursor-walk.sh
. "${CHECK_WALK_FILE:-$REPO/scripts/dev-linux/check-cursor-walk.sh}"

TEST_FAILED=0
WALK="#walk | Home - Discord"
LONG="#long-chat | Srv - Discord"
OTHER="#dev-announcements | Other - Discord"
DECOY="#decoy-chat | Other - Discord"

# fake_reset <how many typed names the switcher loses>: the walk's channel
# open, #dev-announcements the switcher's most recent other channel.
fake_reset() {
   TITLE=$WALK
   PREV=$OTHER
   SWITCHER=0
   SEARCH=""
   LOSE=$1
   CHECK_FAILED=0
   # The message box's text, and whether a Return sent it (task T95).
   BOX=""
   SENT=0
}

# Opens title $1; the one open before becomes the most recent.
fake_open() {
   PREV=$TITLE
   TITLE=$1
}

fake_key() {
   case "$1" in
      # Ctrl+K closes a switcher that is open, as Discord's does (task T95).
      ctrl+k)
         if [ "$SWITCHER" -eq 1 ]; then
            SWITCHER=0
         else
            SWITCHER=1
         fi
         SEARCH=""
         ;;
      # With no switcher, typing goes to the message box (task T95).
      text:*)
         if [ "$SWITCHER" -eq 0 ]; then
            BOX="$BOX${1#text:}"
         elif [ "$LOSE" -gt 0 ]; then
            LOSE=$((LOSE - 1))
         else
            SEARCH=${1#text:}
         fi
         ;;
      Return)
         if [ "$SWITCHER" -eq 1 ]; then
            SWITCHER=0
            case "$SEARCH" in
               "") fake_open "$PREV" ;;
               "#long-chat") fake_open "$LONG" ;;
               "#decoy-chat") fake_open "$DECOY" ;;
               # A name no channel has opens nothing and leaves the
               # switcher open, as live; FAKE_UNKNOWN_OPENS=1 opens its
               # most recent channel instead (task T95).
               *)
                  if [ "${FAKE_UNKNOWN_OPENS:-0}" = 1 ]; then
                     fake_open "$PREV"
                  else
                     SWITCHER=1
                  fi
                  ;;
            esac
         elif [ -n "$BOX" ]; then
            SENT=1
            BOX=""
         fi
         ;;
      BackSpace) [ "$SWITCHER" -eq 1 ] || BOX=${BOX%?} ;;
      # FAKE_ESCAPE_KEEPS=1: Escape leaves the switcher open, as live after
      # a Return that opened nothing (task T95).
      Escape) [ "${FAKE_ESCAPE_KEEPS:-0}" = 1 ] || SWITCHER=0 ;;
   esac
}

check_keys() {
   mods=""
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
            fake_key "$mods$2"
            shift 2
            ;;
         -s | -d)
            shift 2
            ;;
         *)
            fake_key "text:$1"
            shift
            ;;
      esac
   done
}

check_title() { echo "$TITLE"; }
check_shot() { echo "$TITLE $SWITCHER $SEARCH"; }
check_snap() { :; }
check_alive() { :; }
check_wait_switcher() { [ "$SWITCHER" -eq 1 ]; }
# The message box, dimmed while the switcher is open.
check_box_shots() { echo "box:$BOX:$SWITCHER"; }
check_big_await() {
   case "$1" in
      *"const want"*) echo "ok decoy-chat" ;;
      *) echo "ok long-chat Srv" ;;
   esac
}
sleep() { :; }

# test_open <what> <names lost> <0 when it must open the long channel, 1
# when it must give up>
test_open() {
   fake_reset "$2"
   out=$(check_walk_open_long 2>&1)
   status=$?
   # The subshell's state is lost: run it again here for the title.
   fake_reset "$2"
   check_walk_open_long >/dev/null 2>&1
   if [ "$SENT" -ne 0 ]; then
      echo "FAIL: $1: a Return sent the message box" >&2
      TEST_FAILED=1
      return
   fi
   case "$3" in
      0)
         if [ "$status" -ne 0 ] || [ "$TITLE" != "$LONG" ] || [ "$CHECK_FAILED" -ne 0 ] \
            || [ "$CHECK_WALK_LONG_FROM" != "$WALK" ]; then
            echo "FAIL: $1: the long channel did not open (status $status, check failed $CHECK_FAILED)" >&2
            printf '%s\n' "$out" | sed 's/^/   | /' >&2
            TEST_FAILED=1
            return
         fi
         # The live check's pass reads no such line (task B104).
         if printf '%s\n' "$out" | grep -q 'the long channel did not open'; then
            echo "FAIL: $1: opened, but says the long channel did not open" >&2
            TEST_FAILED=1
            return
         fi
         ;;
      1)
         if [ "$status" -eq 0 ] || [ "$TITLE" != "$WALK" ] || [ "$CHECK_FAILED" -ne 1 ]; then
            echo "FAIL: $1: did not give up, back in the walk's channel, with the check failed (status $status, check failed $CHECK_FAILED)" >&2
            printf '%s\n' "$out" | sed 's/^/   | /' >&2
            TEST_FAILED=1
            return
         fi
         ;;
   esac
   if ! printf '%s\n' "$out" | grep -q 'the long channel: #long-chat'; then
      echo "FAIL: $1: the picked channel's name is not printed" >&2
      TEST_FAILED=1
      return
   fi
   echo "ok: $1"
}

test_open "the switcher takes the name at once" 0 0
test_open "the first try's name is lost (T68: #dev-announcements opened)" 1 0
test_open "the first two tries' names are lost" 2 0
test_open "every try's name is lost" 5 1

# CHECK_WALK_LOSE_FIRST=1 (task T88): the first try types a decoy's name,
# opens it, goes back and opens the long channel on try 2.
CHECK_WALK_LOSE_FIRST=1
test_open "CHECK_WALK_LOSE_FIRST: the first try opens the decoy" 0 0
fake_reset 0
lose_out=$(check_walk_open_long 2>&1)
for want in "the first try types #decoy-chat" "this try opened another channel" "try 2"; do
   if ! printf '%s\n' "$lose_out" | grep -q "$want"; then
      echo "FAIL: CHECK_WALK_LOSE_FIRST: no '$want' line" >&2
      printf '%s\n' "$lose_out" | sed 's/^/   | /' >&2
      TEST_FAILED=1
   fi
done

# CHECK_WALK_LOSE_FIRST=nothing (task T95): the first try types a name no
# channel has, opens nothing, presses Escape and opens the long channel on
# try 2.
CHECK_WALK_LOSE_FIRST=nothing
test_open "CHECK_WALK_LOSE_FIRST=nothing: the first try opens nothing" 0 0
fake_reset 0
lose_out=$(check_walk_open_long 2>&1)
for want in "the first try types #zqxjvkzqxjvk" "this try opened nothing" "try 2"; do
   if ! printf '%s\n' "$lose_out" | grep -q "$want"; then
      echo "FAIL: CHECK_WALK_LOSE_FIRST=nothing: no '$want' line" >&2
      printf '%s\n' "$lose_out" | sed 's/^/   | /' >&2
      TEST_FAILED=1
   fi
done
# A first try that opens another channel instead does not check the
# branch asked for: the check fails.
FAKE_UNKNOWN_OPENS=1
fake_reset 0
check_walk_open_long >/dev/null 2>&1
if [ "$CHECK_FAILED" -ne 1 ] || [ "$TITLE" != "$LONG" ]; then
   echo "FAIL: CHECK_WALK_LOSE_FIRST=nothing: a first try that opened another channel did not fail the check (check failed $CHECK_FAILED)" >&2
   TEST_FAILED=1
else
   echo "ok: CHECK_WALK_LOSE_FIRST=nothing: a first try that opened another channel fails the check"
fi
FAKE_UNKNOWN_OPENS=0

# Live, Escape left the switcher open after the try that opened nothing
# (task T95): the next Ctrl+K closed it, the name went into the message
# box and Return sent it. The check closes the switcher with Ctrl+K.
FAKE_ESCAPE_KEEPS=1
fake_reset 0
lose_out=$(check_walk_open_long 2>&1)
fake_reset 0
check_walk_open_long >/dev/null 2>&1
if [ "$SENT" -ne 0 ] || [ "$TITLE" != "$LONG" ] || [ "$CHECK_FAILED" -ne 0 ] \
   || ! printf '%s\n' "$lose_out" | grep -q "Escape left the quick switcher open"; then
   echo "FAIL: CHECK_WALK_LOSE_FIRST=nothing, Escape keeps the switcher: sent $SENT, check failed $CHECK_FAILED, title $TITLE" >&2
   printf '%s\n' "$lose_out" | sed 's/^/   | /' >&2
   TEST_FAILED=1
else
   echo "ok: CHECK_WALK_LOSE_FIRST=nothing, Escape keeps the switcher: Ctrl+K closes it, the long channel opens"
fi
FAKE_ESCAPE_KEEPS=0

# The long channel open already (task B123): the asked retry still runs,
# from the switcher's most recent other channel, and the walk ends there.
fake_reset 0
TITLE=$LONG
PREV=$WALK
open_out=$(check_walk_open_long 2>&1)
fake_reset 0
TITLE=$LONG
PREV=$WALK
check_walk_open_long >/dev/null 2>&1
if [ "$TITLE" != "$LONG" ] || [ "$CHECK_FAILED" -ne 0 ] || [ "$CHECK_WALK_LONG_FROM" != "$WALK" ] \
   || ! printf '%s\n' "$open_out" | grep -q "this try opened nothing" \
   || printf '%s\n' "$open_out" | grep -q "open already"; then
   echo "FAIL: CHECK_WALK_LOSE_FIRST=nothing, the long channel open already: check failed $CHECK_FAILED, from '$CHECK_WALK_LONG_FROM'" >&2
   printf '%s\n' "$open_out" | sed 's/^/   | /' >&2
   TEST_FAILED=1
else
   echo "ok: CHECK_WALK_LOSE_FIRST=nothing, the long channel open already: it leaves it, then the retry runs"
fi
FAKE_ESCAPE_KEEPS=1
CHECK_WALK_LOSE_FIRST=0

# A try that starts with the switcher still open: Ctrl+K closes it and the
# name goes into the message box. No Return; the box is emptied.
fake_reset 0
CHECK_WALK_BOX_EMPTY=$(check_box_shots)
SWITCHER=1
guard_out=$(check_walk_switch_to long-chat Srv "$WALK" 2>&1)
fake_reset 0
CHECK_WALK_BOX_EMPTY=$(check_box_shots)
SWITCHER=1
check_walk_switch_to long-chat Srv "$WALK" >/dev/null 2>&1
guard_status=$?
if [ "$guard_status" -ne 1 ] || [ "$SENT" -ne 0 ] || [ -n "$BOX" ] || [ "$CHECK_FAILED" -ne 0 ] \
   || [ "$CHECK_WALK_SWITCH_OPENED" != box ] \
   || ! printf '%s\n' "$guard_out" | grep -q "the name went into the message box"; then
   echo "FAIL: the name in the message box: status $guard_status, sent $SENT, box '$BOX', check failed $CHECK_FAILED" >&2
   printf '%s\n' "$guard_out" | sed 's/^/   | /' >&2
   TEST_FAILED=1
else
   echo "ok: a name typed into the message box is not sent, and the box is emptied"
fi
# A draft in the box stays: only the typed name is taken out.
fake_reset 0
BOX=draft
CHECK_WALK_BOX_EMPTY=$(check_box_shots)
SWITCHER=1
check_walk_switch_to long-chat Srv "$WALK" >/dev/null 2>&1
if [ "$SENT" -ne 0 ] || [ "$BOX" != draft ] || [ "$CHECK_FAILED" -ne 0 ]; then
   echo "FAIL: a draft in the message box: sent $SENT, box '$BOX', check failed $CHECK_FAILED" >&2
   TEST_FAILED=1
else
   echo "ok: a draft in the message box stays when the typed name is taken out"
fi
FAKE_ESCAPE_KEEPS=0

if [ "$TEST_FAILED" -ne 0 ]; then
   echo "check-cursor-walk-test failed" >&2
   exit 1
fi
echo "check-cursor-walk-test passed"
