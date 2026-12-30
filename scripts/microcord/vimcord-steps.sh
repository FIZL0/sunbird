# shellcheck shell=sh
# vimcord-check's areas for scripts/dev-linux/check-microcord.sh, which
# sources this through VIMCORD_CHECK_STEPS inside its isolated guest, where
# every account is a disposable Microcord one: these steps react and send,
# which vimcord-check never does on the person's own account. Each area runs
# in a subshell, so one that stops (exit 1) still lets the next run, and
# says its result on a "RESULT" line; check_mc_end_steps repeats them all.

mc() {
   python3 "$REPO/scripts/microcord/vimcord.py" "$@"
}

mc_id() {
   jq -r ".$1" "$MICROCORD_DATA/microcord.json"
}

# The milliseconds since $1, a `date +%s%N`.
mc_ms_since() {
   echo $((($(date +%s%N) - $1) / 1000000))
}

# Opens a place by its discord:// link ($1: a server id or @me, $2: the
# channel, $3: what) and waits for the window title to change, up to 10 s after
# the link command ended: on a starved machine that alone can take over 10 s to
# start (task T168), and it is stopped after 60 s. When the title stays, says
# what the link command and Discord were doing: expected where the place was
# open already (mc_react), else probably no wait too short, as links open in
# 2 s under load but one start ignored two for 24 s (task T162).
# The command is a second Discord that hands the link to the first; its log is
# then kept. On a starved machine sunhook's own signal can kill it as it starts
# (exit 192, task T167): then the link is opened again, 5 times at most.
mc_open() {
   mc_was=$(check_title)
   echo "-- open $3 by its link"
   # Numbered as the screenshot is, so a slow command never writes in the next one's.
   mc_link_log=$SHOT_DIR/$(printf '%02d' $((SHOT_N + 1)))-link-command.log
   mc_link_exit=$CHECK_DIR/link-exit-$((SHOT_N + 1))
   for mc_link_try in 1 2 3 4 5; do
      rm -f "$mc_link_exit"
      mc_link_from=$(date +%s%N)
      mc_link_left=20
      {
         mc_link_code=0
         timeout 60 "$(find_discord)" "discord://-/channels/$1/$2" >"$mc_link_log" 2>&1 </dev/null || mc_link_code=$?
         echo "$mc_link_code" >"$mc_link_exit"
      } 9>&- &
      while [ "$mc_link_left" -gt 0 ]; do
         sleep 0.5
         [ "$(check_title)" = "$mc_was" ] || break 2
         mc_link_code=$(cat "$mc_link_exit" 2>/dev/null || true)
         [ "$mc_link_code" != 192 ] || break
         [ -z "$mc_link_code" ] || mc_link_left=$((mc_link_left - 1))
      done
      [ "$mc_link_code" = 192 ] && [ "$mc_link_try" -lt 5 ] || break
      echo "   a signal killed the link command (exit $mc_link_code) before the title changed: opens the link again"
   done
   if [ "$(check_title)" = "$mc_was" ]; then
      echo "   the title is still '$mc_was' after try $mc_link_try, $(mc_ms_since "$mc_link_from") ms; the link command: exit $(cat "$mc_link_exit" 2>/dev/null || echo "none yet, still running"); Discord: state $(awk '/^State/ {print $2}' "/proc/$DISCORD_PID/status"), waits in $(cat "/proc/$DISCORD_PID/wchan")"
   else
      echo "   the title changed at most $(mc_ms_since "$mc_link_from") ms after the link command was started"
      rm -f "$mc_link_log"
   fi
   sleep 1.5
   check_snap "open $3"
   check_alive "open $3"
}

mc_ppm() {
   grim -t ppm -o HEADLESS-1 "$1" 2>/dev/null
}

# Polls `mc $2 $3` for up to 5 s until it prints $4 (with $1 = eq) or
# something else than $4 ($1 = ne); prints what it read last.
mc_wait() {
   mc_how=$1
   mc_want=$4
   for _ in 1 2 3 4 5 6 7 8 9 10; do
      mc_got=$(mc "$2" "$3")
      if [ "$mc_how" = eq ] && [ "$mc_got" = "$mc_want" ]; then break; fi
      if [ "$mc_how" = ne ] && [ "$mc_got" != "$mc_want" ]; then break; fi
      sleep 0.5
   done
   echo "$mc_got"
}

