# shellcheck shell=sh
# vimcord-check's steps for a double click on a message: a plugin handler
# that answers reply (phoenix.ui.onEvent("rowDoubleTap") pressing "reply")
# should put a reply to that message in the message box, with no menu. The
# headless sway has no pointer, so virtual-pointer.py beside this file makes
# one on zwlr_virtual_pointer_v1 for the clicks. The handler is a small JS
# plugin installed through the debug shell for this area only and removed
# after it. Escape drops the reply; Return is never pressed, so nothing is
# sent. Sourced by vimcord-check.sh.

CHECK_DOUBLE_CLICK_PLUGIN=check-double-click

# Where to double-click: a row of the message list, in its left padding,
# left of the avatar. There a click never lands on the hover bar at the
# row's top right (its first buttons react), an avatar (a profile), a link
# or a picture. check_double_click_measure sets it from the newest message's
# row; VIMCORD_CHECK_DOUBLE_CLICK_AT ("X Y") sets it by hand instead.
CHECK_DOUBLE_CLICK_AT=""

# The strip just above the message box, where Discord draws the reply bar
# ("Replying to ...", y 672-706 at 1280x800) over the bottom of the message
# list: its words only, not the box's blinking caret below it nor the toasts
# at the right. check_double_click_measure sets it; when it cannot and
# VIMCORD_CHECK_DOUBLE_CLICK_AT is set, the area reads the strip 8 px into a
# list at x 392 (where it was at 1280x800 when B76 measured it).
CHECK_REPLY_BAR=""

# A checksum of the strip, or "no-grab" when grim could not take it (two
# failed grabs must not read as an unchanged strip). The first grab after the
# clicks got the frame from before them (no reply bar in it, while one taken
# right after had the bar), so a first grab is thrown away. Not named
# check_reply_bar: check-keys-page.sh has one (the escape ladder's grab of the
# 'Replying to' words), and this file, sourced after it, would replace it
# (task B91).
check_double_click_reply_bar() {
   grim -g "$CHECK_REPLY_BAR" - >/dev/null 2>&1 || true
   grab=$(grim -g "$CHECK_REPLY_BAR" - 2>/dev/null | cksum | cut -d ' ' -f 1)
   # cksum of nothing: grim wrote no picture.
   if [ "$grab" = 4294967295 ]; then
      echo no-grab
   else
      echo "$grab"
   fi
}

# Grabs the strip until it differs from $2 ("differs") or matches it
# ("same"), for up to about 3 s, and prints the last grab. One grab right
# after the clicks or Escape can still hold the frame from before them
# (task B92), so one unchanged grab proves nothing.
check_double_click_strip_until() {
   want="$1"
   ref="$2"
   reads=0
   while :; do
      grab=$(check_double_click_reply_bar)
      reads=$((reads + 1))
      if [ "$grab" != no-grab ]; then
         if [ "$want" = differs ] && [ "$grab" != "$ref" ]; then
            break
         fi
         if [ "$want" = same ] && [ "$grab" = "$ref" ]; then
            break
         fi
      fi
      if [ "$reads" -ge 6 ]; then
         break
      fi
      sleep 0.5
   done
   if [ "$reads" -gt 1 ]; then
      echo "   (the strip was read $reads times, 0.5 s apart)" >&2
   fi
   echo "$grab"
}

# Plays virtual-pointer.py's actions on the headless output.
check_pointer() {
   timeout 20 python3 "$REPO/scripts/dev-linux/virtual-pointer.py" "$CHECK_W" "$CHECK_H" "$@"
}

# The debug shell, with a method and a body: api in dev-linux.sh only GETs.
check_double_click_api() {
   method="$1"
   path="$2"
   shift 2
   tok=$(cat "$DATA/debug-shell-token" 2>/dev/null || true)
   curl -fsS -X "$method" -H "X-Sunbird-Token: $tok" "$@" "http://127.0.0.1:4242$path"
}

