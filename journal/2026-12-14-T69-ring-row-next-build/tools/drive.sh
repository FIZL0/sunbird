#!/bin/sh
# T69: sends wtype commands to the held check's sway and prints the ring's pixel rows (R30's ring.py).
# usage: R30_DIR=<work> REPO=<checkout> drive.sh SHOTNAME [wtype commands...]
. "$R30_DIR/env"
. "$REPO/scripts/dev-linux/check-lib.sh"
name=$1
shift
[ "$#" -eq 0 ] || check_keys "$@"
sleep 1.2
grim -o HEADLESS-1 "$R30_DIR/$name.png"
echo "$name $(python3 "$REPO/journal/2026-12-10-R30-ring-row-miss/tools/ring.py" "$R30_DIR/$name.png")"