# After a click outside the picker: waits up to 10 s for vimcord's log to say
# once more than $2 times that the picker closed, then up to 2 s for the
# status bar to be $1 (a check_bar checksum) again. A close told late passes
# here, and one never told fails, saying whether the picker is still open. In
# some starts vimcord cannot read Discord's focus, and is never told of the
# close (B191, found by task T151): the log then says "ring row" misses. The log is waited
# on with no screenshot: one makes sway repaint, which could wake a Discord
# that hangs until then. Returns 1 when it fails.
mc_bar_back() {
   mc_from=$(date +%s%N)
   while [ "$(mc_picker_closes)" -le "$2" ]; do
      if [ $(($(date +%s%N) - mc_from)) -gt 10000000000 ]; then
         mc_ppm "$SHOT_DIR/react-not-back.ppm"
         if [ "$(mc picker "$SHOT_DIR/react-not-back.ppm")" = none ]; then
            echo "   the picker closed, but vimcord did not tell in 10 s: its watch hangs (B191 if the log has 'heap scan (ManyPages)': $(check_log_count 'heap scan (ManyPages)') lines)"
         else
            echo "   the picker is still open 10 s after the click"
         fi
         return 1
      fi
      sleep 0.1
   done
   echo "   vimcord told the close at most $((($(date +%s%N) - mc_from) / 1000000)) ms after the click's own 300 ms wait"
   for _ in 1 2 3 4 5 6 7 8 9 10; do
      if [ "$(check_bar)" = "$1" ]; then
         echo "   the status bar is back as before + (NORMAL)"
         return 0
      fi
      sleep 0.2
   done
   echo "   vimcord told the close, but the status bar does not show it"
   return 1
}

# How often vimcord's log said that the picker closed without a key.
mc_picker_closes() {
   check_log_count 'the reaction picker closed without a key'
}

# Runs area body $2 in a subshell, named $1, and records its result.
mc_area() {
   mc_name=$1
   mc_what=$3
   echo "== $mc_name: $mc_what"
   if (CHECK_FAILED=0; "$2"; [ "$CHECK_FAILED" -eq 0 ]); then
      mc_result=PASS
   else
      mc_result=FAIL
      CHECK_FAILED=1
   fi
   echo "RESULT $mc_name: $mc_result ($mc_what)"
   MC_RESULTS="${MC_RESULTS}RESULT $mc_name: $mc_result ($mc_what)
"
}

# vimcord-check's first open is Ctrl+K Return, the quick switcher's most
# recent channel, which a fresh account has none of: open the fixture's
# #general by its link instead, and fail as that one would when the title
# stays.
check_open_channel() {
   open_before=$(check_title)
   mc_open "$(mc_id server)" "$(mc_id channel)" "#general (in place of Ctrl+K Return)" || return 1
   if [ "$open_before" = "$(check_title)" ]; then
      check_fail "opening #general by its link left the window title as it was"
      # Tells a Discord that got the link and did not wake from one that never
      # got it (task T166): the one failed start whose log was kept opened
      # links again only after a click.
      if check_pointer move 640 795 wait 200 move 642 795; then
         sleep 2
         mc_link_now="the link command: exit $(cat "$mc_link_exit" 2>/dev/null || echo "none yet, still running")"
         if [ "$open_before" = "$(check_title)" ]; then
            echo "   nor did it open once the mouse moved ($mc_link_now): Discord did not get the link, or a mouse move does not wake it"
         else
            echo "   it opened once the mouse moved ($mc_link_now): Discord had the link and the mouse, or the screenshot before it, woke it, or the link was over 10 s late"
         fi
      else
         echo "   the virtual pointer could not move: not known whether a mouse move wakes Discord"
      fi
   else
      echo "   title changed"
   fi
}

check_mc_start_steps() {
   MC_RESULTS=""
   # The honeypot guard (check-honeypot.sh) must read the fixture's channels:
   # one it cannot read it takes for a honeypot, and presses no keys there.
   # It also says "no honeypot" where the title names no server channel.
   if [ "$(check_title)" != "#general | Sunbird Test - Discord" ]; then
      check_fail "the fixture's #general is not open: the honeypot guard was not tried"
   elif mc_why=$(check_honeypot_open); then
      check_fail "the honeypot guard takes the fixture's #general for one: $mc_why"
   else
      echo "   the honeypot guard read #general: no honeypot"
   fi
}

