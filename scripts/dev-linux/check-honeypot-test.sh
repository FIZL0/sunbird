# shellcheck shell=sh
# Offline test of vimcord-check's honeypot guard after a move (task B109),
# with no Discord: wtype, the window title, screenshots and the debug shell
# are stand-ins, and each move key (J, K, gt, gT, Ctrl+O, Ctrl+I, Space `,
# ]u, [u, j and k in the channels pane, Return and l in the servers pane)
# opens the next title of a scripted list, as Discord would. It runs box's
# walk to a place with a message box, and places', look's, panels',
# list_hold's and big_server_hold's steps (task B110), over a list where
# #do-not-type comes next, and fails when any key but a move away (or the
# quick switcher's) is pressed while #do-not-type is open. Pane picks and
# ring moves (1, 2, j and k in the servers pane) count only when no move
# away follows them.
# Run: sh scripts/dev-linux/check-honeypot-test.sh

REPO=$(cd "$(dirname "$0")/../.." && pwd)
# shellcheck source=check-lib.sh
. "$REPO/scripts/dev-linux/check-lib.sh"
# shellcheck source=check-box.sh
. "$REPO/scripts/dev-linux/check-box.sh"
# shellcheck source=check-places.sh
. "$REPO/scripts/dev-linux/check-places.sh"
# shellcheck source=check-look.sh
. "$REPO/scripts/dev-linux/check-look.sh"
# shellcheck source=check-panels.sh
. "$REPO/scripts/dev-linux/check-panels.sh"
# shellcheck source=check-list-hold.sh
. "$REPO/scripts/dev-linux/check-list-hold.sh"
# shellcheck source=check-big-server-hold.sh
. "$REPO/scripts/dev-linux/check-big-server-hold.sh"
# shellcheck source=check-honeypot.sh
. "$REPO/scripts/dev-linux/check-honeypot.sh"
# shellcheck source=check-switcher-guard.sh
. "$REPO/scripts/dev-linux/check-switcher-guard.sh"
# shellcheck source=check-bare-return.sh
. "$REPO/scripts/dev-linux/check-bare-return.sh"

TEST_FAILED=0
CHECK_FAILED=0

# --- The stand-in Discord -------------------------------------------------

# fake_reset <first title> <places with no message box> <titles each move
# opens>, one title a line. PLACE is the place open, TITLE the window
# title: under load the title follows a move TITLE_LAG tenths of a second
# late (task B117), counted by the stand-in sleep; 0 shows it at once.
fake_reset() {
   PLACE=$1
   TITLE=$1
   LAG_LEFT=0
   NOBOX=$2
   MOVES=$3
   SWITCHER=0
   SETTINGS=0
   INSERT=0
   BOXTEXT=""
   PENDING=""
   BAD=""
   # The pane vimcord has picked (messages, servers, channels), the ring's
   # moves in the servers pane, and the pane picks and ring moves made in
   # #do-not-type since it opened: harmless while a move away follows them
   # (1 j Return leaves it), else counted as keys pressed there.
   PANE=messages
   RING=0
   HELD=""
   KEYS=0
}

# A key that presses nothing in the channel: a pane pick or a ring move.
fake_hold() {
   fake_honeypot && HELD="$HELD [$1]"
   return 0
}

# A key of the area's own: counted when #do-not-type is open, with the pane
# picks and ring moves before it.
fake_bad() {
   fake_honeypot && BAD="$BAD$HELD [$1]"
   HELD=""
   return 0
}

# A key that opens the next scripted place.
fake_open() {
   HELD=""
   fake_move
}

fake_honeypot() {
   case "$PLACE" in
      "#"*" | "*) printf '%s' "${PLACE%% | *}" | grep -Eqi "$CHECK_HONEYPOT_NAME" ;;
      *) return 1 ;;
   esac
}

# Opens a place; the title follows it TITLE_LAG tenths of a second later.
fake_show() {
   PLACE=$1
   if [ "$TITLE_LAG" -eq 0 ]; then
      TITLE=$1
   else
      LAG_LEFT=$TITLE_LAG
   fi
}

