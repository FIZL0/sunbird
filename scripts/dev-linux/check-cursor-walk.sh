# shellcheck shell=sh
# vimcord-check's walk of the message cursor (task B66): j and k move it one
# message per press, slow or fast, and never skip one. vimcord logs where j
# and k put the cursor ("message cursor: j on <id>"); the walk reads those
# lines and never prints the ids. From the newest message it walks up with k
# a press at a time, then back down with j: j must visit the same messages
# in the opposite order, each press one message on. A fast burst of k then
# as many j must come back to the message it left. Sourced by
# vimcord-check.sh.

# How many slow presses each way, and how many in a fast burst.
CHECK_WALK_SLOW=20
CHECK_WALK_FAST=10

# The message the log last says j or k put the cursor on, from line $1 on.
check_walk_at() {
   tail -n "+$1" "$LOG" | grep -a -o 'message cursor: [jk] on [0-9]*' | tail -n 1 | sed 's/.* on //'
}

# Presses key $1 $3 times, a press at a time, from message $2, and prints
# where each left the cursor, one id a line (the one before when it did not
# move).
check_walk_slow() {
   at="$2"
   i=0
   while [ "$i" -lt "$3" ]; do
      from=$(($(wc -l <"$LOG") + 1))
      check_keys -k "$1" || return 1
      # The log line may come a while after the key: wait for it, up to 2 s.
      tries=0
      now=""
      while [ -z "$now" ] && [ "$tries" -lt 20 ]; do
         sleep 0.1
         now=$(check_walk_at "$from")
         tries=$((tries + 1))
      done
      # A wait may still land it further: let it end.
      sleep 0.4
      now=$(check_walk_at "$from")
      [ -n "$now" ] && at="$now"
      echo "$at"
      i=$((i + 1))
   done
}