# F38a1b: + on a message, then Return, adds the reaction; + then a click on
# an emoji closes the picker (and reacts with it).
mc_react() {
   mc_open "$(mc_id server)" "$(mc_id channel)" "#general" || exit 1
   was=$(mc reactions channel)
   check_step "G then k: the cursor on a message" -M shift -k g -m shift -s 300 -k k || exit 1
   check_react_to_l
   check_main_changes "Return: reacts with the selected emoji" -k Return || exit 1
   now=$(mc_wait ne reactions channel "$was")
   if [ "$now" -gt "$was" ]; then
      echo "   Microcord: the channel's messages hold $now reactions, $was before"
   else
      check_fail "Return in the picker added no reaction (Microcord: $now, $was before)"
   fi
   mc_ppm "$SHOT_DIR/react-after-return.ppm"
   if [ "$(mc picker "$SHOT_DIR/react-after-return.ppm")" = none ]; then
      echo "   the picker closed"
   else
      check_fail "the picker is still open after Return"
   fi
   was=$now
   check_step "G then k: the cursor on that message again" -M shift -k g -m shift -s 300 -k k || exit 1
   bar=$(check_bar)
   lines=$(check_react_lines)
   check_step "+: the picker again" -M shift -k equal -m shift || exit 1
   check_react_opened "$lines" || check_fail "+ did not open the reaction picker the second time"
   check_step "t h u: the picker's search" -k t -k h -k u || exit 1
   mc_ppm "$SHOT_DIR/react-picker.ppm"
   # The third result: the first two are the ones Return may have reacted
   # with just now, and a click on one the account has on the message takes
   # it back.
   at=$(mc picker "$SHOT_DIR/react-picker.ppm" 2)
   if [ "$at" = none ]; then
      check_fail "no picker search field on screen to click an emoji under"
      return
   fi
   echo "-- a click on the picker's third emoji, at $at"
   # shellcheck disable=SC2086 # at is "x y" on purpose.
   check_pointer move $at wait 200 click wait 300 move 640 795 || check_fail "the virtual pointer could not click"
   sleep 1.5
   check_snap "click on an emoji in the picker"
   check_alive "click on an emoji" || exit 1
   mc_ppm "$SHOT_DIR/react-after-click.ppm"
   if [ "$(mc picker "$SHOT_DIR/react-after-click.ppm")" = none ]; then
      echo "   the picker closed"
   else
      check_fail "a click on an emoji left the picker open"
   fi
   now=$(mc_wait ne reactions channel "$was")
   if [ "$now" -gt "$was" ]; then
      echo "   Microcord: $now reactions, $was before: the click reacted"
   else
      check_fail "the click on an emoji added no reaction (Microcord: $now, $was before)"
   fi
   # Task B184: vimcord stayed in the picker's typing mode after the click.
   if [ "$(check_bar)" = "$bar" ]; then
      echo "   NOTE: the status bar is back as before + (NORMAL)"
   else
      check_fail "the status bar is not back as before + after the click: vimcord still in the picker's typing mode (B184)"
   fi
   mc_react_open_clicks
}

# G, then g g in the DM list ($1: which), which must wheel the list to its
# top and ring Friends, with no walk of Ups; Return then opens Friends.
mc_g_then_gg() {
   check_walk_step "G ($1): the ring goes to the last DM" -M shift -k g -m shift || exit 1
   wheeled=$(check_log_count 'walked Up by the wheel.*the ring is on the first row')
   check_walk_step "g g ($1): the ring goes to Friends" -k g -k g || exit 1
   grep -a '\[vimcord\] .*\(first row\|walk\)' "$LOG" | tail -n 3 | sed 's/^.*\[vimcord\]/   log:/' | cut -c1-200
   if [ "$(check_log_count 'walked Up by the wheel.*the ring is on the first row')" -gt "$wheeled" ]; then
      echo "   g g went by the wheel and the ring is on the first row"
   else
      check_fail "g g ($1) did not go by the wheel to the first row"
   fi
   check_step "Return ($1): the first row opens" -k Return || exit 1
   case "$(check_title)" in
      Friends*) echo "   Friends opened" ;;
      *) check_fail "Return after g g ($1) did not open Friends" ;;
   esac
}

