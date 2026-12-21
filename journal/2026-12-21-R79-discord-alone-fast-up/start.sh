#!/bin/sh
# R79 probe: (re)starts Discord Phoenix in hold.sh's sway.
# Usage: start.sh <dir> gate|full <log>. Kills only the Discords whose
# environment carries SUNBIRD_LOG=<log> (its own, crash screen included).
set -u
DIR=$1 MODE=$2 LOG=$3
repo=$(CDPATH='' cd -- "$(dirname -- "$0")/../.." && pwd)
read -r WAYLAND_DISPLAY SWAYSOCK <"$DIR/env"
export WAYLAND_DISPLAY SWAYSOCK
sh "$(dirname -- "$0")/stop.sh" "$LOG"
export SUNBIRD_NO_X11=1 SUNBIRD_LOG="$LOG" RUST_BACKTRACE=1
export LIBDISCORD_DATA_DIR="$HOME/.local/share/discord-phoenix"
if [ "$MODE" = gate ]; then export SUNBIRD_GATE_ONLY=1; else unset SUNBIRD_GATE_ONLY; fi
sh "$repo/scripts/dev-linux.sh" launch dev-fast
