# shellcheck shell=sh
# Offline test of where check_chat_header watches the chat's header for the
# held keys' draws (task B149), with no Discord: grim is a stand-in that
# draws the top of the chat with and without Discord's notice above it, in
# the colors and at the places measured live in a window 1280x800.
# Run: sh scripts/dev-linux/check-chat-header-test.sh

REPO=$(cd "$(dirname "$0")/../.." && pwd)
# shellcheck source=check-lib.sh
. "$REPO/scripts/dev-linux/check-lib.sh"
# shellcheck source=check-list-hold.sh
. "$REPO/scripts/dev-linux/check-list-hold.sh"

TEST_FAILED=0
SHOW=""
CHANNEL=1

# The part of the screen that -g names, with what SHOW names on it. The
# header's name is a bar whose width is CHANNEL's.
grim() {
   [ "$SHOW" != "no capture" ] || return 1
   while [ $# -gt 0 ]; do
      if [ "$1" = -g ]; then look=$2; fi
      shift
   done
   at=${look%% *}
   size=${look#* }
   top=0
   set -- -size 1280x800 'xc:#141414'
   case "$SHOW" in
      *notice*)
         top=48
         set -- "$@" -fill '#231617' -draw 'rectangle 376,58 966,105' \
            -fill '#e04040' -draw 'rectangle 398,76 780,86'
         ;;
   esac
   case "$SHOW" in
      *"no line"*) ;;
      *) set -- "$@" -fill '#2e2e30' -draw "rectangle 376,$((58 + top)) 966,$((58 + top))" ;;
   esac
   magick "$@" -fill '#dddddd' \
      -draw "rectangle 404,$((88 + top)) $((420 + CHANNEL * 20)),$((98 + top))" \
      -crop "$size+${at%,*}+${at#*,}" +repage -depth 8 ppm:-
}

# expect <what is on screen> <the header's y> <yes or no: another channel's header is seen>
expect() {
   SHOW=$1
   CHANNEL=1
   check_chat_header_find >/dev/null
   one=$(check_chat_header)
   CHANNEL=2
   other=$(check_chat_header)
   seen=yes
   [ "$one" != "$other" ] || seen=no
   if [ "$CHECK_CHAT_HEADER_Y" = "$2" ] && [ "$seen" = "$3" ]; then
      echo "ok: '$1': the header at y $2, another channel seen: $3"
   else
      echo "FAIL: '$1': the header at y $CHECK_CHAT_HEADER_Y, not $2; another channel seen: $seen, not $3" >&2
      TEST_FAILED=1
   fi
}

expect "chat" 80 yes
expect "chat under a notice" 128 yes
# After the notice has gone the usual place is found again.
expect "chat again" 80 yes
expect "chat with no line on top" 80 yes
expect "no capture" 80 no

if [ "$TEST_FAILED" -ne 0 ]; then
   echo "check-chat-header-test failed" >&2
   exit 1
fi
echo "check-chat-header-test passed"