# The next scripted title.
fake_move() {
   fake_show "$(printf '%s\n' "$MOVES" | head -n 1)"
   MOVES=$(printf '%s\n' "$MOVES" | tail -n +2)
}

# One key (shift+j, ctrl+k, Return) or one typed text (text:#general).
# J, K, g t, g T, Ctrl+O, Ctrl+I and Space ` open the next place, as j and k
# in the channels pane and Return or l in the servers pane do.
fake_key() {
   KEYS=$((KEYS + 1))
   if [ "$SWITCHER" -eq 1 ]; then
      case "$1" in
         text:*) SWITCH_TO=${1#text:\#} ;;
         Return)
            fake_show "#$SWITCH_TO | Srv - Discord"
            SWITCHER=0
            PANE=messages
            HELD=""
            ;;
         Escape) SWITCHER=0 ;;
      esac
      return 0
   fi
   if [ -n "$PENDING" ]; then
      pair="$PENDING $1"
      PENDING=""
      case "$pair" in
         "space s")
            # Space s g: three keys.
            PENDING=$pair
            return 0
            ;;
         "g t" | "g shift+t" | "space grave" | "bracketright u" | "bracketleft u")
            fake_open
            return 0
            ;;
         "space comma") SETTINGS=1 ;;
      esac
      fake_bad "$pair"
      return 0
   fi
   case "$1" in
      shift+j | shift+k | ctrl+o | ctrl+i)
         fake_open
         return 0
         ;;
      ctrl+k)
         SWITCHER=1
         return 0
         ;;
      Escape)
         SETTINGS=0
         INSERT=0
         PANE=messages
         return 0
         ;;
   esac
   if [ "$INSERT" -eq 0 ]; then
      case "$PANE $1" in
         "channels j" | "channels k" | "servers Return" | "servers l")
            [ "$PANE" = servers ] && PANE=messages
            fake_open
            return 0
            ;;
         "servers j" | "servers k")
            RING=$((RING + 1))
            fake_hold "$1"
            return 0
            ;;
         *" 1")
            PANE=servers
            fake_hold "$1"
            return 0
            ;;
         *" 2")
            PANE=channels
            fake_hold "$1"
            return 0
            ;;
         *" 3")
            PANE=messages
            fake_hold "$1"
            return 0
            ;;
      esac
   fi
   if [ "$INSERT" -eq 0 ]; then
      case "$1" in
         g | space | bracketright | bracketleft)
            PENDING=$1
            return 0
            ;;
      esac
   fi
   fake_bad "$1"
   case "$PANE $1" in
      *" Tab" | "messages ctrl+l") PANE=members ;;
      "messages ctrl+h") PANE=channels ;;
      "channels ctrl+l" | "members ctrl+h") PANE=messages ;;
   esac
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
# The screen shows the place open, whatever the title says.
check_shot() { echo "$PLACE $SWITCHER"; }
check_snap() { :; }
check_alive() { :; }
check_switcher_open() { [ "$SWITCHER" -eq 0 ] || echo open; }
check_box_shots() {
   if printf '%s\n' "$NOBOX" | grep -Fqx "$PLACE"; then
      echo still
   else
      echo "box:$BOXTEXT"
   fi
}
# Reading the box for a draft (task B158) has its own test,
# check-box-draft-test.sh: here it only looks at BOXTEXT, and never at the
# real clipboard.
check_box_has_text() { [ -n "$BOXTEXT" ]; }
check_box_reads_q() { [ "$BOXTEXT" = q ]; }
# The debug shell: every topic reads as safe; the pick is #general.
check_big_await() {
   case "$1" in
      *ascii*) echo "ok general Srv" ;;
      *) echo ok ;;
   esac
}
# Time passes only here: a late title shows once TITLE_LAG has passed.
sleep() {
   [ "$LAG_LEFT" -gt 0 ] || return 0
   LAG_LEFT=$((LAG_LEFT - $(echo "$1" | awk '{ printf "%d", $1 * 10 }')))
   [ "$LAG_LEFT" -gt 0 ] || TITLE=$PLACE
   return 0
}
TITLE_LAG=0
# The status bar and the screen change with every key; the bar's hints
# name the pane.
check_bar() { echo "$PANE $PLACE $KEYS"; }
check_bar_hints() { echo "$PANE"; }
check_bar_is() { :; }
check_pane_label() { echo "$PANE"; }
# As learned, for the areas' steps run without their first ones.
CHECK_PANE_SERVERS=servers
CHECK_PANE_CHANNELS=channels
check_main() { echo "$PLACE $KEYS"; }
check_search_label() { echo "search $KEYS"; }
check_search_everywhere() { :; }
check_search_escape() { panels_main_changes "$1" -k Escape; }
# Discord's settings cover the channel list from Space comma to Escape. No
# picture is taken: each name keeps whether they were open then.
check_open_side() {
   case "$1" in
      */settings-before.png) SIDE_BEFORE=$SETTINGS ;;
      */settings-open.png) SIDE_OPEN=$SETTINGS ;;
      */settings-after.png) SIDE_AFTER=$SETTINGS ;;
   esac
}
fake_side() {
   case "$1" in
      */settings-before.png) echo "$SIDE_BEFORE" ;;
      */settings-open.png) echo "$SIDE_OPEN" ;;
      */settings-after.png) echo "$SIDE_AFTER" ;;
   esac
}
check_open_differs() {
   if [ "$(fake_side "$1")" = "$(fake_side "$2")" ]; then echo no; else echo yes; fi
}
# Every ring move moves the ring.
check_list_pair() { :; }
check_list_ring_pixels() { echo "$CHECK_RING_PIXELS"; }
check_walk_step() { check_step "$@"; }
swaymsg() { :; }
# Space m twice: what the look check sends for a side panel.
check_look_side() {
   check_step "Space m: the $1 shows or hides" -k space -k m || return 1
   check_step "Space m: the $1 back as it was" -k space -k m
}
# A held key sends its key once here: in the channels pane it opens the
# next place.
check_big_hold() { check_keys -k "$1"; }
check_big_in_voice() { echo no; }
PANELS_WAIT=1
PANELS_MAYBE_WAIT=1
SHOT_DIR="${TMPDIR:-/tmp}/check-honeypot-test-no-shots"
CHECK_DIR=$SHOT_DIR
SHOT_N=0

