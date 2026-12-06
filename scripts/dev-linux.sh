#!/bin/sh
# Fast local dev loop for Desktop Phoenix on Linux: build, relaunch with
# LD_PRELOAD and SUNBIRD_DEVTOOLS=1, inspect /health and /logs, reset the
# first-launch modal, and run host tests.
set -eu

REPO=$(CDPATH='' cd -- "$(dirname -- "$0")/.." && pwd)
TARGET="${CARGO_TARGET_DIR:-$REPO/target}"
DATA="${LIBDISCORD_DATA_DIR:-${XDG_DATA_HOME:-$HOME/.local/share}/discord-phoenix}/sunbird"
AUTOSTART="${XDG_CONFIG_HOME:-$HOME/.config}/autostart/sunbird.desktop"
LOG="${SUNBIRD_LOG:-/tmp/sunbird-dev.log}"

find_discord() {
   if [ -n "${DISCORD_APP:-}" ]; then
      if [ ! -f "$DISCORD_APP" ]; then
         echo "No file at DISCORD_APP=$DISCORD_APP" >&2
         exit 1
      fi
      printf '%s\n' "$DISCORD_APP"
      return
   fi
   found=$(command -v discord-phoenix 2>/dev/null || true)
   if [ -z "$found" ]; then
      found=$(ls -t "$PWD"/*[Dd]iscord*.AppImage "$HOME"/Applications/*[Dd]iscord*.AppImage \
         "$HOME"/Downloads/*[Dd]iscord*.AppImage "$HOME"/Desktop/*[Dd]iscord*.AppImage \
         "$HOME"/Applications/*[Pp]hoenix*.AppImage "$HOME"/Downloads/*[Pp]hoenix*.AppImage \
         2>/dev/null | head -n 1 || true)
   fi
   if [ -z "$found" ]; then
      echo "Could not find Discord Phoenix. Set DISCORD_APP=/path/to/Discord.AppImage" >&2
      exit 1
   fi
   printf '%s\n' "$found"
}

api() {
   tok=$(cat "$DATA/debug-shell-token" 2>/dev/null || true)
   curl -fsS -H "X-Sunbird-Token: $tok" "http://127.0.0.1:4242$1"
}

launch() {
   profile="$1"
   lib="$TARGET/$profile/libphoenix.so"
   if [ ! -f "$lib" ]; then
      echo "Missing $lib (run '$0 run' or '$0 release' first)" >&2
      exit 1
   fi
   app=$(find_discord)
   pkill -x discord-phoenix 2>/dev/null || true
   sleep 0.6
   export XDG_RUNTIME_DIR="${XDG_RUNTIME_DIR:-/run/user/$(id -u)}"
   if [ -z "${WAYLAND_DISPLAY:-}" ] && [ -S "$XDG_RUNTIME_DIR/wayland-0" ]; then
      export WAYLAND_DISPLAY="wayland-0"
   fi
   if [ -n "${SUNBIRD_NO_X11:-}" ]; then
      # vimcord-check: keep Discord off the person's X display.
      unset DISPLAY
   else
      export DISPLAY="${DISPLAY:-:0}"
   fi
   if [ -z "${DBUS_SESSION_BUS_ADDRESS:-}" ] && [ -S "$XDG_RUNTIME_DIR/bus" ]; then
      export DBUS_SESSION_BUS_ADDRESS="unix:path=$XDG_RUNTIME_DIR/bus"
   fi
   export SUNBIRD_DEVTOOLS=1
   export LD_PRELOAD="$lib${LD_PRELOAD:+:$LD_PRELOAD}"
   nohup "$app" >"$LOG" 2>&1 </dev/null &
   echo "Launched $app ($profile) with $lib (log: $LOG)"
}

vimcord_usage() {
   cat <<HELP
Usage: $0 vimcord [profile]

Builds the loader (default profile: dev-fast) and plugins/vimcord, copies
vimcord.wasm into
  $DATA/plugins
relaunches Discord Phoenix, and turns vimcord on through the debug shell.
Then try the keys with plugins/vimcord/FEEL.md.

Needs Discord Phoenix on PATH as discord-phoenix, an AppImage in a usual
folder, or DISCORD_APP=/path/to/Discord.AppImage.
HELP
}

# Turns a plugin on once the debug shell answers. The choice is saved, so
# later launches keep it on.
enable_plugin() {
   name="$1"
   deadline=$(($(date +%s) + 60))
   while ! api /health >/dev/null 2>&1; do
      if [ "$(date +%s)" -ge "$deadline" ]; then
         echo "The debug shell did not answer in 60 s; turn $name on in Settings -> Sunbird (log: $LOG)" >&2
         return 1
      fi
      sleep 1
   done
   tok=$(cat "$DATA/debug-shell-token" 2>/dev/null || true)
   if ! curl -fsS -X POST -H "X-Sunbird-Token: $tok" "http://127.0.0.1:4242/plugins/$name/enable" >/dev/null; then
      echo "Could not turn $name on; turn it on in Settings -> Sunbird (log: $LOG)" >&2
      return 1
   fi
   # The shell answers OK even for a plugin that did not load, so check the
   # list it keeps.
   if api /plugins 2>/dev/null | tr -d ' \n' | grep -q "\"name\":\"$name\",\"enabled\":true"; then
      echo "Turned $name on"
   else
      echo "$name is not on after enabling; see '$0 logs' and Settings -> Sunbird (log: $LOG)" >&2
      return 1
   fi
}

vimcord() {
   case "${1:-}" in
      -h|--help|help)
         vimcord_usage
         return
         ;;
   esac
   if ! (find_discord >/dev/null); then
      vimcord_usage >&2
      exit 1
   fi
   profile="${1:-dev-fast}"
   if [ "$profile" = release ]; then
      (cd "$REPO" && cargo build --release -p phoenix-loader)
   else
      (cd "$REPO" && cargo build --profile "$profile" -p phoenix-loader)
   fi
   # Dev packing keeps panic messages, so a trap in the keymap names itself.
   (cd "$REPO" && cargo run --quiet --release -p plugin-pack -- --dev plugins/vimcord --out "$DATA/plugins" >/dev/null)
   echo "Copied vimcord.wasm to $DATA/plugins"
   launch "$profile"
   # Discord is up and vimcord installed either way; a failed enable only warns.
   enable_plugin vimcord || true
}

vimcord_check_usage() {
   cat <<HELP
Usage: $0 vimcord-check [profile]

Tests vimcord in live Discord Phoenix with nobody at the keyboard. Starts a
headless sway with its own WAYLAND_DISPLAY (never your desktop), runs
'$0 vimcord [profile]' inside it, sends the keys from
plugins/vimcord/FEEL.md with wtype, and fails on any 'panicked' line in the
log or when Discord exits. It opens the most recent channel with Ctrl+K and
Return first, and types INSERT text only into the quick switcher, so nothing
is ever sent. Where it can, it checks the effect: the window title for J, K,
gt and gT, a screenshot for j, k, G, gg and Space Space. Titles are never
printed. It types abc into the message box (never sent, emptied after) to
show NORMAL's keys leave the box alone, and saves a screenshot after each
step in VIMCORD_CHECK_SHOTS (default: a new /tmp/vimcord-shots.* folder) to
look at: the status bar's mode along the window's bottom, the box reading
abcx, no message opened to edit. They show your chats, so delete them after.
It also types xyz123; X ! in NORMAL into the empty message box and fails if the
screen changes, then checks that i and text still type (the box is emptied after).
It also checks that the status bar changes on i, Escape, a lone g and the key
after it, and that u and d page the messages (opening the next channel with J
until one is long enough), and fails when a page glides in place of a jump.
Then Ctrl-o and Ctrl-i (the title changes), ]u and [u (says whether the title
changed), and Space i, Space p and ? (the screen left of the member list
changes), each closed with Escape. It never sends mute, deafen, disconnect or
mark-read, which change the account.

Needs sway, swaymsg, wtype, grim and jq, and Discord Phoenix logged in. Refuses
to run while Discord Phoenix or another debug shell is already running.
Log: SUNBIRD_LOG (default: /tmp/sunbird-vimcord-check.log).
HELP
}

# wtype gives each key it types the next keycode in a keymap of its own, but
# vimcord matches evdev codes (the physical key). Releasing keys that are not
# down first fills wtype's keymap so each key below lands on its US-layout
# evdev code: Escape on 1, j on 36, Space on 57, Down on 108, Page Down
# (Next) on 109. sway drops those releases. Modifiers and locks take F13-F29
# in their slots so nothing can latch. The keymap must reach Page Down:
# Discord reads the keys vimcord sends through it, and a Page Down past its
# end has no keysym, so j, d and G did nothing here (task B8).
WTYPE_US="-p Escape -p 1 -p 2 -p 3 -p 4 -p 5 -p 6 -p 7 -p 8 -p 9 -p 0 -p minus
   -p equal -p BackSpace -p Tab -p q -p w -p e -p r -p t -p y -p u -p i -p o -p p
   -p bracketleft -p bracketright -p Return -p F13 -p a -p s -p d -p f -p g -p h
   -p j -p k -p l -p semicolon -p apostrophe -p grave -p F14 -p backslash -p z
   -p x -p c -p v -p b -p n -p m -p comma -p period -p slash -p F15 -p KP_Multiply
   -p F16 -p space -p F17 -p F1 -p F2 -p F3 -p F4 -p F5 -p F6 -p F7 -p F8 -p F9
   -p F10 -p F18 -p F19 -p KP_7 -p KP_8 -p KP_9 -p KP_Subtract -p KP_4 -p KP_5
   -p KP_6 -p KP_Add -p KP_1 -p KP_2 -p KP_3 -p KP_0 -p KP_Decimal -p F20 -p F21
   -p less -p F11 -p F12 -p F22 -p F23 -p F24 -p F25 -p F26 -p F27 -p KP_Separator
   -p KP_Enter -p F28 -p KP_Divide -p Print -p F29 -p Linefeed -p Home -p Up
   -p Prior -p Left -p Right -p End -p Down -p Next"

# Sends wtype commands (e.g. -k j, or -M shift -k g -m shift) on US evdev codes.
check_keys() {
   # shellcheck disable=SC2086 # WTYPE_US is a word list on purpose.
   timeout 10 wtype $WTYPE_US -d 40 "$@"
}

# The focused window's title in the headless sway.
check_title() {
   swaymsg -t get_tree 2>/dev/null \
      | jq -r '[.. | objects | select(.focused? == true) | .name // ""][0] // ""'
}

# A checksum of what the headless output shows now.
check_shot() {
   grim -o HEADLESS-1 - 2>/dev/null | cksum | cut -d ' ' -f 1
}

# Saves what the headless output shows after a step as NN-<what>.png in
# SHOT_DIR, to look at afterwards: the status bar's mode, the message box.
check_snap() {
   SHOT_N=$((SHOT_N + 1))
   name=$(printf '%02d-%s' "$SHOT_N" "$1" | tr -c 'A-Za-z0-9-' '_')
   grim -o HEADLESS-1 "$SHOT_DIR/$name.png" 2>/dev/null || true
}

check_fail() {
   echo "FAIL: $*" >&2
   CHECK_FAILED=1
}

# Fails the check when the log has a panic or Discord is gone. Returns 1 then.
check_alive() {
   if grep -n 'panicked' "$LOG" >/dev/null 2>&1; then
      check_fail "panic after '$1':"
      grep -n 'panicked' "$LOG" | head -n 3 | cut -c 1-300 >&2
      return 1
   fi
   if ! kill -0 "$DISCORD_PID" 2>/dev/null; then
      check_fail "Discord exited after '$1' (log: $LOG)"
      tail -n 20 "$LOG" >&2
      return 1
   fi
}

# Sends keys, waits for Discord to react, and checks it is still alive.
# Usage: check_step <what> <wtype commands...>
check_step() {
   what="$1"
   shift
   echo "-- $what"
   if ! check_keys "$@"; then
      check_fail "wtype could not send '$what'"
      return 1
   fi
   sleep 1.5
   check_snap "$what"
   check_alive "$what"
}

# Effect checks. A changed title or screen shows the key did something.
# Titles name the person's channels and servers, so they are never printed.
check_title_changes() {
   what="$1"
   shift
   before=$(check_title)
   check_step "$what" "$@" || return 1
   after=$(check_title)
   if [ "$before" = "$after" ]; then
      check_fail "'$what' left the window title as it was"
   else
      echo "   title changed"
   fi
}

# As check_title_changes, for a key whose effect depends on the account
# (an unread channel to go to): says what it saw and never fails on it.
check_title_note() {
   what="$1"
   shift
   before=$(check_title)
   check_step "$what" "$@" || return 1
   if [ "$before" = "$(check_title)" ]; then
      echo "   title unchanged (no unread channel?)"
   else
      echo "   title changed"
   fi
}

# The headless output's size, which check_bar's strip follows.
CHECK_W=1280
CHECK_H=800

# A checksum of the window's bottom 20 pixels, where vimcord's status bar lies.
check_bar() {
   # grim takes -o or -g, not both; HEADLESS-1 is the only output, at 0,0.
   grim -g "0,$((CHECK_H - 20)) ${CHECK_W}x20" - 2>/dev/null | cksum | cut -d ' ' -f 1
}

check_bar_changes() {
   what="$1"
   shift
   before=$(check_bar)
   check_step "$what" "$@" || return 1
   after=$(check_bar)
   if [ "$before" = "$after" ]; then
      check_fail "'$what' left the status bar as it was"
   else
      echo "   status bar changed"
   fi
}

check_screen_changes() {
   what="$1"
   shift
   before=$(check_shot)
   check_step "$what" "$@" || return 1
   after=$(check_shot)
   if [ "$before" = "$after" ]; then
      check_fail "'$what' changed nothing on screen"
   else
      echo "   screen changed"
   fi
}

# Everything left of the member list and above the status bar: the member
# list's activity timers tick every second, which no key causes.
CHECK_MAIN="0,0 1010x780"

# A checksum of the window without the member list and the status bar.
check_main() {
   grim -g "$CHECK_MAIN" - 2>/dev/null | cksum | cut -d ' ' -f 1
}

check_main_changes() {
   what="$1"
   shift
   before=$(check_main)
   check_step "$what" "$@" || return 1
   if [ "$before" = "$(check_main)" ]; then
      check_fail "'$what' changed nothing on screen"
   else
      echo "   screen changed"
   fi
}

# Checksums of the window without the member list, one every 0.2 s for
# 1.6 s, so a blinking cursor shows in both of its states.
check_shots() {
   for _ in 1 2 3 4 5 6 7 8; do
      check_main
      sleep 0.2
   done
}

# Fails when the keys change what the screen shows: no checksum after them
# matches one from before, blinking cursor or not.
check_screen_same() {
   what="$1"
   shift
   before=$(check_shots)
   check_step "$what" "$@" || return 1
   after=$(check_shots)
   for shot in $after; do
      case " $(echo $before) " in
         *" $shot "*)
            echo "   screen unchanged"
            return 0
            ;;
      esac
   done
   check_fail "'$what' changed the screen"
}

# The message list's middle, clear of the sidebars, the header and the
# message box with its blinking cursor.
CHECK_LIST="340,90 560x480"

# A checksum of the message list's middle now.
check_list() {
   grim -g "$CHECK_LIST" - 2>/dev/null | cksum | cut -d ' ' -f 1
}

# A page glide takes about 450 ms, some 17 grabs at grim's pace; a jump
# changes the list once, plus up to 4 frames while an image fades in.
CHECK_MOST_CHANGES=8

# Sends the keys, then takes the list's checksum as fast as grim allows for
# about a second, keeping the frames as jump-<what>-N.png. Sets CHANGES to
# how often it changed: 0 when the list did not move.
check_list_frames() {
   what="$1"
   shift
   tag=$(printf '%s' "$what" | tr -c 'A-Za-z0-9' '_')
   rm -f "$SHOT_DIR/jump-$tag"-*.png
   before=$(check_list)
   CHANGES=0
   if ! check_keys "$@"; then
      check_fail "wtype could not send '$what'"
      return 1
   fi
   frames=""
   n=0
   end=$(($(date +%s%N) + 1200000000))
   while [ "$(date +%s%N)" -lt "$end" ]; do
      frame="$SHOT_DIR/jump-$tag-$(printf %03d "$((n + 1))").png"
      # A failed grab is skipped, not counted as a frame.
      grim -g "$CHECK_LIST" "$frame" 2>/dev/null || continue
      n=$((n + 1))
      frames="$frames $(cksum <"$frame" | cut -d ' ' -f 1)"
   done
   last=$before
   for frame in $frames; do
      if [ "$frame" != "$last" ]; then
         CHANGES=$((CHANGES + 1))
         last=$frame
      fi
   done
   echo "   $n frames, $CHANGES changes"
}

# Says whether a page scroll jumped or glided, and fails when it glided or
# did not move the list. The first frames after a jump already show the list
# a page on; a glide passes through frames between, each a change. vimcord
# holds the no-page-glide tweak, so pages must jump; a glide's frames stay in
# SHOT_DIR.
check_list_jumps() {
   what="$1"
   shift
   echo "-- $what"
   check_list_frames "$what" "$@" || return 1
   check_snap "$what"
   tag=$(printf '%s' "$what" | tr -c 'A-Za-z0-9' '_')
   if [ "$CHANGES" -eq 0 ]; then
      check_fail "'$what' did not scroll the messages"
   elif [ "$CHANGES" -gt "$CHECK_MOST_CHANGES" ]; then
      check_fail "'$what' glided: the list changed $CHANGES times (jump-$tag-*.png in $SHOT_DIR)"
   else
      echo "   jumped"
      rm -f "$SHOT_DIR/jump-$tag"-*.png
   fi
   check_alive "$what"
}

# Opens the next channel (J) until one is long enough that u scrolls it, at
# most 6 tries, so u and d have pages to move. Returns 1 when none was.
check_long_channel() {
   for _ in 1 2 3 4 5 6; do
      echo "-- u: is this channel longer than a page?"
      check_list_frames "u probe" -k u || return 1
      if [ "$CHANGES" -gt 0 ]; then
         rm -f "$SHOT_DIR"/jump-u_probe-*.png
         check_step "d back to the newest" -k d || return 1
         return 0
      fi
      check_step "J: try the next channel" -M shift -k j -m shift -s 1500 || return 1
   done
   rm -f "$SHOT_DIR"/jump-u_probe-*.png
   check_fail "no channel of 6 was long enough to page with u and d"
   return 1
}

vimcord_check_cleanup() {
   if [ -n "${DISCORD_PID:-}" ]; then
      kill "$DISCORD_PID" 2>/dev/null || true
      sleep 2
   fi
   [ -n "${HOLD_PID:-}" ] && kill "$HOLD_PID" 2>/dev/null
   [ -n "${SWAY_PID:-}" ] && kill "$SWAY_PID" 2>/dev/null
   [ -n "${CHECK_DIR:-}" ] && rm -f "$CHECK_DIR/config" "$CHECK_DIR/env" "$CHECK_DIR/sway.log"
   [ -n "${CHECK_DIR:-}" ] && rmdir "$CHECK_DIR" 2>/dev/null
   if [ "${SHOT_N:-0}" -gt 0 ]; then
      echo "Screenshots: $SHOT_DIR (they show your chats: delete them once you have looked)"
   fi
   return 0
}

vimcord_check() {
   case "${1:-}" in
      -h|--help|help)
         vimcord_check_usage
         return
         ;;
   esac
   for tool in sway swaymsg wtype grim jq; do
      if ! command -v "$tool" >/dev/null 2>&1; then
         echo "vimcord-check needs $tool" >&2
         exit 1
      fi
   done
   if pgrep -x discord-phoenix >/dev/null 2>&1 || api /health >/dev/null 2>&1; then
      echo "Discord Phoenix is running; close it first (vimcord-check never closes yours)" >&2
      exit 1
   fi
   LOG="${SUNBIRD_LOG:-/tmp/sunbird-vimcord-check.log}"
   CHECK_FAILED=0
   CHECK_DIR=$(mktemp -d "${TMPDIR:-/tmp}/vimcord-check.XXXXXX")
   SHOT_DIR="${VIMCORD_CHECK_SHOTS:-}"
   if [ -z "$SHOT_DIR" ]; then
      SHOT_DIR=$(mktemp -d "${TMPDIR:-/tmp}/vimcord-shots.XXXXXX")
   fi
   mkdir -p "$SHOT_DIR"
   SHOT_N=0
   trap vimcord_check_cleanup EXIT
   trap 'exit 1' INT TERM
   cat >"$CHECK_DIR/config" <<EOF
output HEADLESS-1 resolution ${CHECK_W}x${CHECK_H}
exec sh -c 'printf "%s %s\\n" "\$WAYLAND_DISPLAY" "\$SWAYSOCK" >"$CHECK_DIR/env.part" && mv "$CHECK_DIR/env.part" "$CHECK_DIR/env"'
EOF
   # Headless and with no input devices: nothing here reaches the desktop.
   env -u WAYLAND_DISPLAY -u DISPLAY -u SWAYSOCK WLR_BACKENDS=headless WLR_LIBINPUT_NO_DEVICES=1 \
      sway -c "$CHECK_DIR/config" >"$CHECK_DIR/sway.log" 2>&1 &
   SWAY_PID=$!
   deadline=$(($(date +%s) + 20))
   while [ ! -s "$CHECK_DIR/env" ]; do
      if [ "$(date +%s)" -ge "$deadline" ] || ! kill -0 "$SWAY_PID" 2>/dev/null; then
         echo "Headless sway did not start:" >&2
         cat "$CHECK_DIR/sway.log" >&2
         exit 1
      fi
      sleep 0.2
   done
   read -r WAYLAND_DISPLAY SWAYSOCK <"$CHECK_DIR/env"
   export WAYLAND_DISPLAY SWAYSOCK
   echo "Headless sway on $WAYLAND_DISPLAY"
   # A virtual keyboard held for the whole check, so the seat keeps one and
   # Discord's wl_keyboard lives between the wtype runs.
   # shellcheck disable=SC2086 # WTYPE_US is a word list on purpose.
   timeout 3600 wtype $WTYPE_US -s 3600000 &
   HOLD_PID=$!

   SUNBIRD_NO_X11=1 vimcord "${1:-}"
   if ! api /plugins 2>/dev/null | tr -d ' \n' | grep -q '"name":"vimcord","enabled":true'; then
      echo "FAIL: vimcord is not on (log: $LOG)" >&2
      exit 1
   fi
   # Discord's pid from its window: the AppImage hands Discord to init, so
   # the launched pid is not Discord's.
   deadline=$(($(date +%s) + 60))
   DISCORD_PID=""
   while [ -z "$DISCORD_PID" ]; do
      if [ "$(date +%s)" -ge "$deadline" ]; then
         echo "FAIL: no Discord window in the headless sway in 60 s (log: $LOG)" >&2
         exit 1
      fi
      sleep 1
      DISCORD_PID=$(swaymsg -t get_tree 2>/dev/null \
         | jq -r '[.. | objects | select(.app_id? // "" | length > 0) | .pid][0] // ""')
   done
   # Let Discord load before the keys.
   sleep "${VIMCORD_CHECK_SETTLE:-10}"
   check_alive "start" || exit 1

   # Ctrl+K and Return are not vimcord's: they open the most recent channel
   # from the quick switcher, so J/K and j/k have a channel to act on.
   check_title_changes "open a channel (Ctrl+K Return)" -M ctrl -k k -m ctrl -s 800 -k Return || exit 1
   # The message box has focus now, as it has by default. With text in it,
   # NORMAL's keys must leave it alone: k must not open the last message to
   # edit, gg and G must not move the cursor, so x lands after abc. Look at
   # the screenshots: the status bar shows the mode, the box reads abcx.
   # Nothing is sent: no Return, and the box is emptied after.
   check_step "i abc Escape in the message box" -k i -k a -k b -k c -s 300 -k Escape || exit 1
   check_step "gg with text in the message box" -k g -k g || exit 1
   check_step "G with text in the message box" -M shift -k g -m shift || exit 1
   check_step "k with text in the message box" -k k || exit 1
   check_step "j with text in the message box" -k j || exit 1
   check_bar_changes "i: the status bar shows INSERT" -k i || exit 1
   check_bar_changes "x Escape: the box reads abcx, the bar NORMAL" -k x -s 300 -k Escape || exit 1
   check_bar_changes "g: the status bar shows g pending" -k g || exit 1
   check_bar_changes "j clears the pending g" -k j || exit 1
   check_step "empty the message box" -k i -M ctrl -k a -m ctrl -k BackSpace -s 300 -k Escape || exit 1
   # NORMAL holds every printable key, bound or not, so none of them types
   # into the empty message box: the screen stays as it was. INSERT still
   # types, and the box is emptied again after.
   check_screen_same "xyz123; X ! in NORMAL: the box stays empty" -k x -k y -k z -k 1 -k 2 -k 3 \
      -k semicolon -M shift -k x -k 1 -m shift || exit 1
   check_screen_changes "i def: INSERT still types" -k i -k d -k e -k f || exit 1
   check_step "empty the message box again" -M ctrl -k a -m ctrl -k BackSpace -s 300 -k Escape || exit 1
   # Starts at the newest message: k scrolls up first, j back down.
   check_screen_changes "k" -k k -k k -k k || exit 1
   check_screen_changes "j" -k j -k j -k j || exit 1
   check_screen_changes "gg" -k g -k g || exit 1
   check_screen_changes "G" -M shift -k g -m shift || exit 1
   # From the newest message (G pages down past it), u pages up and d back
   # down: both must move the list.
   if check_long_channel; then
      check_step "G: to the newest message" -M shift -k g -m shift || exit 1
      check_list_jumps "u after G" -k u || exit 1
      check_list_jumps "d after u" -k d || exit 1
   fi
   check_title_changes "J" -M shift -k j -m shift || exit 1
   check_title_changes "K" -M shift -k k -m shift || exit 1
   check_title_changes "gt" -k g -k t || exit 1
   check_title_changes "gT" -k g -M shift -k t -m shift || exit 1
   # Back to the server gt left, then forward again.
   check_title_changes "Ctrl-o: back" -M ctrl -k o -m ctrl || exit 1
   check_title_changes "Ctrl-i: forward" -M ctrl -k i -m ctrl || exit 1
   check_screen_changes "Space Space" -k space -k space || exit 1
   check_screen_changes "Escape" -k Escape || exit 1
   # The text goes into the quick switcher's search, never a message box.
   check_step "Ctrl+K, i hello Escape" -M ctrl -k k -m ctrl -s 800 \
      -k i -k h -k e -k l -k l -k o -s 300 -k Escape || exit 1
   # The Escape above only emptied the quick switcher's search; this one
   # closes it.
   check_step "Escape closes the quick switcher" -k Escape || exit 1
   # Back in NORMAL, k scrolls and types nothing. Not j: the channel opens at
   # its newest message, where Page Down has nowhere to go.
   check_screen_changes "k after Escape" -k k -k k -k k || exit 1
   # Discord's own panels. ]u needs an unread channel, which the account may
   # not have, so it only says what it saw. Mute, deafen, disconnect and
   # mark-read change the account and are never sent here.
   check_title_note "]u: next unread channel" -k bracketright -k u || exit 1
   check_title_note "[u: back to the previous unread channel" -k bracketleft -k u || exit 1
   check_main_changes "Space i: the inbox opens" -k space -k i || exit 1
   check_main_changes "Escape closes the inbox" -k Escape || exit 1
   check_main_changes "Space p: the pins open" -k space -k p || exit 1
   check_main_changes "Escape closes the pins" -k Escape || exit 1
   check_main_changes "?: the vimcord keys page opens" -M shift -k slash -m shift || exit 1
   check_main_changes "Escape closes the keys page" -k Escape || exit 1

   if [ "$CHECK_FAILED" -ne 0 ]; then
      echo "vimcord-check failed (log: $LOG)" >&2
      exit 1
   fi
   echo "vimcord-check passed: no panic, every key had its effect"
}

cmd="${1:-run}"
case "$cmd" in
   run)
      (cd "$REPO" && cargo build --profile dev-fast -p phoenix-loader)
      launch dev-fast
      ;;
   release)
      (cd "$REPO" && cargo build --release -p phoenix-loader)
      launch release
      ;;
   launch)
      launch "${2:-dev-fast}"
      ;;
   reset)
      rm -f "$DATA/launcher.conf"
      echo "Removed $DATA/launcher.conf"
      launch "${2:-dev-fast}"
      ;;
   health)
      api /health
      echo
      ;;
   logs)
      api /logs | tail -n "${2:-40}"
      ;;
   status)
      echo "=== Running ==="
      ps -u "$USER" -o pid,comm | grep discord || echo "(not running)"
      echo "=== launcher.conf ($DATA/launcher.conf) ==="
      cat "$DATA/launcher.conf" 2>/dev/null || echo "(missing)"
      echo "=== autostart ($AUTOSTART) ==="
      cat "$AUTOSTART" 2>/dev/null || echo "(not set)"
      ;;
   vimcord)
      vimcord "${2:-}"
      ;;
   vimcord-check)
      vimcord_check "${2:-}"
      ;;
   test)
      (cd "$REPO" && cargo test -p phoenix-ui-desktop -p phoenix-runtime -p phoenix-runtime-desktop)
      ;;
   install-launcher)
      app=$(find_discord)
      sh "$REPO/scripts/sunbird-linux.sh" "$app"
      ;;
   uninstall)
      sh "$REPO/scripts/sunbird-linux.sh" --uninstall
      ;;
   -h|--help|help)
      cat <<HELP
Usage: $0 <command>

  run               Build dev-fast and relaunch Discord (default)
  release           Build release and relaunch Discord
  launch [profile]  Relaunch without rebuilding (default: dev-fast)
  reset [profile]   Delete launcher.conf (re-triggers onboarding) and relaunch
  health            Show GET /health JSON
  logs [n]          Show last n runtime log lines (default: 40)
  status            Show running PIDs, launcher.conf, and autostart entry
  vimcord [profile] Build and install vimcord, relaunch Discord, turn it on
  vimcord-check [profile]
                    Test vimcord's keys in Discord in a headless sway
  test              Run Rust unit tests
  install-launcher  Install ~/.local/share/sunbird/sunbird from local script
  uninstall         Uninstall launcher and autostart entry

Environment:
  DISCORD_APP       Path to Discord Phoenix binary or AppImage
  CARGO_TARGET_DIR  Override Cargo target directory (default: <repo>/target)
  SUNBIRD_LOG       Output log file (default: /tmp/sunbird-dev.log)
HELP
      ;;
   *)
      echo "Unknown command: $cmd (try '$0 help')" >&2
      exit 1
      ;;
esac
