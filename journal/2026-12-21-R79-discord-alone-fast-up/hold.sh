#!/bin/sh
# R79 probe: holds vimcord-check's lock and a headless sway until the file
# <dir>/quit appears (or 30 min pass), writing the sway's sockets to
# <dir>/env. Discord is started and stopped by walk.sh. Usage: hold.sh <dir>
set -u
DIR=$1
mkdir -p "$DIR"
rm -f "$DIR/env" "$DIR/quit"
exec 9>>"${XDG_RUNTIME_DIR:-/tmp}/sunbird-vimcord-check.lock"
flock -w 3600 9 || exit 1
i=0
while pgrep -x discord-phoenix >/dev/null 2>&1; do
   i=$((i + 1))
   [ "$i" -lt 120 ] || { echo "a Discord Phoenix still runs" >&2; exit 1; }
   sleep 1
done
cat >"$DIR/sway.config" <<EOF
output HEADLESS-1 resolution 1280x800
exec sh -c 'printf "%s %s\\n" "\$WAYLAND_DISPLAY" "\$SWAYSOCK" >"$DIR/env.part" && mv "$DIR/env.part" "$DIR/env"'
EOF
env -u WAYLAND_DISPLAY -u DISPLAY -u SWAYSOCK WLR_BACKENDS=headless WLR_LIBINPUT_NO_DEVICES=1 \
   sway -c "$DIR/sway.config" >"$DIR/sway.log" 2>&1 9>&- &
sway_pid=$!
i=0
while [ ! -s "$DIR/env" ]; do
   i=$((i + 1))
   [ "$i" -lt 100 ] || { kill "$sway_pid"; exit 1; }
   sleep 0.2
done
read -r WAYLAND_DISPLAY SWAYSOCK <"$DIR/env"
export WAYLAND_DISPLAY SWAYSOCK
# A held virtual keyboard with vimcord-check's keymap, so the seat keeps one.
repo=$(CDPATH='' cd -- "$(dirname -- "$0")/../.." && pwd)
# shellcheck source=/dev/null
. "$repo/scripts/dev-linux/check-lib.sh"
# shellcheck disable=SC2086
timeout 1900 wtype $WTYPE_US -s 1800000 9>&- &
hold_pid=$!
echo "holding on $WAYLAND_DISPLAY"
i=0
while [ ! -e "$DIR/quit" ] && [ "$i" -lt 1800 ]; do
   i=$((i + 1))
   sleep 1
done
kill "$hold_pid" "$sway_pid" 2>/dev/null
wait
echo "released"