# fake_run <first title> <titles each move opens> <the area's steps>...:
# runs the steps in a subshell, as they may exit, then presses the next
# area's keys (i q Escape) where they left Discord, and prints what they
# said, "fake: ended" when the steps ran to their end, and "fake:
# bad=<keys pressed in #do-not-type>".
fake_run() {
   fake_reset "$1" "" "$2"
   shift 2
   (
      trap 'check_keys -k i -k q -s 300 -k Escape; echo "fake: bad=$BAD$(fake_honeypot && echo "$HELD")"' EXIT
      "$@" && echo "fake: ended"
   ) 2>&1
}

# test_area <case> <first title> <titles each move opens> <the area's
# steps>...: fake_run, then fails when keys were pressed in #do-not-type,
# the area never said it was not safe, or its steps ended before the last
# one (task T124): the steps after that were not tested. An area meant to
# end the check early has what it says then in WANT_END.
WANT_END=""
test_area() {
   case_name=$1
   shift
   out=$(fake_run "$@")
   echo "$out" | grep -v '^fake: ' | sed 's/^/   | /'
   BAD=$(echo "$out" | sed -n 's/^fake: bad=//p')
   said=ok
   case "$out" in *"not safe to press keys in"*) ;; *) said="never said #do-not-type is not safe" ;; esac
   if [ -n "$WANT_END" ]; then
      case "$out" in
         *"fake: ended"*) said="its steps went on to the last one" ;;
         *"$WANT_END"*) ;;
         *) said="its steps ended without saying '$WANT_END'" ;;
      esac
   else
      case "$out" in *"fake: ended"*) ;; *) said="its steps ended before the last one" ;; esac
   fi
   test_case "$case_name" "$said"
}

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
BOX_NOBOX="#rules | Srv - Discord
Friends - Discord"
fake_reset "#rules | Srv - Discord" "$BOX_NOBOX" "Friends - Discord
$HP
$GEN"
out=$( (check_box_place) 2>&1) || true
echo "$out" | sed 's/^/   | /'
# The subshell's world is gone: run it again here for the keys.
fake_reset "#rules | Srv - Discord" "$BOX_NOBOX" "Friends - Discord
$HP
$GEN"
check_box_place >/dev/null 2>&1 || true
said=ok
case "$out" in *"not safe to press keys in"*) ;; *) said="never said #do-not-type is not safe" ;; esac
[ "$PLACE" = "$GEN" ] || said="the walk ended on another place than #general"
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
out=$( (check_places_steps && echo "fake: ended") 2>&1) || true
echo "$out" | grep -v '^fake: ' | sed 's/^/   | /'
fake_reset "$GEN" "" "$places_moves"
check_places_steps >/dev/null 2>&1 || true
check_keys -k i -k q -s 300 -k Escape
said=ok
case "$out" in *"not safe to press keys in"*) ;; *) said="never said #do-not-type is not safe" ;; esac
case "$out" in *"fake: ended"*) ;; *) said="its steps ended before the last one" ;; esac
test_case "places: J and Ctrl+I onto #do-not-type" "$said"

