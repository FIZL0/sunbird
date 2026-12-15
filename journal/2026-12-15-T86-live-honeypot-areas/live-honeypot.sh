#!/bin/sh
# T86: the live vimcord-check, with a stand-in honeypot: the real
# honeypot names, plus $1 (a common harmless channel name), so a real
# channel next to the areas' moves is treated as #do-not-type would be.
# Areas added here (never in the repo):
#   t86_arm: the next check_honeypot_leave, after its own look, makes the
#     channel then open a stand-in honeypot too (its name is never printed),
#     so a later move back to it (Space ` in look and panels) lands on one.
#   list_hold_server: list_hold's server steps alone (its DM-list g g
#     panics, B115, before it reaches them).
#
# Run from the repo's root: sh journal/<this folder>/live-honeypot.sh general
# with VIMCORD_CHECK_AREAS naming the areas, as vimcord-check takes them.
set -eu
REPO=$(pwd)
# dev-linux.sh's setup: everything before it sources vimcord.sh.
eval "$(sed '/^# shellcheck source=dev-linux\/vimcord.sh/,$d' "$REPO/scripts/dev-linux.sh")"
REPO=$(pwd)
TARGET="${CARGO_TARGET_DIR:-$REPO/target}"
. "$REPO/scripts/dev-linux/vimcord.sh"
. "$REPO/scripts/dev-linux/vimcord-check.sh"
CHECK_HONEYPOT_NAME="$CHECK_HONEYPOT_NAME|$1"
echo "stand-in honeypot names added: $1"

t86_armed=0
eval "t86_leave() $(type check_honeypot_leave | sed '1,2d')"
check_honeypot_leave() {
   t86_leave
   if [ "$t86_armed" = 1 ]; then
      t86_armed=0
      t86_title=$(check_title)
      case "$t86_title" in
         "#"*" | "*" - Discord")
            t86_name=${t86_title#\#}
            t86_name=${t86_name%% | *}
            t86_re=$(printf '%s' "$t86_name" | sed 's/[^A-Za-z0-9-]/./g')
            CHECK_HONEYPOT_NAME="$CHECK_HONEYPOT_NAME|^$t86_re\$"
            echo "   [t86] the open server channel is now a stand-in honeypot"
            ;;
         *) echo "   [t86] the open place is no server channel: nothing marked" ;;
      esac
   fi
}
# t86_hit1 / t86_hit4: the 1st / 4th check_honeypot_moved from then on first
# makes the channel the move landed on a stand-in honeypot, as if the move
# had landed on #do-not-type.
t86_hit=0
eval "t86_moved() $(type check_honeypot_moved | sed '1,2d')"
check_honeypot_moved() {
   if [ "$t86_hit" -gt 0 ]; then
      t86_hit=$((t86_hit - 1))
      if [ "$t86_hit" -eq 0 ]; then
         t86_armed=1
         t86_mark
      fi
   fi
   t86_moved
}
t86_mark() {
   [ "$t86_armed" = 1 ] || return 0
   t86_armed=0
   t86_title=$(check_title)
   case "$t86_title" in
      "#"*" | "*" - Discord")
         t86_name=${t86_title#\#}
         t86_name=${t86_name%% | *}
         t86_re=$(printf '%s' "$t86_name" | sed 's/[^A-Za-z0-9-]/./g')
         CHECK_HONEYPOT_NAME="$CHECK_HONEYPOT_NAME|^$t86_re\$"
         echo "   [t86] the channel this move landed on is now a stand-in honeypot"
         ;;
      *) echo "   [t86] the move landed on no server channel: nothing marked" ;;
   esac
}
check_t86_hit1_steps() {
   t86_hit=1
   echo "-- [t86] the next move's landing becomes a stand-in honeypot"
}
check_t86_hit4_steps() {
   t86_hit=4
   echo "-- [t86] the 4th move's landing from now becomes a stand-in honeypot"
}
check_t86_open_server_steps() {
   check_open_server || exit 1
   check_honeypot_leave
}
check_t86_arm_steps() {
   t86_armed=1
   echo "-- [t86] armed: the next honeypot look marks the channel then open"
}
check_list_hold_server_steps() {
   check_list_hold_server
}
vimcord_check ""
