# shellcheck shell=sh
# vimcord-check's steps for the list panes' longer moves (task B65): a held
# j or k keeps up in the servers pane (the ring stops when the key is let
# go), Discord draws the chat all along while j or k is held in the
# channels pane (task B65a), and G, g g, Ctrl-d and Ctrl-u move the ring in both
# panes. Sourced by vimcord-check.sh; run alone with
# VIMCORD_CHECK_AREAS=list_hold.

# Milliseconds since the epoch.
check_now_ms() {
   echo $(($(date +%s%N) / 1000000))
}

# Prints, one per line, the milliseconds at which $1 (a command printing a
# checksum or a title) changed, polling every 50 ms until it has stayed the
# same for 3 s or 20 s have passed. Run in the background beside a hold.
check_watch_changes() {
   probe="$1"
   last=$($probe)
   still_since=$(check_now_ms)
   end=$((still_since + 20000))
   while :; do
      sleep 0.05
      now=$(check_now_ms)
      seen=$($probe)
      if [ "$seen" != "$last" ]; then
         echo "$now"
         last="$seen"
         still_since=$now
      elif [ $((now - still_since)) -ge 3000 ] || [ "$now" -ge "$end" ]; then
         return 0
      fi
   done
}

# The server list down the window's left edge, where the servers pane's
# ring moves.
check_servers_strip() {
   grim -g "0,0 72x780" - 2>/dev/null | cksum | cut -d ' ' -f 1
}

# The chat's header, which names the open channel. The channel list itself
# is no fair mark: an animated name in the DM list changes it all the time.
check_chat_header() {
   grim -g "382,80 440x26" - 2>/dev/null | cksum | cut -d ' ' -f 1
}

# Holds key $1 for 2 s (the compositor repeats it) while $3 is watched, and
# fails when what it watches still changes more than $4 ms after the key is
# let go, or changes fewer than $5 times while the key is held (it must keep
# moving, not only stop). Says how many changes it saw while held.
# Usage: check_hold_key <key> <what> <probe> <max ms after release> <fewest>
check_hold_key() {
   key="$1"
   what="$2"
   probe="$3"
   most="$4"
   fewest="$5"
   echo "-- $what"
   changes="$CHECK_DIR/hold-changes"
   check_watch_changes "$probe" >"$changes" &
   watch_pid=$!
   start=$(check_now_ms)
   # shellcheck disable=SC2086 # WTYPE_US is a word list on purpose.
   if ! timeout 10 wtype $WTYPE_US -P "$key" -s 2000 -p "$key"; then
      check_fail "wtype could not hold $key for '$what'"
   fi
   released=$(check_now_ms)
   wait "$watch_pid"
   during=0
   after=0
   last_change="$released"
   # The longest the screen stood still while the key repeated, from the
   # first change on: a list that freezes while held lags.
   longest=0
   prev=""
   while read -r at; do
      if [ "$at" -le "$released" ]; then
         during=$((during + 1))
         [ -n "$prev" ] && [ $((at - prev)) -gt "$longest" ] && longest=$((at - prev))
         prev="$at"
      else
         after=$((after + 1))
         last_change="$at"
      fi
   done <"$changes"
   rm -f "$changes"
   late=$((last_change - released))
   echo "   held $((released - start)) ms: $during changes while held (longest still $longest ms), $after after; the last $late ms after release"
   check_snap "$what"
   check_alive "$what" || return 1
   # A measure only: says what it saw and never fails.
   [ "$most" = note ] && return 0
   if [ "$during" -lt "$fewest" ]; then
      check_fail "'$what' changed only $during times while $key was held (at least $fewest)"
   elif [ "$late" -gt "$most" ]; then
      check_fail "'$what' still changed $late ms after $key was let go (at most $most ms)"
   fi
}

# G, g g, Ctrl-d and Ctrl-u in the list pane named $1 (task B65): each moves
# Discord's ring (the screen changes) and opens nothing (the title stays),
# where they used to scroll the messages. g g goes last, so the ring ends on
# the list's first row.
check_list_jumps() {
   check_ring_moves "G in the $1 pane: the ring goes to the last row" -M shift -k g -m shift || exit 1
   check_ring_moves "Ctrl-u in the $1 pane: the ring goes up half the list" -M ctrl -k u -m ctrl || exit 1
   check_ring_moves "g g in the $1 pane: the ring goes to the first row" -k g -k g || exit 1
   check_ring_moves "Ctrl-d in the $1 pane: the ring goes down half the list" -M ctrl -k d -m ctrl || exit 1
   check_ring_moves "g g in the $1 pane: back to the first row" -k g -k g || exit 1
}