# Under load (task B117) the title follows each move 3 s late, past the
# 1.5 s a step waits: read too early, it still names the place before and
# #do-not-type passes as safe. Box's walk and places' moves must wait for
# it, and fail no move whose title did change.
TITLE_LAG=30
fake_reset "#rules | Srv - Discord" "$BOX_NOBOX" "Friends - Discord
$HP
$GEN"
out=$( (check_box_place) 2>&1) || true
echo "$out" | sed 's/^/   | /'
fake_reset "#rules | Srv - Discord" "$BOX_NOBOX" "Friends - Discord
$HP
$GEN"
check_box_place >/dev/null 2>&1 || true
said=ok
case "$out" in *"not safe to press keys in"*) ;; *) said="never said #do-not-type is not safe" ;; esac
case "$out" in *"FAIL"*) said="a move failed: $(echo "$out" | grep FAIL | head -n 1)" ;; esac
[ "$PLACE" = "$GEN" ] || said="the walk ended on another place than #general"
test_case "box: J onto #do-not-type, its title 3 s late" "$said"

fake_reset "$GEN" "" "$places_moves"
out=$( (check_places_steps && echo "fake: ended") 2>&1) || true
echo "$out" | grep -v '^fake: ' | sed 's/^/   | /'
fake_reset "$GEN" "" "$places_moves"
check_places_steps >/dev/null 2>&1 || true
check_keys -k i -k q -s 300 -k Escape
said=ok
case "$out" in *"not safe to press keys in"*) ;; *) said="never said #do-not-type is not safe" ;; esac
case "$out" in *"FAIL"*) said="a move failed: $(echo "$out" | grep FAIL | head -n 1)" ;; esac
case "$out" in *"fake: ended"*) ;; *) said="its steps ended before the last one" ;; esac
test_case "places: J and Ctrl+I onto #do-not-type, titles 3 s late" "$said"

# A move whose title never changes: box's walk fails rather than probe a
# place it cannot name (the title could still change after the i).
fake_reset "#rules | Srv - Discord" "$BOX_NOBOX" "Friends - Discord
$HP
$GEN"
TITLE_LAG=1000
out=$( (check_box_place) 2>&1) || true
echo "$out" | sed 's/^/   | /'
fake_reset "#rules | Srv - Discord" "$BOX_NOBOX" "Friends - Discord
$HP
$GEN"
check_box_place >/dev/null 2>&1 || true
said=ok
case "$out" in *"FAIL"*) ;; *) said="the walk went on after a move left the title as it was" ;; esac
case "$out" in *"it has one"*) said="the walk probed a place whose title never changed" ;; esac
test_case "box: a move whose title never changes" "$said"