check_cursor_walk_steps() {
   echo "-- the cursor walk: k and j one message per press"
   check_step "G: to the newest message" -M shift -k g -m shift || exit 1
   from=$(($(wc -l <"$LOG") + 1))
   check_step "k: the cursor one message up" -k k || exit 1
   start=$(check_walk_at "$from")
   if [ -z "$start" ]; then
      echo "   no 'message cursor' line in the log: no message cursor on this build? walk skipped"
      return 0
   fi
   ups=$(check_walk_slow k "$start" "$CHECK_WALK_SLOW") || exit 1
   # A channel shorter than the walk: k stays on its oldest message, so the
   # walk up may end in presses that stayed. Only there; j then walks back
   # as many presses as k moved.
   moves=$(echo "$ups" | uniq)
   stayed=$(($(echo "$ups" | wc -l) - $(echo "$moves" | wc -l)))
   oldest=$(echo "$moves" | tail -n 1)
   # How many messages the channel holds above the newest, once the walk up
   # reached its oldest (the first k, then the walk's moves); the held k
   # can move no more (task T27).
   CHECK_WALK_ABOVE=""
   if [ "$stayed" -gt 0 ]; then
      CHECK_WALK_ABOVE=$(($(echo "$moves" | wc -l) + 1))
      expected=$(printf '%s\n' "$moves"; i=0; while [ "$i" -lt "$stayed" ]; do echo "$oldest"; i=$((i + 1)); done)
      if [ "$ups" = "$expected" ]; then
         echo "   the channel's oldest message after $(echo "$moves" | wc -l) k: the rest stayed there"
      else
         check_fail "k: a press of the slow walk up did not move the cursor, before the channel's top"
      fi
      ups="$moves"
   fi
   downs=$(check_walk_slow j "$oldest" "$(echo "$ups" | wc -l)") || exit 1
   check_alive "cursor walk" || exit 1
   # Each k one message older, each j one newer: no id twice, in order.
   if [ "$ups" != "$(echo "$ups" | sort -n -r -u)" ]; then
      check_fail "k: the slow walk up did not go one older message per press"
   fi
   if [ "$downs" != "$(echo "$downs" | sort -n -u)" ]; then
      check_fail "j: the slow walk down did not go one newer message per press"
   fi
   # j visits what k visited, the other way round, and ends where k began.
   back=$(printf '%s\n%s\n' "$start" "$ups" | sed '$d' | tac)
   if [ "$back" != "$downs" ]; then
      check_fail "j: the walk down did not visit the messages k visited"
   else
      echo "   $(echo "$ups" | wc -l) k then as many j: the same messages, in order, both ways"
   fi
   # A fast burst: wtype's 40 ms between keys is inside the cursor's 60 ms
   # wait after a scroll. A press that comes while the list has not drawn
   # the next row is dropped, not queued (task B72), so the burst up and the
   # burst down may move a different number of messages: each must go one
   # message at a time, and j back over the messages k visited (task B72a).
   before=$(check_walk_at 1)
   from=$(($(wc -l <"$LOG") + 1))
   # shellcheck disable=SC2046 # one -k k per press on purpose.
   check_step "k k k...: a fast burst up" $(printf -- '-k k %.0s' $(seq "$CHECK_WALK_FAST")) || exit 1
   ks=$(check_walk_ids k "$from")
   from=$(($(wc -l <"$LOG") + 1))
   # shellcheck disable=SC2046 # one -k j per press on purpose.
   check_step "j j j...: as many j fast" $(printf -- '-k j %.0s' $(seq "$CHECK_WALK_FAST")) || exit 1
   js=$(check_walk_ids j "$from")
   if [ -z "$ks" ]; then
      check_fail "k: the fast burst did not move the cursor"
   elif ! check_walk_in_order k "$ks" || ! check_walk_in_order j "$js"; then
      check_fail "the fast bursts did not go one message per move"
   elif ! check_walk_back "$(printf '%s\n%s\n' "$before" "$ks")" "$js"; then
      check_fail "j: the fast burst down did not walk back over the messages the burst up visited"
   else
      echo "   $CHECK_WALK_FAST k then $CHECK_WALK_FAST j, fast: $(echo "$ks" | wc -l) up and $(echo "$js" | wc -l) back, in order"
   fi
   check_step "G: back to the newest message" -M shift -k g -m shift || exit 1
   check_cursor_hold_steps
}

# How many 'message cursor: j|k on' lines the log holds.
check_walk_moves() {
   grep -a -c 'message cursor: [jk] on' "$LOG"
}