# B185: the first keys in the DM list since Discord started are j, j, G,
# then g g. The second g g rings Friends by the key the first learned, and
# the third finds that key stale: j onto Nitro gives Friends a new one.
mc_first_gg() {
   mc groups 40 || { check_fail "Microcord did not add the group DMs"; return; }
   check_bar_changes "1: the servers pane" -k 1 || exit 1
   check_step "g g, Return: the DMs open" -k g -k g -s 300 -k Return || exit 1
   check_bar_changes "2: the channels pane (the DM list)" -k 2 || exit 1
   check_step "j: the next page opens" -k j || exit 1
   check_step "j: the next page opens" -k j || exit 1
   mc_g_then_gg "after j j"
   check_bar_changes "2: the channels pane (the DM list)" -k 2 || exit 1
   mc_g_then_gg "the first row's key known"
   check_bar_changes "2: the channels pane (the DM list)" -k 2 || exit 1
   check_step "j: Nitro opens" -k j || exit 1
   stale=$(check_log_count "is no longer the channel list's first row")
   mc_g_then_gg "the key known gone stale"
   [ "$(check_log_count "is no longer the channel list's first row")" -gt "$stale" ] \
      || check_fail "j onto Nitro left Friends' key as it was: the stale key was not tried"
}

# Task B184: with the picker open a click on one of its category buttons
# leaves it open and vimcord in INSERT; one outside it closes it, and vimcord
# comes back to NORMAL, also when a list had Discord's focus before +.
mc_react_open_clicks() {
   check_step "2, Escape: a list keeps Discord's focus" -k 2 -s 500 -k Escape || exit 1
   # Under load Discord's main thread hangs past the runtime's 1 s wait for
   # the picker: vimcord says it did not open and stays in NORMAL, and it
   # opens late. Such a try is closed by a click outside, its toast waited
   # out, and + pressed again.
   for react_try in 1 2 3; do
      check_step "G then k: the cursor on that message" -M shift -k g -m shift -s 300 -k k || exit 1
      bar=$(check_bar)
      check_step "+: the picker, for the clicks" -M shift -k equal -m shift || exit 1
      typing=$(check_bar)
      [ "$typing" = "$bar" ] || break
      if [ "$react_try" -eq 3 ]; then
         check_fail "+ left vimcord in NORMAL 3 times: the reaction picker did not open in time"
         return
      fi
      echo "   + left vimcord in NORMAL: Discord opened the picker late or not at all; once more"
      check_pointer move 585 171 wait 200 click wait 300 move 640 795 || true
      sleep 8
      check_step "2, Escape: a list keeps Discord's focus" -k 2 -s 500 -k Escape || exit 1
   done
   mc_ppm "$SHOT_DIR/react-clicks.ppm"
   at=$(mc picker "$SHOT_DIR/react-clicks.ppm")
   if [ "$at" = none ]; then
      check_fail "no picker search field on screen to click beside"
      return
   fi
   x=${at% *}
   y=${at#* }
   echo "-- a click on a category button in the picker"
   check_pointer move $((x - 50)) $((y + 73)) wait 200 click wait 300 || check_fail "the virtual pointer could not click"
   sleep 1
   check_snap "click on a category in the picker"
   if [ "$(check_bar)" = "$typing" ]; then
      echo "   the status bar is as it was: INSERT"
   else
      check_fail "a click on a category in the picker changed the status bar"
   fi
   echo "-- a click outside the picker"
   closes=$(mc_picker_closes)
   check_pointer move 585 171 wait 200 click wait 300 move 640 795 || check_fail "the virtual pointer could not click"
   mc_back=0
   mc_bar_back "$bar" "$closes" || mc_back=1
   check_snap "click outside the picker"
   if [ "$mc_back" -ne 0 ]; then
      check_fail "the status bar is not back as before + after a click outside the picker"
   fi
}

# Types word $1 (its letters as keys) after i, Escape, then sends with key
# $2 and checks Microcord got it from the account, with no toast.
mc_send_with() {
   toasts=$(grep -c '\[toast\]' "$LOG" 2>/dev/null || true)
   letters=$(printf '%s' "$1" | sed 's/./-k & /g')
   # shellcheck disable=SC2086 # letters is a word list on purpose.
   # Escape first: a DM opened by its link has its message box focused, where
   # i would be typed.
   check_step "Escape, i $1 Escape: a draft in the DM's box, NORMAL" \
      -k Escape -s 300 -k i $letters -s 300 -k Escape || exit 1
   check_step "$2 with no message cursor: Discord sends the draft" -k "$2" || exit 1
   got=$(mc_wait eq last dm "me $1")
   if [ "$got" = "me $1" ]; then
      echo "   Microcord: the DM's newest message is the account's '$1'"
   else
      check_fail "$2 did not send the draft (Microcord's newest message in the DM: '$got')"
   fi
   if [ "$(grep -c '\[toast\]' "$LOG" 2>/dev/null || true)" = "$toasts" ]; then
      echo "   no toast"
   else
      check_fail "$2 showed a toast:"
      grep '\[toast\]' "$LOG" | tail -n 1 | cut -c 1-200 >&2
   fi
}

# B125: in a DM, i, a word, Escape, Return sends the draft with no toast; the
# numpad's Enter too.
mc_dm_send() {
   mc_open @me "$(mc_id dm)" "the DM" || exit 1
   case "$(check_title)" in
      @*) ;;
      *) check_fail "the DM's link opened no DM"; return ;;
   esac
   mc_send_with hello Return
   mc_send_with numpad KP_Enter
}