# Opens a server, whose channel list the channels-pane jumps are checked in:
# 1 rings the open row (the DMs, Discord's home), n j's ring the n-th row
# below it and Return opens that, for n = 1 to 8, until the window title
# names a server's channel ("#channel | server"). A DM's starts with @, and
# Favorites, the row under the DMs when Discord shows it, left "Friends". A
# row whose Return leaves the title is a server folder (it opens, so the
# next n reaches its first server). "Space backtick, back to the server
# before" did this until the check's first channel (Ctrl+K Return, the quick
# switcher's top row) was a DM: there was no server before, and the jumps ran
# in the DM list, whose ring goes off screen, so they "changed nothing on
# screen" (task B70). Titles name the person's chats, so they are never
# printed.
check_open_server() {
   echo "-- 1, j's, Return: open the first server below the DMs"
   rows=1
   while [ "$rows" -le 8 ]; do
      js=""
      n=0
      while [ "$n" -lt "$rows" ]; do
         js="$js -k j"
         n=$((n + 1))
      done
      # shellcheck disable=SC2086 # js is a word list on purpose.
      check_step "1, $rows j, Return" -k 1 $js -k Return || return 1
      now_title=$(check_title)
      case "$now_title" in
         "#"*)
            echo "   a server's channel opened on row $rows"
            return 0
            ;;
      esac
      rows=$((rows + 1))
   done
   check_fail "no server opened on the 8 rows below the DMs"
   return 1
}

# In the servers pane a held j moves the ring down and a held k back up,
# to the top row, Discord's home (the DMs), which Return opens: the DM list
# is long enough to hold j in, where a server may have three text channels.
# check_open_server then opens a server, whose channel list the jumps are
# checked in.
check_list_hold_steps() {
   # Keys repeat as Omarchy sets them (40 a second after 250 ms), not at
   # sway's 25 after 600 ms; set back after.
   swaymsg -q 'input type:keyboard repeat_rate 40' 2>/dev/null
   swaymsg -q 'input type:keyboard repeat_delay 250' 2>/dev/null
   check_bar_changes "1: the servers pane, for a held j" -k 1 || exit 1
   # The key repeats about 70 times in 2 s; the screenshots, each tens of
   # ms, catch 15 to 19 moves of the ring, and fewer than 12 is a list held
   # back. The ring stopped at release (0 ms after) in every run; a poll
   # every 50 ms plus a screenshot gives the 150 ms bound.
   check_hold_key j "hold j for 2 s in the servers pane: the ring keeps up" check_servers_strip 150 12
   check_hold_key k "hold k for 2 s in the servers pane: the ring keeps up" check_servers_strip 150 12
   check_list_jumps "servers"
   check_title_note "Return: the top row (the DMs) opens" -k Return || exit 1
   check_bar_changes "2: the channels pane (the DM list), for a held j" -k 2 || exit 1
   # Each change is a channel drawn: the chat's header names it. Discord
   # gives up drawing a channel when the next opens within about 210 ms, so
   # vimcord opens one per 250 ms (task B65a): it drew every 260 ms, 6 to 9
   # times in a hold, where every repeat opening a channel drew it once or
   # not at all, then after the key was let go. The first repeat comes at
   # 250 ms, so 8 is the most a 2 s hold draws; fewer than 6 is the chat
   # held back. After release one more open may go, drawn about 500 ms on.
   check_hold_key j "hold j for 2 s in the channels pane: how often the chat draws" check_chat_header 700 6
   check_hold_key k "hold k for 2 s in the channels pane: how often the chat draws" check_chat_header 700 6
   check_bar_changes "Escape: back to the messages pane" -k Escape || exit 1
   check_open_server || exit 1
   # A server's channel list fits on screen, where the DM list's ring goes
   # off it. After j opens a channel the message box has Discord's focus:
   # G must put it back in the list first.
   check_bar_changes "2: the channels pane (a server's list)" -k 2 || exit 1
   check_title_note "j: the next channel opens, the message box takes the focus" -k j || exit 1
   check_list_jumps "channels"
   check_bar_changes "Escape: back to the messages pane" -k Escape || exit 1
   swaymsg -q 'input type:keyboard repeat_rate 25' 2>/dev/null
   swaymsg -q 'input type:keyboard repeat_delay 600' 2>/dev/null
}
