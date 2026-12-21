# shellcheck shell=sh
# Offline test that vimcord-check types #name and presses Return only with
# the quick switcher open (task B159a), with no Discord: wtype, the window
# title, the screen and the debug shell are stand-ins. It runs both places
# that type a channel's name, check_honeypot_leave and
# check_big_server_hold_run, with a switcher that never opens although the
# screen changes, that cannot be seen, that opens late, and that closes once
# the name is typed. With none open no name and no Return may be sent, and
# the check must end there.
# Run: sh scripts/dev-linux/check-switcher-guard-test.sh

REPO=$(cd "$(dirname "$0")/../.." && pwd)
WORK=$(mktemp -d "${TMPDIR:-/tmp}/check-switcher-guard-test.XXXXXX")
trap 'rm -f "$WORK/keys" "$WORK/looks" "$WORK/shots" "$WORK/title"; rmdir "$WORK"' EXIT
# shellcheck source=check-lib.sh
. "$REPO/scripts/dev-linux/check-lib.sh"
# shellcheck source=check-big-server-hold.sh
. "$REPO/scripts/dev-linux/check-big-server-hold.sh"
# shellcheck source=check-honeypot.sh
. "$REPO/scripts/dev-linux/check-honeypot.sh"
# shellcheck source=check-switcher-guard.sh
. "$REPO/scripts/dev-linux/check-switcher-guard.sh"

TEST_FAILED=0

# --- The stand-in Discord -------------------------------------------------

# Every key and typed text, one a line. Return opens #general only when the
# name was typed with the switcher open.
check_keys() {
   while [ $# -gt 0 ]; do
      case "$1" in
         -M | -m | -s | -d) shift 2 ;;
         -k)
            echo "key $2" >>"$WORK/keys"
            if [ "$2" = Return ] && [ "$SWITCHER" != shut ]; then
               echo "#general | Srv - Discord" >"$WORK/title"
            fi
            shift 2
            ;;
         *)
            echo "text $1" >>"$WORK/keys"
            shift
            ;;
      esac
   done
}
check_title() { cat "$WORK/title"; }
# The screen changes after Ctrl+K whether the switcher opened or not (a new
# message, a popup), and check_wait_switcher says so.
check_shot() {
   echo >>"$WORK/shots"
   wc -l <"$WORK/shots"
}
check_wait_switcher() { return 0; }
check_snap() { :; }
check_alive() { :; }
sleep() { :; }
# SWITCHER: open; shut; unseen (no screenshot); late (open from the fourth
# look on); closes (open until the name is typed).
check_switcher_open() {
   echo >>"$WORK/looks"
   case "$SWITCHER" in
      open) echo open ;;
      unseen) echo "an unreadable screen" ;;
      late) [ "$(wc -l <"$WORK/looks")" -lt 4 ] || echo open ;;
      closes) grep -q '^text ' "$WORK/keys" || echo open ;;
   esac
}
check_honeypot_open() {
   case "$(check_title)" in
      "#do-not-type "*) echo "its name" ;;
      *) return 1 ;;
   esac
}
check_honeypot_pick() { echo "ok general Srv"; }
check_big_pick() { echo "50 20 5 4 2 1 general news Srv"; }
check_big_in_voice() { echo no; }
# big_server_hold's steps past the switcher are check-honeypot-test.sh's.
check_bar_changes() { return 1; }

# --- The cases ------------------------------------------------------------

# test_site <what> <switcher> <keys it must send, one a line> <ends: yes when
# the check must stop there> <the site's function>
test_site() {
   SWITCHER=$2
   echo "#do-not-type | Srv - Discord" >"$WORK/title"
   : >"$WORK/keys"
   : >"$WORK/looks"
   : >"$WORK/shots"
   out=$(CHECK_FAILED=0; "$5" 2>&1; echo "the check goes on")
   sent=$(grep -v '^key k$\|^key Escape$' "$WORK/keys")
   why=""
   [ "$sent" = "$3" ] || why="sent '$(echo "$sent" | tr '\n' ',')', not '$(echo "$3" | tr '\n' ',')'"
   case "$4 $out" in
      "yes "*"the check goes on"*) why="$why; the check went on" ;;
      "yes "*"FAIL: "*) ;;
      "yes "*) why="$why; no FAIL line" ;;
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

BOTH="text #general
key Return"
for site in check_honeypot_leave check_big_server_hold_run; do
   test_site "$site: the switcher never opens" shut "" yes "$site"
   test_site "$site: the screen cannot be read" unseen "" yes "$site"
   test_site "$site: the switcher closes once the name is typed" closes "text #general" yes "$site"
   test_site "$site: the switcher is open" open "$BOTH" no "$site"
   test_site "$site: the switcher opens late" late "$BOTH" no "$site"
done

if [ "$TEST_FAILED" -ne 0 ]; then
   echo "check-switcher-guard-test failed" >&2
   exit 1
fi
echo "check-switcher-guard-test passed"
