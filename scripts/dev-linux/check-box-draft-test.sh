# shellcheck shell=sh
# Offline test that vimcord-check leaves a draft in the person's message box
# alone (task B158), with no Discord: wtype, the clipboard, grim and time are
# stand-ins. The stand-in box has a caret and a selection and does what
# Discord's does with the keys: letters replace the selection, BackSpace
# deletes it or the letter before the caret, Ctrl+A selects all, Ctrl+C
# copies the selection and leaves the clipboard alone when there is none.
# With a draft in the box, no Ctrl+A, BackSpace or typed letter may be sent
# and the draft stays. With an empty box the steps run and leave it empty.
# Run: sh scripts/dev-linux/check-box-draft-test.sh

REPO=$(cd "$(dirname "$0")/../.." && pwd)
WORK=$(mktemp -d "${TMPDIR:-/tmp}/check-box-draft-test.XXXXXX")
# shellcheck source=check-lib.sh
. "$REPO/scripts/dev-linux/check-lib.sh"
# shellcheck source=check-box.sh
. "$REPO/scripts/dev-linux/check-box.sh"

# --- The stand-in message box ---------------------------------------------

# fake_reset <text> <caret>: the box holds text, its caret after that many
# letters. Moving to another place (J, Space `) opens one with an empty box.
fake_reset() {
   TEXT=$1
   CARET=$2
   ANCHOR=$2
   INSERT=0
   MOVED=0
   BAD=""
   CHECK_FAILED=0
   COPY_WORKS=1
   SHIFT_LOST=0
   : >"$WORK/clipboard"
}

# Replaces what is selected with $1, the caret after it.
fake_insert() {
   from=$CARET
   to=$ANCHOR
   [ "$from" -le "$to" ] || { from=$ANCHOR; to=$CARET; }
   TEXT="$(printf %s "$TEXT" | head -c "$from")$1$(printf %s "$TEXT" | tail -c "+$((to + 1))")"
   CARET=$((from + ${#1}))
   ANCHOR=$CARET
}

# Prints what is selected.
fake_copy() {
   from=$CARET
   to=$ANCHOR
   [ "$from" -le "$to" ] || { from=$ANCHOR; to=$CARET; }
   printf %s "$TEXT" | head -c "$to" | tail -c "+$((from + 1))"
}

# fake_move <by> <shift held>: a plain arrow only drops a selection.
fake_move() {
   if [ -z "$2" ] && [ "$CARET" -ne "$ANCHOR" ]; then
      if [ "$1" -lt 0 ]; then
         [ "$CARET" -le "$ANCHOR" ] || CARET=$ANCHOR
      else
         [ "$CARET" -ge "$ANCHOR" ] || CARET=$ANCHOR
      fi
   else
      to=$((CARET + $1))
      if [ "$to" -ge 0 ] && [ "$to" -le "${#TEXT}" ]; then CARET=$to; fi
   fi
   [ -n "$2" ] || ANCHOR=$CARET
}

fake_key() {
   if [ "$INSERT" -eq 0 ]; then
      case "$1" in
         i) INSERT=1 ;;
         grave | shift+j)
            # Another place: its own box, empty.
            MOVED=$((MOVED + 1))
            TEXT=""
            CARET=0
            ANCHOR=0
            ;;
      esac
      return 0
   fi
   case "$1" in
      shift+*)
         if [ "$SHIFT_LOST" -gt 0 ]; then
            SHIFT_LOST=$((SHIFT_LOST - 1))
            set -- "${1#shift+}"
         fi
         ;;
   esac
   case "$1" in
      Escape) INSERT=0 ;;
      Left) fake_move -1 "" ;;
      Right) fake_move 1 "" ;;
      shift+Left) fake_move -1 shift ;;
      shift+Right) fake_move 1 shift ;;
      ctrl+c)
         if [ "$CARET" -ne "$ANCHOR" ] && [ "$COPY_WORKS" -eq 1 ]; then
            fake_copy >"$WORK/clipboard"
         fi
         ;;
      ctrl+a)
         [ "$MOVED" -gt 0 ] || BAD="$BAD $1"
         ANCHOR=0
         CARET=${#TEXT}
         ;;
      BackSpace)
         [ "$MOVED" -gt 0 ] || BAD="$BAD $1"
         if [ "$CARET" -eq "$ANCHOR" ] && [ "$CARET" -gt 0 ]; then
            ANCHOR=$((CARET - 1))
         fi
         fake_insert ""
         ;;
      *)
         [ "$MOVED" -gt 0 ] || BAD="$BAD $1"
         fake_insert "${1#shift+}"
         ;;
   esac
}