# Removes the plugin through the debug shell, or, with Discord gone, its file
# (plugins/<name>.js). vimcord_check_cleanup calls this too while
# CHECK_DOUBLE_CLICK_INSTALLED is 1, so an interrupted check leaves no plugin.
check_double_click_uninstall() {
   CHECK_DOUBLE_CLICK_INSTALLED=0
   if check_double_click_api DELETE "/plugins/$CHECK_DOUBLE_CLICK_PLUGIN" >/dev/null 2>&1; then
      echo "   the double click plugin was removed"
   elif rm -f "$DATA/plugins/$CHECK_DOUBLE_CLICK_PLUGIN.js"; then
      echo "   the debug shell did not answer; removed plugins/$CHECK_DOUBLE_CLICK_PLUGIN.js"
   else
      check_fail "could not remove the $CHECK_DOUBLE_CLICK_PLUGIN plugin"
   fi
}

# Where the Discord window's content starts on the headless screen, "X Y":
# sway's title bar sits above it (26 px at 1280x800). Window pixels, as
# Phoenix logs them, are screen pixels less this.
check_double_click_origin() {
   swaymsg -t get_tree 2>/dev/null | jq -r --argjson pid "${DISCORD_PID:-0}" '
      [.. | objects | select(.pid? == $pid and .rect? != null)][0]
      | if . == null then "0 26" else "\(.rect.x + .window_rect.x) \(.rect.y + .window_rect.y)" end' \
      2>/dev/null || echo "0 26"
}

# Measures, from where Phoenix drew the cursor's row, where to double-click
# and where the reply bar draws, so the area runs at any window width and
# with the channel sidebar at any width. z b aligns the cursor's row (after
# G the newest message) with the list's bottom and Phoenix logs "list
# scroll: align Bottom, row [x, y, w, h] in list [x, y, w, h]" in window
# pixels, from where the row was drawn before the align scrolled it (40 px
# at 1280x800), so z b goes twice and the second line counts. Sets
# CHECK_DOUBLE_CLICK_AT to the row's left padding (8 px in, 16 px down or
# mid-height for a shorter row: left of the avatar, the hover timestamp,
# the text and any picture, and above the message box, which covers the
# list's bottom) and CHECK_REPLY_BAR to the strip 8 px into the list, 64
# wide, at the y the reply bar draws at (676 at 800 high: the list's bottom
# lies under the message box, so it does not place the bar). There the
# bar's "Replying to" covers the newest row's avatar column, and none of the
# row's text: the double click also selects a word of the row (its author's
# name at 1280x800), which stays after Escape. Returns 1 when no align line
# came or the row is not in the list.
check_double_click_measure() {
   lines=$(check_double_click_lines)
   check_step "z b twice: Phoenix logs where the newest message's row is drawn" \
      -k z -k b -s 800 -k z -k b || return 1
   tries=0
   while :; do
      check_double_click_measure_row
      case $? in
         0) return 0 ;;
         2) ;;
         *) return 1 ;;
      esac
      # A short newest row (a one-line message under the one before it, 26
      # px high, task B92) lies under the message box once aligned with the
      # list's bottom. The list is at its end, so k's message stays where it
      # is drawn, above that row, and z b logs where.
      tries=$((tries + 1))
      if [ "$tries" -gt 3 ]; then
         return 1
      fi
      echo "   that row is under the message box; the message above it instead"
      check_step "k then z b twice: the message above, for a row clear of the message box" \
         -k k -s 300 -k z -k b -s 800 -k z -k b || return 1
   done
}

