# shellcheck shell=sh
# Offline test of how vimcord-check's cursor_walk reads what comes late
# under load, with no Discord: the log is a stand-in, and time passes only
# in the stand-in sleep.
# - check_walk_quiet (task B114): moves Discord logs after check_step's
#   1.5 s are waited for, so the burst's ids are read whole.
# Run: sh scripts/dev-linux/check-cursor-walk-late-test.sh
# CHECK_WALK_FILE runs it against another copy of check-cursor-walk.sh.

REPO=$(cd "$(dirname "$0")/../.." && pwd)
# shellcheck source=check-lib.sh
. "$REPO/scripts/dev-linux/check-lib.sh"
# shellcheck source=check-cursor-walk.sh
. "${CHECK_WALK_FILE:-$REPO/scripts/dev-linux/check-cursor-walk.sh}"

TEST_FAILED=0
WORK=$(mktemp -d "${TMPDIR:-/tmp}/check-cursor-walk-late-test.XXXXXX")
LOG="$WORK/discord.log"

# The stand-ins: each sleep is one tick. LATE_AT ticks in, the log gains
# LATE_LINES more cursor lines.
TICK=0
LATE_AT=0
LATE_LINES=""
sleep() {
   TICK=$((TICK + 1))
   if [ "$TICK" -eq "$LATE_AT" ] && [ -n "$LATE_LINES" ]; then
      printf '%s\n' "$LATE_LINES" >>"$LOG"
   fi
}

fail() {
   echo "FAIL: $*" >&2
   TEST_FAILED=1
}

# test_quiet <what> <ticks until the late line, 0 for none>: a burst of
# three k moves, the third logged late. The ids read after the wait must
# hold all three.
test_quiet() {
   printf '%s\n' "[vimcord] message cursor: k on 30" "[vimcord] message cursor: k on 20" >"$LOG"
   TICK=0
   LATE_AT="$2"
   LATE_LINES="[vimcord] message cursor: k on 10"
   out=$(check_walk_quiet "the fast burst up" 2>&1; echo "ids: $(check_walk_ids k 1 | tr '\n' ' ')")
   want="ids: 30 20 10 "
   [ "$2" -eq 0 ] && want="ids: 30 20 "
   if ! printf '%s\n' "$out" | grep -q "^$want\$"; then
      fail "$1: read $(printf '%s\n' "$out" | grep '^ids:'), not $want"
      return
   fi
   if [ "$2" -gt 0 ] && ! printf '%s\n' "$out" | grep -q "moved the cursor 1 more times after check_step's wait"; then
      fail "$1: no NOTE of the late move"
      return
   fi
   echo "ok: $1"
}

test_quiet "every move logged in time" 0
test_quiet "the burst's last move logged 0.8 s after check_step's wait" 4
test_quiet "the burst's last move logged just before 1 s of quiet" 5

# A log that never goes quiet: a new cursor line every tick. The wait ends
# after 5 s and says the check may miss moves.
: >"$LOG"
TICK=0
sleep() {
   TICK=$((TICK + 1))
   echo "[vimcord] message cursor: k on $((1000 - TICK))" >>"$LOG"
}
out=$(check_walk_quiet "the fast burst up" 2>&1; echo "ticks $TICK")
if ! printf '%s\n' "$out" | grep -q '^ticks 25$' || ! printf '%s\n' "$out" | grep -q 'still moved 5 s after'; then
   fail "a busy log: the wait did not end after 5 s with a NOTE ($(printf '%s\n' "$out" | grep '^ticks'))"
else
   echo "ok: a busy log ends the wait after 5 s, with a NOTE"
fi

rm -r "$WORK"
if [ "$TEST_FAILED" -ne 0 ]; then
   echo "check-cursor-walk-late-test failed" >&2
   exit 1
fi
echo "check-cursor-walk-late-test passed"
