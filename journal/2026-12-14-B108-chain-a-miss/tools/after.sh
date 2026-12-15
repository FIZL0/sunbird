#!/bin/sh
# After the fix: T79's steps, then the DM list's reads (area b108, no snapshots, no hold), starts $1..$2.
S=/home/ryha/.cache/claude-tmp/claude-1000/s/289775486030/scratchpad
R=/home/ryha/runs/sunbird/s2
for n in $(seq "$1" "$2"); do
   W="$S/after-$n"
   mkdir -p "$W"
   R30_AREA="t79 b108" B108_SNAP=0 B108_HOLD=0 timeout 3000 python3 "$R/journal/2026-12-10-R30-ring-row-miss/tools/launcher.py" "$W" "$R"
   grep -E "ring row|B97 probe" /tmp/sunbird-vimcord-check.log | grep -v "ring row: entry" > "$W/runtime.txt" 2>/dev/null
   echo "start $n: servers hit $(grep -cE 'T79 server [0-9]: HIT' "$W/check.log") of 6; DM list keys: $(grep 'B108 DM list key' "$W/check.log" | sed 's/.*: //' | tr '\n' ' '); chain replay misses $(grep -c 'pages=0' "$W/check.log"); scan finds $(grep -c 'heap scan found' "$W/runtime.txt"); both missed $(grep -c 'so did the heap scan' "$W/runtime.txt"); $(grep -E 'vimcord-check (passed|failed)' "$W/check.log")"
done
