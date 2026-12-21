#!/bin/sh
# R79 probe: sends wtype args to hold.sh's sway with vimcord-check's keymap,
# then saves a screenshot. Usage: key.sh <dir> <shot.png> <wtype args...>
set -u
DIR=$1 SHOT=$2
shift 2
read -r WAYLAND_DISPLAY SWAYSOCK <"$DIR/env"
export WAYLAND_DISPLAY SWAYSOCK
# shellcheck source=/dev/null
. "$(dirname -- "$0")/../../scripts/dev-linux/check-lib.sh"
check_keys "$@" || exit 1
sleep 1
grim "$SHOT"
