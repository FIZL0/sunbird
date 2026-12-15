# shellcheck shell=sh
# Offline test of vimcord-check's honeypot guard after a move (task B109),
# with no Discord: wtype, the window title, screenshots and the debug shell
# are stand-ins, and each move key (J, K, gt, gT, Ctrl+O, Ctrl+I, Space `)
# opens the next title of a scripted list, as Discord would. It runs box's
# walk to a place with a message box and places' steps over a list where
# #do-not-type comes next, and fails when any key but a move away (or the
# quick switcher's) is pressed while #do-not-type is open.
# Run: sh scripts/dev-linux/check-honeypot-test.sh

REPO=$(cd "$(dirname "$0")/../.." && pwd)
# shellcheck source=check-lib.sh
. "$REPO/scripts/dev-linux/check-lib.sh"
# shellcheck source=check-box.sh
. "$REPO/scripts/dev-linux/check-box.sh"
# shellcheck source=check-places.sh
. "$REPO/scripts/dev-linux/check-places.sh"
# shellcheck source=check-honeypot.sh
. "$REPO/scripts/dev-linux/check-honeypot.sh"

TEST_FAILED=0
CHECK_FAILED=0

# --- The stand-in Discord -------------------------------------------------

# fake_reset <first title> <places with no message box> <titles each move
# opens>, one title a line.
fake_reset() {
   TITLE=$1
   NOBOX=$2
   MOVES=$3
   SWITCHER=0
   INSERT=0
   BOXTEXT=""
   PENDING=""
   BAD=""
}

fake_honeypot() {
   case "$TITLE" in
      "#"*" | "*) printf '%s' "${TITLE%% | *}" | grep -Eqi "$CHECK_HONEYPOT_NAME" ;;
      *) return 1 ;;
   esac
}

# The next scripted title.
fake_move() {
   TITLE=$(printf '%s\n' "$MOVES" | head -n 1)
   MOVES=$(printf '%s\n' "$MOVES" | tail -n +2)
}

# One key (shift+j, ctrl+k, Return) or one typed text (text:#general).
fake_key() {
   if [ "$SWITCHER" -eq 1 ]; then
      case "$1" in
         text:*) SWITCH_TO=${1#text:\#} ;;
         Return)
            TITLE="#$SWITCH_TO | Srv - Discord"
            SWITCHER=0
            ;;
         Escape) SWITCHER=0 ;;
      esac
      return 0
   fi
   if [ -n "$PENDING" ]; then
      pair="$PENDING $1"
      PENDING=""
      case "$pair" in
         "g t" | "g shift+t" | "space grave")
            fake_move
            return 0
            ;;
      esac
      fake_honeypot && BAD="$BAD [$pair]"
      return 0
   fi
   case "$1" in
      shift+j | shift+k | ctrl+o | ctrl+i)
         fake_move
         return 0
         ;;
      ctrl+k)
         SWITCHER=1
         return 0
         ;;
      Escape)
         INSERT=0
         return 0
         ;;
   esac
   if [ "$INSERT" -eq 0 ] && { [ "$1" = g ] || [ "$1" = space ]; }; then
      PENDING=$1
      return 0
   fi
   fake_honeypot && BAD="$BAD [$1]"
   case "$1" in
      i) [ "$INSERT" -eq 1 ] && BOXTEXT="${BOXTEXT}i" || INSERT=1 ;;
      BackSpace) BOXTEXT="" ;;
      ctrl+*) ;;
      *) [ "$INSERT" -eq 1 ] && BOXTEXT="$BOXTEXT$1" ;;
   esac
   return 0
}

check_keys() {
   mods=""
   while [ $# -gt 0 ]; do
      case "$1" in
         -M)
            mods="$mods$2+"
            shift 2
            ;;
         -m)
            mods=""
            shift 2
            ;;
         -k)
            fake_key "$mods$2"
            shift 2
            ;;
         -s | -d)
            shift 2
            ;;
         *)
            fake_key "text:$1"
            shift
            ;;
      esac
   done
}

check_title() { echo "$TITLE"; }
check_shot() { echo "$TITLE $SWITCHER"; }
check_snap() { :; }
check_alive() { :; }
check_wait_switcher() { [ "$SWITCHER" -eq 1 ]; }
check_box_shots() {
   if printf '%s\n' "$NOBOX" | grep -Fqx "$TITLE"; then
      echo still
   else
      echo "box:$BOXTEXT"
   fi
}
# The debug shell: every topic reads as safe; the pick is #general.
check_big_await() {
   case "$1" in
      *ascii*) echo "ok general Srv" ;;
      *) echo ok ;;
   esac
}
sleep() { :; }

# --- The cases ------------------------------------------------------------

test_case() {
   if [ -n "$BAD" ]; then
      echo "FAIL $1: keys pressed in #do-not-type:$BAD"
      TEST_FAILED=1
   elif [ "$2" != ok ]; then
      echo "FAIL $1: $2"
      TEST_FAILED=1
   else
      echo "ok $1"
   fi
}

HP="#do-not-type | Srv - Discord"
GEN="#general | Srv - Discord"
LOBBY="#lobby | Two - Discord"

# Box: the first place has no message box (#rules), Space ` lands on
# Friends (none either), and the first J opens #do-not-type.
NOBOX="#rules | Srv - Discord
Friends - Discord"
fake_reset "#rules | Srv - Discord" "$NOBOX" "Friends - Discord
$HP
$GEN"
out=$( (check_box_place) 2>&1) || true
echo "$out" | sed 's/^/   | /'
# The subshell's world is gone: run it again here for the keys.
fake_reset "#rules | Srv - Discord" "$NOBOX" "Friends - Discord
$HP
$GEN"
check_box_place >/dev/null 2>&1 || true
said=ok
case "$out" in *"not safe to press keys in"*) ;; *) said="never said #do-not-type is not safe" ;; esac
[ "$TITLE" = "$GEN" ] || said="the walk ended on another place than #general"
test_case "box: J onto #do-not-type" "$said"

# Places: J opens #do-not-type, and Ctrl+I, the last move, opens it again;
# the area after places then presses its keys (i q Escape).
places_moves="$HP
$GEN
$LOBBY
$GEN
$LOBBY
$HP"
fake_reset "$GEN" "" "$places_moves"
out=$( (check_places_steps) 2>&1) || true
echo "$out" | sed 's/^/   | /'
fake_reset "$GEN" "" "$places_moves"
check_places_steps >/dev/null 2>&1 || true
check_keys -k i -k q -s 300 -k Escape
said=ok
case "$out" in *"not safe to press keys in"*) ;; *) said="never said #do-not-type is not safe" ;; esac
test_case "places: J and Ctrl+I onto #do-not-type" "$said"

if [ "$TEST_FAILED" -ne 0 ]; then
   echo "check-honeypot-test failed" >&2
   exit 1
fi
echo "check-honeypot-test passed"
