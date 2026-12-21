# shellcheck shell=sh
# Offline test of the look area's member list step (task B157), with no
# Discord: check_look_side_panels must take only a server channel's window
# title ("#name | server - Discord") for one, never a DM's or a group DM's
# whose name holds " | ".
# Run: sh scripts/dev-linux/check-look-server-test.sh

REPO=$(cd "$(dirname "$0")/../.." && pwd)
# shellcheck source=check-lib.sh
. "$REPO/scripts/dev-linux/check-lib.sh"
# shellcheck source=check-look.sh
. "$REPO/scripts/dev-linux/check-look.sh"

# The stand-in: START is the title of the place the check starts in, g t
# goes to a server channel (or to OTHER, when a case sets it), g T back.
check_title() {
   if [ "$SERVERS" -eq 0 ]; then
      echo "$START"
   else
      echo "${OTHER:-#general | Srv - Discord}"
   fi
}
check_look_move() {
   case "$1" in
      "g t:"*) SERVERS=$((SERVERS + 1)) ;;
      "g T:"*) SERVERS=$((SERVERS - 1)) ;;
   esac
}
check_look_side() { echo "$1 looked for in: $(check_title)"; }
check_look_dm_profile() { :; }
check_honeypot_moved() { return 1; }
check_fail() { echo "failed: $1"; }

TEST_FAILED=0
# test_case <what> <the title it starts in> <the title after g t, or empty
# for a server channel's> <the output wanted>
test_case() {
   START=$2
   OTHER=$3
   SERVERS=0
   out=$(check_look_side_panels 2>&1; echo "g t left over: $SERVERS")
   want="$4
g t left over: 0"
   if [ "$out" = "$want" ]; then
      echo "ok: $1"
   else
      echo "FAIL: $1: got '$out', not '$want'" >&2
      TEST_FAILED=1
   fi
}

in_server="member list looked for in: #general | Srv - Discord"
test_case "a server channel" "#lobby | Other - Discord" "" \
   "member list looked for in: #lobby | Other - Discord"
test_case "a DM" "@Dana - Discord" "" "$in_server"
test_case "a DM whose name holds ' | '" "@Dana | away - Discord" "" "$in_server"
test_case "a group DM whose name holds ' | '" "Dana | Lee - Discord" "" "$in_server"
test_case "only DMs whose names hold ' | '" "@Dana | away - Discord" "@Lee | busy - Discord" \
   "failed: no server channel to show the member list in after 4 g t"

if [ "$TEST_FAILED" -ne 0 ]; then
   echo "check-look-server-test failed" >&2
   exit 1
fi
echo "check-look-server-test passed"
