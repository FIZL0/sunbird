#!/bin/sh
# R79 probe: ten walks of the DM list in hold.sh's sway. Each walk: 300
# Downs 30 ms apart (to the last DM), then 300 Ups 20 ms apart. After a panic
# Discord is started again for the next walk. Keys: F6, Shift+Tab, Tab and
# the arrows only, never Return, so nothing is opened or sent.
# Usage: walk.sh <dir> gate|full <name> [paced|batch] (see up() below).
# Writes <dir>/<name>-<start>.log,
# two screenshots per walk and <dir>/<name>.txt.
set -u
DIR=$1 MODE=$2 NAME=$3 UPS=${4:-paced}
here=$(dirname -- "$0")
read -r WAYLAND_DISPLAY SWAYSOCK <"$DIR/env"
export WAYLAND_DISPLAY SWAYSOCK
# shellcheck source=/dev/null
. "$here/../../scripts/dev-linux/check-lib.sh"

# $1 presses of key $2, $3 ms apart, in one wtype (its -d paces text only).
presses() {
   n=$1 key=$2 ms=$3
   set --
   while [ "$n" -gt 0 ]; do
      set -- "$@" -k "$key" -s "$ms"
      n=$((n - 1))
   done
   # shellcheck disable=SC2086
   timeout 120 wtype $WTYPE_US "$@"
}

# Starts Discord and puts the ring on the DM list's Friends row.
begin() {
   # The last start's crash screen would take the next launch's place.
   [ "$start" -eq 0 ] || sh "$here/stop.sh" "$LOG"
   start=$((start + 1))
   LOG="$DIR/$NAME-$start.log"
   sh "$here/start.sh" "$DIR" "$MODE" "$LOG" >/dev/null
   i=0
   until grep -q 'fully loaded at ' "$LOG" 2>/dev/null; do
      i=$((i + 1))
      [ "$i" -lt 90 ] || { echo "Discord did not load (start $start)"; exit 1; }
      sleep 1
   done
   sleep 12
   check_keys -k F6 -s 1500 -k F6 -s 1500 -k F6 -s 1500 -k F6 -s 1500
   check_keys -M shift -k Tab -m shift -s 700 -k Tab
   sleep 1
   grim "$DIR/$NAME-start$start.png"
}

# paced: 300 Ups 20 ms apart. batch: 25 batches of 40 Ups with no wait inside
# a batch and 200 ms between, as g g sends them, but from wtype.
up() {
   case "$UPS" in
      paced) presses 300 Up 20 ;;
      batch)
         set --
         b=0
         while [ "$b" -lt 25 ]; do
            k=0
            while [ "$k" -lt 40 ]; do
               set -- "$@" -k Up
               k=$((k + 1))
            done
            set -- "$@" -s 200
            b=$((b + 1))
         done
         # shellcheck disable=SC2086
         timeout 120 wtype $WTYPE_US "$@"
         ;;
   esac
}

: >"$DIR/$NAME.txt"
start=0 panics=0 walk=1
begin
while [ "$walk" -le 10 ]; do
   presses 300 Down 30 || echo "walk $walk: wtype failed on Down"
   sleep 2
   grim "$DIR/$NAME-w$walk-down.png"
   before=$(grep -c 'panicked' "$LOG")
   load=$(cut -d' ' -f1 /proc/loadavg)
   t0=$(date +%s%N)
   up || echo "walk $walk: wtype failed on Up"
   t1=$(date +%s%N)
   sleep 4
   grim "$DIR/$NAME-w$walk-up.png"
   lines=$(($(grep -c 'panicked' "$LOG") - before))
   echo "walk $walk: start $start, load $load, Ups took $(((t1 - t0) / 1000000)) ms, panic lines $lines" | tee -a "$DIR/$NAME.txt"
   [ "$lines" -eq 0 ] || panics=$((panics + 1))
   # A batch walk can leave the ring nowhere (Ups past the drawn rows), and
   # the next walk's keys then move nothing: each gets a fresh Discord.
   if [ "$walk" -lt 10 ] && { [ "$lines" -gt 0 ] || [ "$UPS" = batch ]; }; then
      begin
   fi
   walk=$((walk + 1))
done
echo "walks panicked: $panics of 10, Discord starts: $start" | tee -a "$DIR/$NAME.txt"
sh "$here/stop.sh" "$LOG"