# B157: the look area in a DM whose name holds " | ", then its member list
# step from a group DM whose name holds one: g t must go on to a server.
mc_look() {
   mc_open @me "$(mc_id dm)" "the DM" || exit 1
   case "$(check_title)" in
      "@"*" | "*) echo "   the DM's title holds ' | '" ;;
      *) check_fail "the DM's title holds no ' | '"; return ;;
   esac
   check_look_steps
   mc_open @me "$(mc_id group)" "the group DM" || exit 1
   case "$(check_title)" in
      "@"*|"#"*) check_fail "the group DM's title starts with @ or #"; return ;;
      *" | "*) echo "   the group DM's title holds ' | '" ;;
      *) check_fail "the group DM's title holds no ' | '"; return ;;
   esac
   if check_look_in_server; then
      check_fail "the look area takes the group DM for a server channel"
      return
   fi
   went=0
   while [ "$went" -lt 4 ] && ! check_look_in_server; do
      check_look_move "g t: the next server, for a member list" -k g -k t || exit 1
      went=$((went + 1))
   done
   if check_look_in_server; then
      check_look_side "member list" 265
   else
      check_fail "no server channel after $went g t from the group DM"
   fi
}

# Where the servers pane draws the two servers' icons, at 1280 x 800 with
# vimcord's look on and no server folder: the one joined last on top. The
# title after the click says whether it hit.
MC_ICON_X=44
MC_ICON_OPEN_Y=154
MC_ICON_TEST_Y=202
MC_CLICK_TIMES=4

# Waits up to 10 s for the window title to name server $1, and says how long
# after the click began (mc_clicked) it did, and how long into this wait: the
# keys sent between the two take seconds themselves on a starved machine.
# Returns 1 when it never does.
mc_click_title() {
   mc_from=$(date +%s%N)
   while :; do
      case "$(check_title)" in
         *" | $1 - Discord")
            echo "   the server opened at most $(mc_ms_since "$mc_clicked") ms after the click began, $(mc_ms_since "$mc_from") ms into the wait for it"
            return 0
            ;;
      esac
      [ "$(mc_ms_since "$mc_from")" -lt 10000 ] || break
      sleep 0.1
   done
   echo "   the title is still '$(check_title)' $(mc_ms_since "$mc_clicked") ms after the click"
   return 1
}

