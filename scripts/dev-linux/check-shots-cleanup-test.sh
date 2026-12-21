# shellcheck shell=sh
# Offline test of what vimcord-check leaves behind (task B160), with no
# Discord: the panels steps run with stand-ins for grim, the keys and the
# window. Every picture is a text file naming what the screen showed, so a
# picture of the settings page (the account's email and phone) can be found.
# Run: sh scripts/dev-linux/check-shots-cleanup-test.sh

REPO=$(cd "$(dirname "$0")/../.." && pwd)
WORK=$(mktemp -d "${TMPDIR:-/tmp}/check-shots-cleanup-test.XXXXXX")
trap 'rm -f "$WORK"/shots/* "$WORK/screen" "$WORK/said" "$WORK"/check/*; rmdir "$WORK/shots" "$WORK/check" "$WORK" 2>/dev/null' EXIT
DATA="$WORK/data"
LOG="$WORK/log"
VIMCORD_CHECK_EFFECT_WAIT=1
# shellcheck source=vimcord-check.sh
. "$REPO/scripts/dev-linux/vimcord-check.sh"

TEST_FAILED=0
SHOT_DIR="$WORK/shots"
mkdir -p "$SHOT_DIR"

# expect <what> <wanted> <got>
expect() {
   if [ "$2" = "$3" ]; then
      echo "ok: $1"
   else
      echo "FAIL: $1: wanted $2, got $3" >&2
      TEST_FAILED=1
   fi
}

# The stand-ins. The last argument of grim is the file, or - for stdout.
grim() {
   for to in "$@"; do :; done
   if [ "$to" = - ]; then cat "$WORK/screen"; else cat "$WORK/screen" >"$to"; fi
}
# magick compare -metric AE -fuzz 8% <a> <b> null:
# short: a channel list so short that settings over it change only 4501 of
# its pixels (task B177), under check_open_differs' 7560.
magick() {
   if cmp -s "$6" "$7"; then echo 0; elif [ "$CASE" = short ]; then echo 4501; else echo 99999; fi
}
sleep() { :; }
check_title() { echo title; }
# Space comma opens settings; Escape closes what is open, but settings only
# as $CASE says; any other key opens something else.
check_keys() {
   case "$CASE $(cat "$WORK/screen") $*" in
      "late "*"-k space -k comma" | "late channel -k Escape") ;;
      "late "*"-k 2") echo "settings page" >"$WORK/screen" ;;
      *"-k space -k comma") echo "settings page" >"$WORK/screen" ;;
      "half settings"*"-k Escape") echo "settings page, its search left" >"$WORK/screen" ;;
      "stuck settings"* | "half settings"*) ;;
      *"-k Escape") echo "channel" >"$WORK/screen" ;;
      *) echo "panel $*" >"$WORK/screen" ;;
   esac
}
# Runs right after each step's picture. The check's INT trap is an exit.
check_alive() {
   case "$CASE $(cat "$WORK/screen")" in
      "interrupted settings"*) exit 1 ;;
   esac
}
check_title_note() { :; }
panels_moved() { :; }
panels_move() { :; }
check_honeypot_title_moved() { :; }
check_honeypot_leave() { :; }
check_settings_open() { if grep -q settings "$WORK/screen"; then echo open; fi; }
check_search_label() { cksum <"$WORK/screen"; }
check_search_everywhere() { :; }
check_search_escape() { check_step "$1" -k Escape; }
check_pane_steps() { check_step "a later step" -k 2; }

# Runs "$@" as vimcord-check does, with its exit trap, on $CASE, and sets
# ENDED to its exit code.
run() {
   rm -f "$SHOT_DIR"/*
   echo channel >"$WORK/screen"
   mkdir -p "$WORK/check"
   (
      # As dev-linux.sh runs it.
      set -eu
      CHECK_DIR="$WORK/check"
      CHECK_FAILED=0
      SHOT_N=0
      trap vimcord_check_cleanup EXIT
      "$@"
      exit "$CHECK_FAILED"
   ) >"$WORK/said" 2>&1
   ENDED=$?
}
settings_shots() { grep -l settings "$SHOT_DIR"/* 2>/dev/null | wc -l; }
later_shots() { find "$SHOT_DIR" -name '*a_later_step.png' | wc -l; }
check_dir() { if [ -e "$WORK/check" ]; then echo left; else echo gone; fi; }

for CASE in closes short; do
   run check_panels_steps
   expect "settings $CASE: the check goes on" "0 1" "$ENDED $(later_shots)"
   expect "settings $CASE: pictures of settings" 0 "$(settings_shots)"
   expect "settings $CASE: CHECK_DIR" gone "$(check_dir)"
done

# late: settings do not open in time, but after the steps for them.
for CASE in stuck half late; do
   run check_panels_steps
   expect "settings $CASE: the check ends there" "1 0" "$ENDED $(later_shots)"
   expect "settings $CASE: pictures of settings" 0 "$(settings_shots)"
   expect "settings $CASE: CHECK_DIR" gone "$(check_dir)"
done

CASE=interrupted
run check_panels_steps
expect "interrupted at settings: pictures of settings" 0 "$(settings_shots)"
expect "interrupted at settings: CHECK_DIR" gone "$(check_dir)"

# What the areas leave in CHECK_DIR when a step exits.
leave_pictures() {
   for left in ring-before-a.png dm-end-b.png dm-ring-after-a.png open-before.png \
      strip-keep.png hold-bar env.part; do
      echo channel >"$CHECK_DIR/$left"
   done
   exit 1
}
CASE=left
run leave_pictures
expect "an area that exits: CHECK_DIR" gone "$(check_dir)"

# The person's plugins.json, when it could not be put back, is not deleted.
leave_plugins() {
   echo '{}' >"$CHECK_DIR/plugins.json"
   echo channel >"$CHECK_DIR/ring-before-a.png"
}
run leave_plugins
expect "a kept plugins.json: all that is left" plugins.json "$(ls "$WORK/check" 2>/dev/null | tr '\n' ' ' | sed 's/ $//')"
expect "a kept plugins.json: the check says where" 1 "$(grep -c "$WORK/check" "$WORK/said")"

[ "$TEST_FAILED" -eq 0 ] && echo "check-shots-cleanup-test passed"
exit "$TEST_FAILED"
