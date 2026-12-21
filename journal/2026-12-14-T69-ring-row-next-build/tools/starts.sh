#!/bin/sh
# T69: one held start per NAME: opens the DM list, moves the ring, saves the start for paths.py, and ends it.
# usage: R30_DIR=<work> REPO=<checkout> DISCORD_APP=.. LIBDISCORD_DATA_DIR=.. SUNBIRD_LOG=.. starts.sh NAME...
T="$REPO/journal/2026-12-14-T69-ring-row-next-build/tools"
export R30_AREA=t69
for name in "$@"; do
   rm -f "$R30_DIR/hold" "$R30_DIR/check.log"
   python3 "$REPO/journal/2026-12-10-R30-ring-row-miss/tools/launcher.py" "$R30_DIR" "$REPO" &
   run=$!
   n=0
   while [ ! -e "$R30_DIR/hold" ] && kill -0 "$run" 2>/dev/null && [ "$n" -lt 200 ]; do
      sleep 1
      n=$((n + 1))
   done
   if [ -e "$R30_DIR/hold" ]; then
      sh "$T/drive.sh" d1 -k Escape
      sh "$T/drive.sh" d2 -k 1
      sh "$T/drive.sh" d3 -k Return
      sh "$T/drive.sh" d4 -k 2
      sh "$T/drive.sh" d5 -k Down
      sh "$T/drive.sh" d6 -k Down
      python3 "$T/save_start.py" "$name"
      grep 'ring row' "$SUNBIRD_LOG"
      rm -f "$R30_DIR/hold"
   else
      echo "$name: no hold"
      tail -5 "$R30_DIR/check.log"
   fi
   wait "$run"
done
