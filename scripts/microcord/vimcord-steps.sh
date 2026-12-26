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

# Opens a place by its discord:// link ($1: a server id or @me, $2: the
# channel, $3: what) and waits up to 10 s for the window title to change.
mc_open() {
   mc_was=$(check_title)
   echo "-- open $3 by its link"
   timeout 20 "$(find_discord)" "discord://-/channels/$1/$2" >/dev/null 2>&1 </dev/null 9>&- &
   for _ in 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 20; do
      sleep 0.5
      [ "$(check_title)" != "$mc_was" ] && break
   done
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

# vimcord-check's guard against a server's honeypot channel (check-honeypot.sh)
# answers "could not be read" for the fixture's channels, though
# phoenix.discord.get of one answers 200 here (the start area prints it; why
# was not looked into), and takes them for honeypots then. In the guest every
# server is one the fixture made, with no honeypot: those are safe, anything
# else is still left as a honeypot would be.
check_honeypot_open() {
   case "$(check_title)" in
      "#"*" | Sunbird Test - Discord"|"#"*" | Open Server - Discord") return 1 ;;
      "#"*" | "*" - Discord")
         echo "not a server Microcord's fixture made"
         return 0
         ;;
   esac
   return 1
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
   else
      echo "   title changed"
   fi
}

check_mc_start_steps() {
   MC_RESULTS=""
   # Why the honeypot guard reads nothing here, said once for the record.
   mc_said=$(check_big_await 'phoenix.discord.get("/channels/'"$(mc_id channel)"'").then(
      r => { globalThis.__vimcordBig = "ok " + r.ok + ", status " + r.status; },
      e => { globalThis.__vimcordBig = "error " + e; }); 1' 15)
   echo "   phoenix.discord.get of a fixture channel: ${mc_said:-no answer}"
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
   # Not part of F38a1b's check, so only said: vimcord's mode after the
   # click (task B184: it stayed in the picker's typing mode).
   if [ "$(check_bar)" = "$bar" ]; then
      echo "   NOTE: the status bar is back as before + (NORMAL)"
   else
      echo "   NOTE: the status bar is not back as before + after the click (B184: vimcord still in the picker's typing mode)"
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

# B182: from the DM, a click on a server icon outside any folder and at
# once G k k k: the cursor's bar must be on screen, each of MC_CLICK_TIMES
# times, the two servers in turn.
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
      check_pointer move "$MC_ICON_X" "$y" wait 100 click || check_fail "the virtual pointer could not click"
      check_keys -M shift -k g -m shift -k k -k k -k k || check_fail "wtype could not send G k k k"
      check_pointer move 640 795 || true
      sleep 1.5
      check_snap "click $n on $server then G k k k"
      check_alive "click $n" || exit 1
      case "$(check_title)" in
         *" | $server - Discord") ;;
         *) check_fail "click $n on $server's icon did not open it"; n=$((n + 1)); continue ;;
      esac
      bar=$(check_cursor_bar)
      if [ -n "$bar" ]; then
         echo "   cursor bar at rows $bar"
      else
         check_fail "click $n on $server then G k k k: no cursor bar on screen"
      fi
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
   mc_area mc_react mc_react "+ then Return reacts; + then a click on an emoji closes the picker (F38a1b)"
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

check_mc_end_steps() {
   echo "== Microcord results"
   printf '%s' "$MC_RESULTS"
}