# Holds key $1 for 2 s, repeating at the system rate set by the caller
# ($2 a second after $3 ms), and checks that the cursor moved about one
# message per repeat while held, at most $4 messages, and at most the last
# repeat's own move once the key was let go (task B72), one message at a
# time in order (task B72a). Sets CHECK_HOLD_MOVED to how many messages it
# moved, and after k CHECK_HOLD_IDS to the messages it visited.
check_cursor_hold_key() {
   key="$1"
   rate="$2"
   delay="$3"
   most="$4"
   before=$(check_walk_moves)
   from=$(($(wc -l <"$LOG") + 1))
   start=$(($(date +%s%N) / 1000000))
   # shellcheck disable=SC2086 # WTYPE_US is a word list on purpose.
   if ! timeout 10 wtype $WTYPE_US -P "$key" -s 2000 -p "$key"; then
      check_fail "wtype could not hold $key"
      CHECK_HOLD_MOVED=0
      return
   fi
   released=$(($(date +%s%N) / 1000000))
   # A move the last repeat started may still be written: 100 ms.
   sleep 0.1
   held=$(($(check_walk_moves) - before))
   sleep 1.5
   after=$(($(check_walk_moves) - before - held))
   repeats=$((1 + (released - start - delay) * rate / 1000))
   [ "$repeats" -gt "$most" ] && repeats="$most"
   echo "   held $key $((released - start)) ms: about $repeats repeats, the cursor moved $held messages, $after after release"
   # The last repeat's own move may land once the list draws, up to a few
   # 60 ms waits later at a tall row; a second one would be a queue.
   if [ "$after" -gt 1 ]; then
      check_fail "$key held: the cursor moved $after more messages after the key was let go"
   fi
   # Repeats that come while the list has not drawn the next row yet are
   # dropped, not queued. In the check's channel, whose rows are tall (2 to
   # 5 on screen), a held k moved 49 to 62 messages for 71 repeats while a
   # wait on fewer rows took its full 60 ms (task B72a). Main's code before
   # B72 moved 26.
   if [ $((held * 4)) -lt $((repeats * 3)) ]; then
      check_fail "$key held: the cursor moved $held messages for about $repeats repeats (fewer than 3 in 4)"
   fi
   # In order: each k one message older, each j one newer, and j back over
   # the messages k visited (task B72a). The newest message, where k began,
   # is not in the log, so j's last move may go there.
   ids=$(check_walk_ids "$key" "$from")
   check_walk_in_order "$key" "$ids" || check_fail "$key held: the cursor did not go one message per move"
   if [ "$key" = k ]; then
      CHECK_HOLD_IDS="$ids"
   elif ! check_walk_back "$CHECK_HOLD_IDS" "$ids"; then
      check_fail "j held: the cursor did not walk back over the messages the held k visited"
   fi
   CHECK_HOLD_MOVED="$held"
}

# The messages the log says key $1 put the cursor on from line $2 on, one id
# a line.
check_walk_ids() {
   tail -n "+$2" "$LOG" | grep -a -o "message cursor: $1 on [0-9]*" | sed 's/.* on //'
}

# Whether the ids $2 go one way only: older each k ($1), newer each j.
check_walk_in_order() {
   if [ "$1" = k ]; then
      [ "$2" = "$(echo "$2" | sort -n -r -u)" ]
   else
      [ "$2" = "$(echo "$2" | sort -n -u)" ]
   fi
}

# Whether the j moves $2 walk back over the k moves $1 (one id a line, in
# the order visited, with the message k began on first where it is known):
# j's first moves are k's messages in reverse, as many as k visited. j may
# go on past them (its ids are checked in order apart): the message k began
# on, when $1 does not hold it, and newer.
check_walk_back() {
   n=$(echo "$2" | wc -l)
   visited=$(echo "$1" | wc -l)
   [ "$n" -ge "$visited" ] && n=$((visited - 1))
   [ "$n" -le 0 ] && return 0
   [ "$(echo "$2" | head -n "$n")" = "$(echo "$1" | tac | sed 1d | head -n "$n")" ]
}

# A held k from the newest message, then a held j back down, at the
# repeat rate Omarchy sets (40 a second after 250 ms); set back after.
check_cursor_hold_steps() {
   echo "-- hold k, then j, for 2 s: the cursor moves one message per repeat"
   swaymsg -q 'input type:keyboard repeat_rate 40' 2>/dev/null
   swaymsg -q 'input type:keyboard repeat_delay 250' 2>/dev/null
   # In a channel shorter than the hold, k stops at its oldest message.
   check_cursor_hold_key k 40 250 "${CHECK_WALK_ABOVE:-1000}"
   # j walks back over what k moved: with nothing moved it would check nothing.
   if [ "$CHECK_HOLD_MOVED" -gt 0 ]; then
      check_cursor_hold_key j 40 250 "$CHECK_HOLD_MOVED"
   else
      check_fail "k held: the cursor did not move, so the held j has nothing to walk back"
   fi
   check_alive "cursor hold" || exit 1
   swaymsg -q 'input type:keyboard repeat_rate 25' 2>/dev/null
   swaymsg -q 'input type:keyboard repeat_delay 600' 2>/dev/null
   check_step "G: back to the newest message" -M shift -k g -m shift || exit 1
}