# Waits up to 10 s for the cursor's bar, and says how long after the click
# (mc_clicked) it came. It must still be there 1.5 s later: the k after the
# one that drew it, or the channel's late rows, can take it off screen again
# (B182). Without one, says what vimcord logged since the click (mc_log_from),
# which tells lost keys from a cursor on a row off screen, and returns 1.
mc_click_bar() {
   mc_from=$(date +%s%N)
   while :; do
      bar=$(check_cursor_bar)
      if [ -n "$bar" ]; then
         mc_bar_ms=$(mc_ms_since "$mc_clicked")
         mc_bar_waited=$(mc_ms_since "$mc_from")
         sleep 1.5
         bar=$(check_cursor_bar)
         if [ -n "$bar" ]; then
            echo "   cursor bar at rows $bar, first seen $mc_bar_ms ms after the click began, $mc_bar_waited ms into the wait for it"
            return 0
         fi
         echo "   the cursor bar seen $mc_bar_ms ms after the click was gone 1.5 s later"
      fi
      [ "$(mc_ms_since "$mc_from")" -lt 10000 ] || break
      sleep 0.2
   done
   echo "   no cursor bar $(mc_ms_since "$mc_clicked") ms after the click; vimcord's log since the click:"
   tail -n "+$mc_log_from" "$LOG" | grep -a -e '\[vimcord\]' -e '\[toast\]' -e 'main thread stall' | cut -c1-200 | sed 's/^/   log: /' | grep . || echo "   log: nothing"
   return 1
}

# B182: from the DM, a click on a server icon outside any folder and at
# once G k k k: the cursor's bar must be on screen, each of MC_CLICK_TIMES
# times, the two servers in turn. Beside a loaded machine both the server and
# the bar can come late (task T168): each gets up to 10 s.
mc_click_open() {
   n=1
   while [ "$n" -le "$MC_CLICK_TIMES" ]; do
      mc_open @me "$(mc_id dm)" "the DM" || exit 1
      if [ $((n % 2)) = 1 ]; then
         y=$MC_ICON_OPEN_Y server="Open Server"
      else
         y=$MC_ICON_TEST_Y server="Sunbird Test"
      fi
      echo "-- click $n: $server's icon, then at once G k k k"
      mc_log_from=$(($(wc -l <"$LOG") + 1))
      mc_clicked=$(date +%s%N)
      check_pointer move "$MC_ICON_X" "$y" wait 100 click || check_fail "the virtual pointer could not click"
      check_keys -M shift -k g -m shift -k k -k k -k k || check_fail "wtype could not send G k k k"
      check_pointer move 640 795 || true
      if mc_click_title "$server"; then
         mc_click_bar || check_fail "click $n on $server then G k k k: no cursor bar on screen"
      else
         check_fail "click $n on $server's icon did not open it"
      fi
      check_snap "click $n on $server then G k k k"
      check_alive "click $n" || exit 1
      n=$((n + 1))
   done
}

# Checks that the cursor is as many messages up in channel $1 as its moves
# from log line $2 on went, from the newest message: none was skipped.
mc_none_skipped() {
   went=$(check_walk_messages "$2")
   up=$(mc above "$1" "$(check_walk_at "$2")")
   if [ "$up" = "$went" ]; then
      echo "   Microcord: the cursor is $up messages up, as many as it moved"
   else
      check_fail "the cursor moved $went messages but is $up up: it skipped some"
   fi
}

# B111: a held k gets past messages taller than the screen, 4 and 9 above
# the newest of 30, to the oldest, and then single presses of k do: neither
# stands still in one. Its speed is not judged.
mc_tall() {
   mc_open "$(mc_id server)" "$(mc_id tall_channel)" "#tall" || exit 1
   check_step "G: to #tall's newest message" -M shift -k g -m shift || exit 1
   mc_from=$(($(wc -l <"$LOG") + 1))
   check_step "hold k for 4 s" -P k -s 4000 -p k || exit 1
   check_walk_quiet "the held k"
   mc_none_skipped tall_channel "$mc_from"
   [ "$up" -ge 29 ] || check_fail "the held k went only $up of 29 messages up"
   check_step "G: to the newest message again" -M shift -k g -m shift || exit 1
   mc_from=$(($(wc -l <"$LOG") + 1))
   check_walk_slow k "" 14 >/dev/null || exit 1
   mc_none_skipped tall_channel "$mc_from"
   [ "$up" -ge 12 ] || check_fail "14 presses of k went only $up messages up"
}