check_keys() {
   mods=""
   while [ $# -gt 0 ]; do
      case "$1" in
         -M) mods="$mods$2+" ;;
         -m) mods="" ;;
         -k) fake_key "$mods$2" ;;
      esac
      shift 2
   done
   return 0
}

wl-copy() { printf %s "$1" >"$WORK/clipboard"; }
wl-paste() { cat "$WORK/clipboard"; }
check_clipboard() { cat "$WORK/clipboard"; }
check_box_shots() { echo "box:$TEXT"; }
check_caret_looks() { echo $((1 + INSERT)); }
# The bar and the title change with every look and every move.
check_bar() {
   echo look >>"$WORK/looks"
   wc -l <"$WORK/looks"
}
check_title() { echo "place $MOVED"; }
check_honeypot_title_moved() { [ "$1" != "$(check_title)" ]; }
check_honeypot_moved() { return 1; }
check_list_put() { shift; check_keys "$@"; }
check_snap() { :; }
check_alive() { :; }
sleep() { :; }

# --- The cases ------------------------------------------------------------

TEST_FAILED=0
# test_case <case> <problem, or empty>
test_case() {
   if [ -z "$2" ]; then
      echo "ok $1"
   else
      echo "FAIL $1: $2"
      TEST_FAILED=1
   fi
}

# test_draft <case> <caret>: the probe on a box that holds a draft.
test_draft() {
   fake_reset "$3" "$2"
   found=0
   check_box_probe >/dev/null 2>&1 || found=$?
   problem=""
   [ "$found" -eq 1 ] || problem="the probe answered $found, not 1 (not usable)"
   [ "$TEXT" = "$3" ] || problem="the draft now reads '$TEXT'"
   [ -z "$BAD" ] || problem="sent$BAD; the draft now reads '$TEXT'"
   [ "$INSERT" -eq 0 ] || problem="left in INSERT"
   test_case "$1" "$problem"
}
test_draft "probe: a draft, the caret at its end" 5 draft
test_draft "probe: a draft, the caret at its start" 0 draft
test_draft "probe: a draft, the caret inside it" 2 draft
test_draft "probe: a draft of one letter, the caret before it" 0 d

# The clipboard says nothing: q may be typed, but the draft must stay and
# the place must not pass as usable.
fake_reset draft 5
COPY_WORKS=0
found=0
check_box_probe >/dev/null 2>&1 || found=$?
problem=""
[ "$found" -ne 0 ] || problem="the probe called the place usable"
[ "$TEXT" = draft ] || problem="the draft now reads '$TEXT'"
test_case "probe: a draft the clipboard does not show" "$problem"

# Shift is lost in the first read (its two arrows) and works after it.
fake_reset draft 5
SHIFT_LOST=2
found=0
check_box_probe >/dev/null 2>&1 || found=$?
problem=""
[ "$found" -eq 1 ] || problem="the probe answered $found, not 1 (not usable)"
[ "$TEXT" = draft ] || problem="the draft now reads '$TEXT'"
test_case "probe: a draft, Shift lost in the first read" "$problem"

fake_reset "" 0
found=0
check_box_probe >/dev/null 2>&1 || found=$?
problem=""
[ "$found" -eq 0 ] || problem="the probe answered $found, not 0"
[ -z "$TEXT" ] || problem="the box now reads '$TEXT'"
test_case "probe: an empty box is usable and left empty" "$problem"

# The whole area: it goes on to a place with an empty box and leaves that
# empty; BAD holds what was sent to the first box. The steps may exit, so they run in a subshell.
# test_area <case> <text> <moves wanted>
test_area() {
   fake_reset "$2" "${#2}"
   out=$( (
      trap 'echo "fake: moved=$MOVED text=$TEXT failed=$CHECK_FAILED bad=$BAD"' EXIT
      check_box_steps
   ) 2>&1)
   got=$(echo "$out" | sed -n 's/^fake: //p')
   want="moved=$3 text= failed=0 bad="
   # In the place the check may type in, keys are only counted when a draft
   # was there.
   [ -n "$2" ] || got="${got%%bad=*}bad="
   problem=""
   [ "$got" = "$want" ] || problem="got '$got', wanted '$want': $(echo "$out" | grep FAIL | head -n 1)"
   case "$out" in *"ctrl+a"*) problem="sent Ctrl+A" ;; esac
   test_case "$1" "$problem"
}
test_area "box area: walks on from a draft" draft 1
test_area "box area: an empty box is left empty" "" 0

rm -r "$WORK"
if [ "$TEST_FAILED" -ne 0 ]; then
   echo "check-box-draft-test failed" >&2
   exit 1
fi
echo "check-box-draft-test passed"
