# shellcheck shell=sh
# Offline test of how vimcord-check's cursor_walk measures a held j or k
# against its key repeats (task B126a), with no Discord: the log is made up.
# - check_hold_count: presses, moves and the longest gap of a stamped log.
# - check_hold_judge: fails under 9 moves in 10 repeats, or a gap over
#   100 ms, however many messages the moves went.
# - check_hold_top: when a k reached the oldest message Discord has loaded.
# - check_hold_stamps: each move that comes into the log is stamped once,
#   with the time it came, and nothing from before.
# Run: sh scripts/dev-linux/check-cursor-walk-repeats-test.sh
# CHECK_WALK_FILE runs it against another copy of check-cursor-walk.sh.

REPO=$(cd "$(dirname "$0")/../.." && pwd)
# shellcheck source=check-lib.sh
. "$REPO/scripts/dev-linux/check-lib.sh"
# shellcheck source=check-cursor-walk.sh
. "${CHECK_WALK_FILE:-$REPO/scripts/dev-linux/check-cursor-walk.sh}"

TEST_FAILED=0
WORK=$(mktemp -d "${TMPDIR:-/tmp}/check-cursor-walk-repeats-test.XXXXXX")
LOG="$WORK/discord.log"
STAMPS="$WORK/stamps"

fail() {
   echo "FAIL: $*" >&2
   TEST_FAILED=1
}

# made_up <awk condition on i>: a k pressed at 10000 and held 2 s, 40
# repeats a second after 250 ms: press 0, then repeats 1 to 71 (250 ms, 275
# ms... 2000 ms). Each press the condition holds for moved the cursor, 3
# messages each, 5 ms after it was due.
made_up() {
   awk 'BEGIN { for (i = 0; i <= 71; i++) if ('"$1"') {
      at = 10000 + (i == 0 ? 0 : 250 + (i - 1) * 25) + 5
      print at, "message cursor: k on", 900000 - i, "by 3" } }' >"$STAMPS"
}

# test_hold <what> <the numbers wanted> <how many FAIL lines wanted>
test_hold() {
   got=$(check_hold_count "$STAMPS" k 10000 12000 40 250)
   # shellcheck disable=SC2086 # four numbers, four words.
   said=$(check_hold_judge k $got 2>&1)
   fails=$(printf '%s\n' "$said" | grep -c '^FAIL:')
   if [ "$got" != "$2" ]; then
      fail "$1: counted '$got', not '$2'"
   elif [ "$fails" -ne "$3" ]; then
      fail "$1: $fails FAIL lines, not $3: $said"
   else
      echo "ok: $1"
   fi
}

made_up 1
test_hold "every repeat moves" "72 72 25 255" 0
# One in 12 lost: 66 of 72 is over 9 in 10, no gap over 50 ms.
made_up "i % 12 != 5"
test_hold "one repeat in 12 lost" "72 66 50 330" 0
# The held key as B94's 60 messages passed it: 48 moves, 144 messages.
made_up "i % 3 != 2"
test_hold "one repeat in 3 lost, 144 messages moved" "72 48 50 255" 1
# Four in a row lost: 68 of 72 is enough, the pause is not.
made_up "i < 30 || i > 33"
test_hold "a pause of 125 ms" "72 68 125 955" 1
made_up "i <= 40"
test_hold "the cursor stops halfway" "72 41 770 1230" 2
made_up 0
test_hold "no move at all" "72 0 1750 250" 2

# Other keys, moves before the press and those long after release do not
# count.
{
   echo "9990 message cursor: k on 5"
   echo "10005 message cursor: k on 4"
   echo "10300 message cursor: j on 4"
   echo "12050 message cursor: k on 3"
   echo "12200 message cursor: k on 2"
} >"$STAMPS"
test_hold "only this key's moves, of this hold" "72 2 1750 250" 2

# test_top <what> <check_hold_top's answer wanted>
test_top() {
   got=$(check_hold_top "$STAMPS" k 10000 12000)
   if [ "$got" = "$2" ]; then echo "ok: $1"; else fail "$1: '$got', not '$2'"; fi
}

# A k that reached the oldest message loaded is judged up to there (task
# B111): 12 presses in, 36 messages up, then nothing for the rest.
made_up "i <= 11"
test_top "stands still, and vimcord does not say why" ""
echo "10800 message cursor: k waits at the oldest loaded message" >>"$STAMPS"
test_top "waits at the oldest message loaded" "36 10505"
got=$(check_hold_count "$STAMPS" k 10000 10505 40 250)
[ "$got" = "12 12 25 255" ] || fail "judged up to the oldest message loaded: '$got'"
echo "11200 message cursor: k on 7" >>"$STAMPS"
test_top "goes on once older ones loaded" "36 10505"
# Of 9 repeats before it one may be lost, two may not.
[ "$(check_hold_judge k 9 8 30 300 2>&1 | grep -c '^FAIL:')" = 0 ] || fail "one repeat of 9 lost"
[ "$(check_hold_judge k 9 7 30 300 2>&1 | grep -c '^FAIL:')" = 1 ] || fail "two repeats of 9 lost"
# vimcord says so a few hundred milliseconds late, maybe after the release.
made_up "i <= 70"
echo "12300 message cursor: k waits at the oldest loaded message" >>"$STAMPS"
test_top "reaches it as the key is let go" "213 11980"
# Two moves are fewer than Discord loads at first: the list froze.
made_up "i <= 1"
echo "10600 message cursor: k waits at the oldest loaded message" >>"$STAMPS"
test_top "stands still after two moves" ""

# The stamps of a log written meanwhile.
rm -f "$STAMPS"
echo "[vimcord] message cursor: k on 99" >"$LOG"
check_hold_stamps "$STAMPS" &
stamps_pid=$!
tries=0
while [ ! -e "$STAMPS" ] && [ "$tries" -lt 100 ]; do
   sleep 0.05
   tries=$((tries + 1))
done
t0=$(($(date +%s%N) / 1000000))
echo "[vimcord] message cursor: k on 98 by 2" >>"$LOG"
echo "another line" >>"$LOG"
sleep 0.3
t1=$(($(date +%s%N) / 1000000))
# A line written in two parts is one move.
printf '[vimcord] message cursor: k o' >>"$LOG"
sleep 0.05
echo "n 97" >>"$LOG"
tries=0
while [ "$(wc -l <"$STAMPS")" -lt 2 ] && [ "$tries" -lt 100 ]; do
   sleep 0.05
   tries=$((tries + 1))
done
t2=$(($(date +%s%N) / 1000000))
kill "$stamps_pid" 2>/dev/null
wait "$stamps_pid" 2>/dev/null
if [ "$(cut -d ' ' -f 2- "$STAMPS")" != "message cursor: k on 98 by 2
message cursor: k on 97" ]; then
   fail "the stamps: $(cat "$STAMPS")"
elif ! awk -v t0="$t0" -v t1="$t1" -v t2="$t2" \
   'NR == 1 && ($1 < t0 || $1 >= t1) { bad = 1 } NR == 2 && ($1 < t1 || $1 > t2) { bad = 1 } END { exit bad }' "$STAMPS"; then
   fail "the stamps' times: $(cut -d ' ' -f 1 "$STAMPS" | tr '\n' ' ')for $t0, $t1 to $t2"
else
   echo "ok: each new move is stamped once, with the time it came"
fi

rm -r "$WORK"
if [ "$TEST_FAILED" -ne 0 ]; then
   echo "check-cursor-walk-repeats-test failed" >&2
   exit 1
fi
echo "check-cursor-walk-repeats-test passed"