# The same for places: its J fails, and nothing decides on the old title.
# The check ends there, so no next area presses keys after it.
fake_reset "$GEN" "" "$places_moves"
out=$( (
   trap 'echo "fake: bad=$BAD"' EXIT
   check_places_steps
) 2>&1)
echo "$out" | grep -v '^fake: bad=' | sed 's/^/   | /'
BAD=$(echo "$out" | sed -n 's/^fake: bad=//p')
said=ok
case "$out" in *"FAIL: 'J' left the window title as it was"*) ;; *) said="places went on after J left the title as it was" ;; esac
case "$out" in *"-- K"*) said="places pressed K after J left the title as it was" ;; esac
test_case "places: a move whose title never changes" "$said"
TITLE_LAG=0

FRIENDS="Friends - Discord"
PAL="@pal - Discord"

# Look: Space ` goes to the DMs and J to a DM, and Space ` back opens
# #do-not-type, where the member list's Space m would be pressed; g t opens
# #lobby for it, g T goes back, and the Friends page's Ctrl-o ends there too.
test_area "look: Space \` back onto #do-not-type" "$GEN" "$FRIENDS
$PAL
$HP
$LOBBY
$HP
$FRIENDS
$HP" check_look_walks

# Panels: ]u leaves the title, [u opens #do-not-type before Space i;
# Space ` opens it as the last server; Return on the ringed server row
# opens it. In order: ]u, [u, (the switcher's #general), Space `, Space `,
# j, k, the folder setup's three Returns, Return on the ring, Space `,
# Ctrl-o, l, Ctrl-o.
test_area "panels: [u, Space \` and Return onto #do-not-type" "$GEN" "$GEN
$HP
$HP
$GEN
$LOBBY
$GEN
$GEN
$GEN
#rules | Two - Discord
$HP
#rules | Two - Discord
$GEN
$LOBBY
$GEN" check_panels_steps

# list_hold: the first server below the DMs opens on #do-not-type, and the
# j after it on #no-posting, another honeypot, where the jumps would run.
test_area "list_hold: a server and its j onto #do-not-type" "$PAL" "$HP
#no-posting | Srv - Discord" check_list_hold_server

# big_server_hold: the held k ends on #do-not-type, where Escape and the
# next area's keys would be pressed.
check_big_pick() { echo "50 20 5 4 2 1 lobby news Big"; }
test_area "big_server_hold: the held k onto #do-not-type" "#lobby | Big - Discord" "#news | Big - Discord
#tavern | Big - Discord
#do-not-type | Big - Discord" check_big_server_hold_run

# big_server_hold: the text channel above the voice channels is
# #do-not-type (its pick leaves honeypots out, but one it cannot tell). The
# check ends there.
WANT_END="is a honeypot: no key pressed there"
check_big_pick() { echo "50 20 5 4 2 1 do-not-type news Big"; }
test_area "big_server_hold: its first channel is #do-not-type" "#do-not-type | Big - Discord" "" check_big_server_hold_run
WANT_END=""

# The same areas under load (task B118): each title follows its move 3 s
# late, past the 1.5 s a step waits, so a honeypot check read at once
# still names the place before and #do-not-type passes as safe.
TITLE_LAG=30
test_area "look: Space \` back onto #do-not-type, titles 3 s late" "$GEN" "$FRIENDS
$PAL
$HP
$LOBBY
$HP
$FRIENDS
$HP" check_look_walks

test_area "panels: [u, Space \` and Return onto #do-not-type, titles 3 s late" "$GEN" "$GEN
$HP
$HP
$GEN
$LOBBY
$GEN
$GEN
$GEN
#rules | Two - Discord
$HP
#rules | Two - Discord
$GEN
$LOBBY
$GEN" check_panels_steps

test_area "list_hold: a server and its j onto #do-not-type, titles 3 s late" "$PAL" "$HP
#no-posting | Srv - Discord" check_list_hold_server

check_big_pick() { echo "50 20 5 4 2 1 lobby news Big"; }
test_area "big_server_hold: the held k onto #do-not-type, titles 3 s late" "#lobby | Big - Discord" "#news | Big - Discord
#tavern | Big - Discord
#do-not-type | Big - Discord" check_big_server_hold_run
TITLE_LAG=0

if [ "$TEST_FAILED" -ne 0 ]; then
   echo "check-honeypot-test failed" >&2
   exit 1
fi
echo "check-honeypot-test passed"
