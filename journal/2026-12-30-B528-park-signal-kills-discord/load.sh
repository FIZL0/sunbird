#!/bin/bash
# load.sh <name> <busy loops> <runs>: runs mc_click_open that many times, one
# after another, beside busy loops on cores 0 and 1. Each run's output goes to
# ~/.cache/sunbird/microcord-check.<name>-<loops>-<run>/run.txt.
set -u
repo=$(cd "$(dirname "$0")/../.." && pwd)
pids=()
trap 'kill "${pids[@]}" 2>/dev/null' EXIT
for ((i = 0; i < $2; i++)); do
   taskset -c 0,1 timeout 5400 bash -c 'while :; do :; done' &
   pids+=($!)
done
for ((run = 1; run <= $3; run++)); do
   out=$HOME/.cache/sunbird/microcord-check.$1-$2-$run
   mkdir -p "$out"
   code=0
   MICROCORD_LAG_MS=50 MICROCORD_CHECK_OUT=$out timeout 900 taskset -c 0,1 \
      "$repo/scripts/dev-linux/check-microcord.sh" mc_click_open >"$out/run.txt" 2>&1 || code=$?
   echo "$1, $2 loops, run $run: exit $code, 'signal 30' lines: $(grep -c 'signal 30' "$out/run.txt"), $(grep -m1 '^RESULT' "$out/run.txt" || grep -m1 '^FAIL' "$out/run.txt" || tail -n 1 "$out/run.txt")"
done