# B111: a held k in a channel of 150 messages keeps up with the key repeats
# until it reaches the oldest message Discord has loaded, or to the end of
# the hold, and skips none. MICROCORD_HOLD_LOOPS busy loops run beside it, on the cores
# check-microcord.sh was started on (taskset).
mc_hold() {
   mc_open "$(mc_id server)" "$(mc_id long_channel)" "#long" || exit 1
   check_step "G: to #long's newest message" -M shift -k g -m shift || exit 1
   swaymsg -q 'input type:keyboard repeat_rate 40' 2>/dev/null
   swaymsg -q 'input type:keyboard repeat_delay 250' 2>/dev/null
   mc_loops=""
   mc_n=0
   while [ "$mc_n" -lt "${MICROCORD_HOLD_LOOPS:-0}" ]; do
      sh -c 'while :; do :; done' 9>&- &
      mc_loops="$mc_loops $!"
      mc_n=$((mc_n + 1))
   done
   echo "   $mc_n busy loops beside the hold"
   [ "$mc_n" -eq 0 ] || sleep 2
   mc_from=$(($(wc -l <"$LOG") + 1))
   check_cursor_hold_key k 40 250 "$CHECK_HOLD_LEAST" repeats
   mc_none_skipped long_channel "$mc_from"
   # Discord opens a channel with 10 messages and loads 20 more at a time.
   if [ -n "$CHECK_HOLD_TOP" ] && [ $(((CHECK_HOLD_TOP + 1) % 20)) -ne 10 ]; then
      check_fail "k held: it stopped $CHECK_HOLD_TOP messages up, where Discord had more loaded"
   fi
   # Back down with j, with room so that it does not reach the newest (the
   # walk's own way), unless the k had to wait for older messages.
   if [ -z "$CHECK_HOLD_TOP" ] && [ "$CHECK_HOLD_MOVED" -ge "$CHECK_HOLD_LEAST" ]; then
      check_step "hold k for 1 s more: room for the held j" -P k -s 1000 -p k || exit 1
      check_walk_quiet "the held k"
      mc_was=$(mc above long_channel "$(check_walk_at "$mc_from")")
      mc_from=$(($(wc -l <"$LOG") + 1))
      check_cursor_hold_key j 40 250 "$CHECK_HOLD_LEAST" repeats
      went=$(check_walk_messages "$mc_from")
      up=$(mc above long_channel "$(check_walk_at "$mc_from")")
      if [ $((mc_was - up)) = "$went" ]; then
         echo "   Microcord: the j went $went messages down, as many as it moved"
      else
         check_fail "j held: the cursor moved $went messages but went $((mc_was - up)) down: it skipped some"
      fi
   fi
   # shellcheck disable=SC2086 # mc_loops is a list of pids on purpose.
   [ -z "$mc_loops" ] || kill $mc_loops
   swaymsg -q 'input type:keyboard repeat_rate 25' 2>/dev/null
   swaymsg -q 'input type:keyboard repeat_delay 600' 2>/dev/null
   check_alive "held k" || exit 1
}

check_mc_react_steps() {
   mc_area mc_react mc_react "+ then Return reacts; + then a click on an emoji closes the picker (F38a1b), and vimcord is in NORMAL (B184)"
}

check_mc_first_gg_steps() {
   mc_area mc_first_gg mc_first_gg "j j G, then the first g g in a long DM list, goes by the wheel (B185)"
}

check_mc_dm_send_steps() {
   mc_area mc_dm_send mc_dm_send "in a DM, i word Escape then Return, and numpad Enter, send with no toast (B125)"
}

check_mc_look_steps() {
   mc_area mc_look mc_look "the look area in a DM and a group DM named with ' | ' (B157)"
}

check_mc_click_open_steps() {
   mc_area mc_click_open mc_click_open "a click on a server icon outside a folder, then G k k k, keeps the cursor bar on screen (B182)"
}

check_mc_hold_steps() {
   mc_area mc_hold mc_hold "a held k keeps up with the key repeats to the oldest message loaded (B111)"
}

check_mc_tall_steps() {
   mc_area mc_tall mc_tall "a held k, and single ones, get past messages taller than the screen (B111)"
}

# mc_voice, in a file of its own.
# shellcheck source=voice.sh
. "$REPO/scripts/microcord/voice.sh"

# mc_wheel too.
# shellcheck source=wheel.sh
. "$REPO/scripts/microcord/wheel.sh"

# mc_touchpad too.
# shellcheck source=touchpad.sh
. "$REPO/scripts/microcord/touchpad.sh"

# mc_new_keyboard too.
# shellcheck source=keyboards.sh
. "$REPO/scripts/microcord/keyboards.sh"

check_mc_end_steps() {
   echo "== Microcord results"
   printf '%s' "$MC_RESULTS"
}
