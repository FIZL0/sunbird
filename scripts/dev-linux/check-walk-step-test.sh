# shellcheck shell=sh
# Offline test of vimcord-check's walk step (check_walk_step, task B119),
# with no Discord: wtype, screenshots and time are stand-ins. Discord
# panics while the walk runs (as the ArenaRef panic, B115, after g g): the
# log gains a 'panicked' line after the step's own wait and vimcord never
# logs the walk's end. The step must fail with "panic after" and keep the
# log and maps in VIMCORD_CHECK_PANICS, not report a walk that never ended.
# Run: sh scripts/dev-linux/check-walk-step-test.sh

REPO=$(cd "$(dirname "$0")/../.." && pwd)
WORK=$(mktemp -d "${TMPDIR:-/tmp}/check-walk-step-test.XXXXXX")
VIMCORD_CHECK_PANICS="$WORK/panics"
export VIMCORD_CHECK_PANICS
# shellcheck source=check-lib.sh
. "$REPO/scripts/dev-linux/check-lib.sh"
# shellcheck source=check-list-hold.sh
. "$REPO/scripts/dev-linux/check-list-hold.sh"

LOG="$WORK/discord.log"
: >"$LOG"
# A process that is alive, as Discord's pid.
DISCORD_PID=$$
CHECK_MAPS="stand-in maps line"
CHECK_FAILED=0
check_keys() { :; }
check_snap() { :; }
# Time passes only here: the third wait after the step's own is when
# Discord panics mid-walk.
SLEEPS=0
sleep() {
   SLEEPS=$((SLEEPS + 1))
   [ "$SLEEPS" -eq 4 ] && echo "thread 'main' panicked at arena.rs:257:14: stand-in" >>"$LOG"
   return 0
}

out=$(check_walk_step "g g in the DM list" -k g -k g 2>&1)
echo "$out" | sed 's/^/   | /'
failed=""
case "$out" in *"panic after"*) ;; *) failed="the step did not say 'panic after'" ;; esac
case "$out" in *"no end of the walk"*) failed="the step blamed the walk, not the panic" ;; esac
kept=$(find "$VIMCORD_CHECK_PANICS" -name '*-log.txt' 2>/dev/null | head -n 1)
if [ -z "$kept" ]; then
   failed="${failed:+$failed; }no log kept in VIMCORD_CHECK_PANICS"
elif ! grep -q panicked "$kept"; then
   failed="${failed:+$failed; }the kept log has no panic"
fi
[ -n "$(find "$VIMCORD_CHECK_PANICS" -name '*-maps.txt' 2>/dev/null)" ] \
   || failed="${failed:+$failed; }no maps kept in VIMCORD_CHECK_PANICS"
rm -r "$WORK"

if [ -n "$failed" ]; then
   echo "FAIL a panic mid-walk: $failed"
   echo "check-walk-step-test failed" >&2
   exit 1
fi
echo "ok a panic mid-walk"
echo "check-walk-step-test passed"
