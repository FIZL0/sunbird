#!/bin/sh
# R79 probe: ends the Discords started with SUNBIRD_LOG=$1. Usage: stop.sh <log>
set -u
mine() {
   for p in $(pgrep -x discord-phoenix 2>/dev/null); do
      tr '\0' '\n' 2>/dev/null <"/proc/$p/environ" | grep -qxF "SUNBIRD_LOG=$1" && echo "$p"
   done
}
for p in $(mine "$1"); do kill "$p" 2>/dev/null; done
i=0
while [ -n "$(mine "$1")" ] && [ "$i" -lt 30 ]; do
   i=$((i + 1))
   sleep 1
done
for p in $(mine "$1"); do kill -KILL "$p" 2>/dev/null; done
exit 0
