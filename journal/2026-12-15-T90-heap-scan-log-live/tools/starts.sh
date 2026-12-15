#!/bin/sh
# T90: list_hold starts until one logs the heap scan (chain A missed), at most starts $1..$2.
S=/home/ryha/.cache/claude-tmp/claude-1000/s/373917021049/scratchpad
R=/home/ryha/runs/sunbird/s2
for n in $(seq "$1" "$2"); do
   W="$S/run$n"
   mkdir -p "$W"
   cd "$R" || exit 1
   VIMCORD_CHECK_AREAS=list_hold timeout 1800 sh scripts/dev-linux.sh vimcord-check release >"$W/check.log" 2>&1
   kept=$(grep -o '/home/ryha/.local/state/sunbird/vimcord-check-panics/[0-9-]*-log.txt' "$W/check.log" | head -1)
   cp "${kept:-/tmp/sunbird-vimcord-check.log}" "$W/runtime-full.txt"
   grep -E "ring row|walked|walk of" "$W/runtime-full.txt" >"$W/runtime.txt"
   echo "start $n: scan found $(grep -c 'heap scan found' "$W/runtime.txt"); both missed $(grep -c 'so did the heap scan' "$W/runtime.txt"); walks $(grep -c 'walked' "$W/runtime.txt"); $(grep -E 'vimcord-check (passed|failed)|^FAIL' "$W/check.log" | head -2 | tr '\n' ' ')"
   grep -q "heap scan" "$W/runtime.txt" && break
done