# Reads the last align line check_double_click_measure's keys logged. Returns
# 2 when the row's click point lies under the message box, 1 when there is
# no line or the row is not in the list.
check_double_click_measure_row() {
   nums=$(tail -n "+$((lines + 1))" "$LOG" 2>/dev/null | grep 'list scroll: align Bottom, row \[' \
      | tail -n 1 | sed -n 's/.*row \[\([^]]*\)\] in list \[\([^]]*\)\].*/\1 \2/p' | tr -d ',')
   if [ -z "$nums" ]; then
      return 1
   fi
   origin=$(check_double_click_origin)
   # shellcheck disable=SC2086 # nums and origin are word lists on purpose.
   set -- $nums $origin
   [ "$#" -eq 10 ] || return 1
   measured=$(echo "$@" "$CHECK_H" | awk '{
      rx = $1; ry = $2; rw = $3; rh = $4; lx = $5; ly = $6; lw = $7; lh = $8; ox = $9; oy = $10
      dy = rh / 2; if (dy > 16) dy = 16
      # A tall row (a picture) may start above the list: its part in it.
      top = ry; if (top < ly) top = ly
      # In the list and above the message box (its top 90 px over the
      # window bottom at 800 high), which covers the list bottom.
      if (rw < 100 || rh < 8 || lw < 200 || top + dy > ry + rh || top + dy > ly + lh) exit 1
      if (oy + top + dy > $11 - 100) exit 2
      w = lw - 16; if (w > 64) w = 64
      printf "%d %d|%d,%d %dx26\n", ox + rx + 8, oy + top + dy, ox + lx + 8, $11 - 124, w
   }') || return $?
   CHECK_DOUBLE_CLICK_AT=${measured%%|*}
   CHECK_REPLY_BAR=${measured#*|}
   echo "   row's left padding at $CHECK_DOUBLE_CLICK_AT, reply bar strip $CHECK_REPLY_BAR"
}

check_double_click_lines() {
   wc -l <"$LOG" 2>/dev/null || echo 0
}

# Whether the log has $2 after line $1.
check_double_click_logged() {
   tail -n "+$(($1 + 1))" "$LOG" 2>/dev/null | grep -q "$2"
}

# Which path client_commands::reply took for the double click, from its info
# line after log line $1: "set_pending_reply ok in channel N", "set_pending_reply
# failed, ...", "message_origin None ...", or "not logged" when reply never ran
# (the handler's item was not reply, or the build predates the line).
check_double_click_reply_path() {
   found=$(tail -n "+$(($1 + 1))" "$LOG" 2>/dev/null | grep -o 'commands: reply to [0-9]*: .*' | tail -n 1)
   if [ -n "$found" ]; then
      printf '%s\n' "${found#*: reply to *: }"
   else
      echo "not logged"
   fi
}

check_double_click_steps() {
   if ! command -v python3 >/dev/null 2>&1 || ! command -v curl >/dev/null 2>&1; then
      check_fail "the double click area needs python3 (the virtual pointer) and curl (the debug shell)"
      return 0
   fi
   source='// @description vimcord-check: a double click on a message answers reply.
phoenix.ui.onEvent("rowDoubleTap", (ev) => {
   phoenix.log.info("double click: reply on " + ev.messageId);
   ev.press("reply");
});
'
   echo "-- install a plugin whose rowDoubleTap handler answers reply"
   if ! printf '%s' "$source" | check_double_click_api PUT "/plugins/$CHECK_DOUBLE_CLICK_PLUGIN" \
      --data-binary @- >/dev/null; then
      check_fail "could not install the $CHECK_DOUBLE_CLICK_PLUGIN plugin through the debug shell"
      return 0
   fi
   CHECK_DOUBLE_CLICK_INSTALLED=1
   if ! check_double_click_api POST "/plugins/$CHECK_DOUBLE_CLICK_PLUGIN/enable" >/dev/null; then
      check_fail "could not turn the $CHECK_DOUBLE_CLICK_PLUGIN plugin on"
      check_double_click_uninstall
      return 0
   fi
   sleep 1
   # The reply bar needs a message box: an announcements channel has a
   # Follow bar instead.
   if ! check_box_place; then
      check_double_click_uninstall
      return 0
   fi
   check_step "G: the newest message, scrolled to the bottom" -M shift -k g -m shift || {
      check_double_click_uninstall
      exit 1
   }
   if ! check_double_click_measure; then
      if [ -z "${VIMCORD_CHECK_DOUBLE_CLICK_AT:-}" ]; then
         check_fail "could not place the newest message's row from Phoenix's 'list scroll: align Bottom, row [...]' line after z b (no line, or a row outside the list or under the message box), so there is no row to double-click (set VIMCORD_CHECK_DOUBLE_CLICK_AT to a row's left padding to run it anyway)"
         check_double_click_uninstall
         return 0
      fi
      CHECK_REPLY_BAR="400,$((CHECK_H - 124)) 64x26"
      echo "   the row was not measured; reply bar strip $CHECK_REPLY_BAR"
   fi
   if [ -n "${VIMCORD_CHECK_DOUBLE_CLICK_AT:-}" ]; then
      CHECK_DOUBLE_CLICK_AT="$VIMCORD_CHECK_DOUBLE_CLICK_AT"
      echo "   double-clicking at $CHECK_DOUBLE_CLICK_AT (VIMCORD_CHECK_DOUBLE_CLICK_AT)"
   fi
   # The strip is read with the pointer parked on the status bar, before and
   # after: a hovered row (its hover bar, its lighter look) must not count
   # as the reply bar.
   park="4 $((CHECK_H - 4))"
   # shellcheck disable=SC2086 # park and CHECK_DOUBLE_CLICK_AT are "X Y" on purpose.
   check_pointer move $park wait 800 || check_fail "the virtual pointer did not start"
   bar=$(check_double_click_reply_bar)
   lines=$(check_double_click_lines)
   echo "-- double click on a message: the reply bar above the message box"
   # The pointer rests on the row first, so the row is hovered when the
   # clicks come.
   # shellcheck disable=SC2086
   if ! check_pointer move $CHECK_DOUBLE_CLICK_AT wait 400 double wait 300 move $park wait 1200; then
      check_fail "the virtual pointer could not double-click"
   fi
   check_alive "double click" || {
      check_double_click_uninstall
      exit 1
   }
   if check_double_click_logged "$lines" 'double click: reply on'; then
      echo "   the plugin's handler ran"
   else
      check_fail "the double click did not reach the rowDoubleTap handler (log: $LOG)"
   fi
   shown=0
   after=$(check_double_click_strip_until differs "$bar")
   # After the strip's reads, so a reply logged late still shows here.
   path=$(check_double_click_reply_path "$lines")
   echo "   reply path: $path"
   # After the strip, so the picture shows the frame the strip was read from.
   check_snap "double click a message"
   if [ "$bar" = no-grab ] || [ "$after" = no-grab ]; then
      check_fail "grim could not take the strip above the message box"
   elif [ "$bar" = "$after" ]; then
      check_fail "the double click at $CHECK_DOUBLE_CLICK_AT left the strip $CHECK_REPLY_BAR above the message box as it was for 6 reads over about 3 s (no reply bar; reply path: $path)"
   else
      shown=1
      echo "   the reply bar shows above the message box"
   fi
   # client_commands::reply's warning when set_pending_reply fails.
   if check_double_click_logged "$lines" 'WARN.*commands: '; then
      check_fail "the reply command failed:"
      tail -n "+$((lines + 1))" "$LOG" | grep 'WARN.*commands: ' | head -n 3 | cut -c 1-300 >&2
   fi
   check_step "Escape: the reply dropped, nothing sent" -k Escape || {
      check_double_click_uninstall
      exit 1
   }
   # Only a reply bar that showed can be seen to go.
   if [ "$shown" -eq 0 ]; then
      echo "   no reply bar showed, so its drop on Escape is not checked"
   elif [ "$bar" = "$(check_double_click_strip_until same "$bar")" ]; then
      echo "   the reply bar is gone: the strip above the message box is as before"
   else
      check_fail "after Escape the strip above the message box is not as before the double click (reply bar still there?)"
   fi
   check_double_click_uninstall
}
