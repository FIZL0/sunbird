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
      # A channel of one message: k from the newest has nowhere to go. The
      # holds still run, in a long channel of their own (task B105).
      if grep -a -q 'no message cursor on this build' "$LOG"; then
         echo "   no message cursor on this build: walk skipped"
         return 0
      fi
      echo "   no 'message cursor' line in the log: a channel of one message; the slow walk and the bursts skipped"
      check_cursor_hold_steps
      return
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
   if [ "$oldest" = "$start" ]; then
      check_walk_one_above "$start"
      check_cursor_walk_bursts
      return
   fi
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
   check_cursor_walk_bursts
}

# For a channel with one message above the newest: the first k, from the
# newest, reached the oldest ($1) already, so every press of the slow walk
# up stayed there and there is no walk to go back over (task B94). One j
# goes one message newer: ids are Discord snowflakes, in order of age, and
# fit sh's 64-bit numbers.
check_walk_one_above() {
   CHECK_WALK_ABOVE=1
   echo "   the channel's oldest message after the first k: the walk's presses stayed there"
   down=$(check_walk_slow j "$1" 1) || exit 1
   check_alive "cursor walk" || exit 1
   if [ -z "$down" ] || [ "$down" -le "$1" ]; then
      check_fail "j: a press from the channel's oldest message did not move the cursor to a newer one"
   else
      echo "   1 j from the oldest message: one newer"
   fi
}

# The fast bursts of k and j, then the holds (check_cursor_hold_steps).
check_cursor_walk_bursts() {
   # A fast burst: wtype's 40 ms between keys is inside the cursor's 60 ms
   # wait after a scroll. A press that comes while the list has not drawn
   # the next row is dropped, not queued (task B72), so the burst up and the
   # burst down may move a different number of messages: each must go one
   # message at a time, and j back over the messages k visited (task B72a).
   [ "${VIMCORD_CHECK_KEYBOARD:-wtype}" != kernel ] \
      || echo "   NOTE: the kernel keyboard's keys come about 110 ms apart, past the 60 ms wait: presses inside it are not tried (wtype tries them)"
   before=$(check_walk_at 1)
   from=$(($(wc -l <"$LOG") + 1))
   # shellcheck disable=SC2046 # one -k k per press on purpose.
   check_step "k k k...: a fast burst up" $(printf -- '-k k %.0s' $(seq "$CHECK_WALK_FAST")) || exit 1
   check_walk_quiet "the fast burst up"
   ks=$(check_walk_ids k "$from")
   from=$(($(wc -l <"$LOG") + 1))
   # shellcheck disable=SC2046 # one -k j per press on purpose.
   check_step "j j j...: as many j fast" $(printf -- '-k j %.0s' $(seq "$CHECK_WALK_FAST")) || exit 1
   check_walk_quiet "the fast burst down"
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

# How many 'message cursor: j|k on' lines the log holds: 0 too, after a
# channel of one message (grep -c then fails, which would end the check).
check_walk_moves() {
   grep -a -c 'message cursor: [jk] on' "$LOG" || true
}

# Waits until no new 'message cursor' line came for 1 s, up to 5 s, so the
# moves of $1 (the keys check_step sent) are all in the log before the
# check reads them: under load Discord can freeze for a second (task
# B114). Says so when one came after check_step's wait, and when the log
# was still busy after 5 s.
check_walk_quiet() {
   quiet_was=$(check_walk_moves)
   quiet_first="$quiet_was"
   quiet_still=0
   quiet_tries=0
   while [ "$quiet_still" -lt 5 ] && [ "$quiet_tries" -lt 25 ]; do
      sleep 0.2
      quiet_now=$(check_walk_moves)
      if [ "$quiet_now" = "$quiet_was" ]; then
         quiet_still=$((quiet_still + 1))
      else
         quiet_still=0
         quiet_was="$quiet_now"
      fi
      quiet_tries=$((quiet_tries + 1))
   done
   if [ "$quiet_was" != "$quiet_first" ]; then
      echo "   NOTE: $1 moved the cursor $((quiet_was - quiet_first)) more times after check_step's wait: Discord took the keys late"
   fi
   if [ "$quiet_still" -lt 5 ]; then
      echo "   NOTE: the cursor still moved 5 s after $1's wait: what the check reads next may miss moves"
   fi
}

# The cursor's bar after a hold of key $1 (task B112). Saves the bar's
# column (check_cursor_bar's strip only, no messages in full) as
# $1-held-after.png in SHOT_DIR, and sets HOLD_BAR_AFTER to the bar's rows
# at this first look, or empty. Without a bar it looks again every 0.25 s
# for up to 3 s, so a list that drew the row late is told apart from one
# that never scrolled to it: HOLD_BAR_LATE says which ("showed N ms
# later" or "none in 3 s more"). A late bar still fails the check.
check_hold_bar_after() {
   HOLD_BAR_SHOT="${SHOT_DIR:-${CHECK_DIR:-/tmp}}/$1-held-after.png"
   HOLD_BAR_AFTER=$(check_cursor_bar)
   grim -g "$CHECK_BAR_STRIP" "$HOLD_BAR_SHOT" 2>/dev/null || true
   HOLD_BAR_LATE=""
   [ -n "$HOLD_BAR_AFTER" ] && return 0
   after_tries=0
   after_bar=""
   while [ -z "$after_bar" ] && [ "$after_tries" -lt 12 ]; do
      sleep 0.25
      after_bar=$(check_cursor_bar)
      after_tries=$((after_tries + 1))
   done
   if [ -n "$after_bar" ]; then
      HOLD_BAR_LATE="showed $((after_tries * 250)) ms later"
   else
      HOLD_BAR_LATE="none in 3 s more"
   fi
}

# How many messages the 'message cursor: j|k on' lines from line $1 on moved
# the cursor: a move that skipped messages ends in "by N" (a held key speeds
# up, task B94), and one without moved one message.
check_walk_messages() {
   tail -n "+$1" "$LOG" | grep -a -o 'message cursor: [jk] on [0-9]*\( by [0-9]*\)\?' \
      | awk '{ n += ($6 == "by" ? $7 : 1) } END { print n + 0 }'
}

# The fewest messages a 2 s hold at 40 repeats a second must move (task
# B94): a held key speeds up after its first few repeats, so it keeps up
# with the repeats even when the list drops some of them.
CHECK_HOLD_LEAST=60

# Of the key repeats of a hold, how many in 10 must each move the cursor,
# and the longest it may stand still meanwhile, in milliseconds (task
# B126a). Moves, not messages: the 3 messages a press of a sped-up key
# (task B94) reach CHECK_HOLD_LEAST while more than a third of the repeats
# move nothing.
CHECK_HOLD_MOVES_IN_10=9
CHECK_HOLD_GAP_MS=100

# Discord opens a channel with its newest 10 messages and loads 20 more each
# time the list reaches the oldest: a k that waits (vimcord's "k waits" line)
# after fewer moves than this stands still for another reason (task B111).
CHECK_HOLD_LOADED=9

# Copies each 'message cursor: j|k on' line that comes into LOG from now on,
# and each 'k waits at the oldest loaded message' one, to file $1, the time it came first, in milliseconds since 1970: the log's
# own lines carry no time. Looks every 2 ms, for 20 s at most. Runs until
# killed: start it with &. Makes $1 once it watches.
check_hold_stamps() {
   exec python3 -I -c '
import re, sys, time
log = open(sys.argv[1], "rb")
log.seek(0, 2)
out = open(sys.argv[2], "w", buffering=1)
move = re.compile(rb"message cursor: (?:[jk] on \d+(?: by \d+)?|k waits at the oldest loaded message)")
end = time.monotonic() + 20
rest = b""
while time.monotonic() < end:
    new = log.read()
    if not new:
        time.sleep(0.002)
        continue
    now = time.time_ns() // 1000000
    *lines, rest = (rest + new).split(b"\n")
    for line in lines:
        found = move.search(line)
        if found:
            print(now, found.group().decode(), file=out)
' "$LOG" "$1"
}

# Reads the stamped moves of key $2 in file $1 (check_hold_stamps) for a
# hold pressed at $3 and let go at $4, in milliseconds, with $5 repeats a
# second after $6 ms. Prints four numbers: the presses (the first, and each
# repeat due by the clock while held: Discord's log does not say when one
# fired, and a trace found as many fired, within one), the moves from the
# press to 100 ms after release,
# the longest time the cursor stood still from the first repeat to the
# release, and how far into the hold that began. The time from the press to
# its first repeat is the repeat delay, not a gap.
check_hold_count() {
   awk -v key="$2" -v press="$3" -v release="$4" -v rate="$5" -v delay="$6" '
      function still(to) {
         if (to - last > gap) { gap = to - last; at = last - press }
         last = to
      }
      BEGIN { first = press + delay; last = first; gap = 0; at = delay }
      $2 == "message" && $3 == "cursor:" && $4 == key && $5 == "on" && $1 >= press && $1 <= release + 100 {
         moves++
         if ($1 > first && $1 <= release) still($1)
      }
      END {
         if (release > first) still(release)
         presses = 1 + (release >= first ? int((release - first) * rate / 1000) + 1 : 0)
         print presses, moves + 0, gap, at
      }' "$1"
}

# Whether the held key $2 of file $1 (check_hold_stamps), pressed at $3 and
# let go at $4 with the cursor on the newest message, reached the oldest
# message Discord has loaded: vimcord says it waits there, a few hundred
# milliseconds after the move onto it, which may be after the release.
# Prints how many messages it moved by then and the time of that move, or
# nothing. The keys can move no more until Discord loads older ones, so the
# hold is judged up to there (the person's answer to task B111).
check_hold_top() {
   awk -v key="$2" -v press="$3" -v release="$4" -v loaded="$CHECK_HOLD_LOADED" '
      $2 != "message" || $3 != "cursor:" || $4 != key || $1 < press { next }
      $5 == "waits" { if (moved >= loaded && last <= release) { print moved, last; exit } next }
      $5 == "on" { moved += ($7 == "by" ? $8 : 1); last = $1 }' "$1"
}

# Says how many of the presses of held key $1 moved the cursor, and fails
# when fewer than CHECK_HOLD_MOVES_IN_10 in 10 did or the cursor stood still
# longer than CHECK_HOLD_GAP_MS. $2 to $5: check_hold_count's numbers.
check_hold_judge() {
   echo "   held $1: $2 key repeats due (the press included), $3 moves, longest gap between moves $4 ms, $5 ms into the hold (load $(cut -d ' ' -f 1 /proc/loadavg 2>/dev/null))"
   # One lost repeat is no slowness in the few before a k's oldest message.
   if [ $(($3 * 10)) -lt $(($2 * CHECK_HOLD_MOVES_IN_10)) ] && [ "$3" -lt $(($2 - 1)) ]; then
      check_fail "$1 held: only $3 of $2 key repeats moved the cursor (fewer than $CHECK_HOLD_MOVES_IN_10 in 10)"
   fi
   if [ "$4" -gt "$CHECK_HOLD_GAP_MS" ]; then
      check_fail "$1 held: the cursor stood still for $4 ms, $5 ms into the hold (more than $CHECK_HOLD_GAP_MS)"
   fi
}

# Holds key $1 for 2 s, repeating at the system rate set by the caller
# ($2 a second after $3 ms), and checks that the cursor moved at least $4
# messages while held, at most the last repeat's own move once the key was
# let go (task B72), always the same way (task B72a), and that its bar is
# on screen halfway through the hold and after it: the list keeps up with
# the cursor (task B94). With $5 "repeats", also that the moves keep up with
# the key repeats (check_hold_judge): only where the channel is long enough.
# A held k that reached the oldest message loaded (check_hold_top) is judged
# up to there, and need not move $4.
# Sets CHECK_HOLD_MOVED to how many messages it moved, and CHECK_HOLD_TOP to
# how many it had moved at the oldest one loaded, or to nothing.
check_cursor_hold_key() {
   key="$1"
   rate="$2"
   delay="$3"
   least="$4"
   judge="${5:-}"
   before=$(check_walk_moves)
   from=$(($(wc -l <"$LOG") + 1))
   rm -f "$CHECK_DIR/hold-bar"
   (sleep 1.2 && check_cursor_bar >"$CHECK_DIR/hold-bar") &
   bar_pid=$!
   rm -f "$CHECK_DIR/hold-stamps"
   check_hold_stamps "$CHECK_DIR/hold-stamps" 9>&- &
   stamps_pid=$!
   stamps_tries=0
   while [ ! -e "$CHECK_DIR/hold-stamps" ] && [ "$stamps_tries" -lt 50 ]; do
      sleep 0.1
      stamps_tries=$((stamps_tries + 1))
   done
   start=$(($(date +%s%N) / 1000000))
   # shellcheck disable=SC2086 # WTYPE_US is a word list on purpose.
   if ! timeout 10 wtype $WTYPE_US -P "$key" -s 2000 -p "$key"; then
      check_fail "wtype could not hold $key"
      kill "$stamps_pid" 2>/dev/null || true
      wait "$stamps_pid" 2>/dev/null || true
      wait "$bar_pid"
      rm -f "$CHECK_DIR/hold-bar" "$CHECK_DIR/hold-stamps"
      CHECK_HOLD_MOVED=0
      return
   fi
   released=$(($(date +%s%N) / 1000000))
   # A move the last repeat started may still be written: 100 ms.
   sleep 0.1
   moves=$(($(check_walk_moves) - before))
   held=$(check_walk_messages "$from")
   sleep 1.5
   after=$(($(check_walk_moves) - before - moves))
   kill "$stamps_pid" 2>/dev/null || true
   wait "$stamps_pid" 2>/dev/null || true
   wait "$bar_pid"
   bar_held=$(cat "$CHECK_DIR/hold-bar" 2>/dev/null)
   rm -f "$CHECK_DIR/hold-bar"
   check_hold_bar_after "$key"
   repeats=$((1 + (released - start - delay) * rate / 1000))
   echo "   held $key $((released - start)) ms: about $repeats repeats, the cursor moved $held messages in $moves moves, $after moves after release"
   # The last repeat's own move may land once the list draws, up to a few
   # 60 ms waits later at a tall row; a second one would be a queue.
   if [ "$after" -gt 1 ]; then
      check_fail "$key held: the cursor moved $after more times after the key was let go"
   fi
   judged_to="$released"
   CHECK_HOLD_TOP=""
   if [ "$judge" = repeats ]; then
      if [ -e "$CHECK_DIR/hold-stamps" ]; then
         if [ "$key" = k ]; then
            top=$(check_hold_top "$CHECK_DIR/hold-stamps" k "$start" "$released")
            if [ -n "$top" ]; then
               judged_to=${top#* }
               least=${top% *}
               CHECK_HOLD_TOP="$least"
               echo "   held k reached the oldest message Discord has loaded: $least messages up, $((judged_to - released + 2000)) ms into the hold; judged up to there"
            fi
         fi
         # wtype holds the key 2000 ms by its own clock and then exits, so
         # the press is counted back from there: its start takes a while.
         # shellcheck disable=SC2046 # four numbers, four words.
         check_hold_judge "$key" $(check_hold_count "$CHECK_DIR/hold-stamps" "$key" $((released - 2000)) "$judged_to" "$rate" "$delay")
      else
         check_fail "$key held: the moves could not be timed, so the key repeats are not checked (needs python3)"
      fi
   fi
   rm -f "$CHECK_DIR/hold-stamps"
   # Repeats that come while the list has not drawn the next row yet are
   # dropped, not queued (task B72a): before B94 a held k moved 49 to 62
   # messages for about 71 repeats, which felt slow.
   if [ "$held" -lt "$least" ]; then
      check_fail "$key held: the cursor moved $held messages in 2 s (fewer than $least)"
   fi
   # The list keeps up: the cursor's bar shows during and after the hold.
   if [ -z "$bar_held" ]; then
      check_fail "$key held: no cursor bar on screen 1.2 s into the hold (the list did not keep up)"
   fi
   if [ -z "$HOLD_BAR_AFTER" ]; then
      check_fail "$key held: no cursor bar on screen after the hold ($HOLD_BAR_LATE; its column: $HOLD_BAR_SHOT)"
   fi
   # Always the same way: each k older, each j newer. A held key skips
   # messages once it speeds up, so j need not visit k's messages.
   ids=$(check_walk_ids "$key" "$from")
   check_walk_in_order "$key" "$ids" || check_fail "$key held: the cursor did not go one way only"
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

# How many messages above the newest a channel needs for the held k's rate
# (task T56): a 2 s hold at 40 repeats a second, about 3 moves in 4 repeats
# and more once it speeds up, needs more than 60.
CHECK_WALK_LONG_ABOVE=80

# Picks a server text channel with at least CHECK_WALK_LONG_ABOVE messages
# above its newest (task T56): from Discord's own cache
# (CHECK_STORE_JS), channels whose names are printable ASCII without spaces
# and found once among all the servers, and not inside another channel's
# name (task T57), not even with letters between (task B104), so "#name" in the quick switcher finds that one; then up to 20 of them asked for their last 100 messages
# through Discord's API, as the account. Prints "ok", the channel's name and
# the server's, or "none" (or what went wrong). The check prints the
# channel's name (task B104) and compares the window title with both.
check_walk_long_pick() {
   check_big_await "$CHECK_STORE_JS$CHECK_HONEYPOT_JS"'storeGuilds().then(async guilds => {
      const bad = new RegExp('"$(jq -cn --arg s "$CHECK_HONEYPOT_NAME" '$s')"', "i");
      const badTopic = new RegExp('"$(jq -cn --arg s "$CHECK_HONEYPOT_TOPIC" '$s')"', "i");
      const ascii = s => /^[ -~]+$/.test(s || "") && !/\s/.test(s);
      const seen = {};
      const names = [];
      const all = [];
      for (const g of guilds) {
         const rows = g.channels;
         for (const c of rows) {
            // # in the switcher finds announcement channels (5) too.
            if (c.type !== 0 && c.type !== 5) continue;
            seen[c.name] = (seen[c.name] || 0) + 1;
            names.push(String(c.name || "").toLowerCase());
            // No honeypot (task T115): keys are pressed in the one picked.
            if (!c.listed || bad.test(c.name) || badTopic.test(String(c.topic || ""))) continue;
            if (c.type === 0 && ascii(c.name) && /^[ -~]+$/.test(g.name || "")) all.push({ id: c.id, name: c.name, guild: g.name });
         }
      }
      // The switcher ranks a short name under a longer one holding it (task T57): a
      // name found inside another channel'"'"'s name may not be its top hit.
      // The switcher'"'"'s search is fuzzy (task B104): a name whose letters
      // come in order in another channel'"'"'s name is left out too.
      const fuzzy = (n, o) => { let i = 0; for (const ch of o) if (ch === n[i]) i++; return i === n.length; };
      const inside = n => names.some(o => o !== n && fuzzy(n, o));
      // Each name is looked for in every other one only when its turn
      // comes, a few at a time between waits: all at once ran past the
      // runtime'"'"'s 1 s for one promise job under load, which stops the
      // job, and the check never got an answer (task B114).
      const once = all.filter(c => seen[c.name] === 1);
      let asked = 0;
      let looked = 0;
      for (const c of once) {
         if (asked >= 20) break;
         if (++looked % 20 === 0) await phoenix.sleep(0);
         if (inside(c.name.toLowerCase())) continue;
         asked++;
         let got;
         try {
            const r = await phoenix.discord.get("/channels/" + c.id + "/messages?limit=100");
            if (!r.ok) continue;
            got = r.json();
         } catch (e) { continue; }
         if (Array.isArray(got) && !botWarns(got) && got.length > '"$CHECK_WALK_LONG_ABOVE"') {
            globalThis.__vimcordBig = "ok " + c.name + " " + c.guild;
            return;
         }
         await phoenix.sleep(250);
      }
      globalThis.__vimcordBig = "none (" + once.length + " channel names found once, " + asked + " asked)";
   }).catch(e => { globalThis.__vimcordBig = "error " + e; }); 1' 90
}

# Picks a decoy for CHECK_WALK_LOSE_FIRST (task T88): a text channel other
# than #$1, picked as check_walk_long_pick picks (printable ASCII, found
# once, not inside another name), so "#decoy" Return opens it and not #$1.
# Prints "ok" and its name, or "none".
check_walk_decoy_pick() {
   check_big_await "$CHECK_STORE_JS"'storeGuilds().then(async guilds => {
      const ascii = s => /^[ -~]+$/.test(s || "") && !/\s/.test(s);
      const seen = {};
      const names = [];
      const all = [];
      for (const g of guilds) {
         const rows = g.channels;
         for (const c of rows) {
            if (c.type !== 0 && c.type !== 5) continue;
            seen[c.name] = (seen[c.name] || 0) + 1;
            names.push(String(c.name || "").toLowerCase());
            if (c.listed && c.type === 0 && ascii(c.name)) all.push(c.name);
         }
      }
      const fuzzy = (n, o) => { let i = 0; for (const ch of o) if (ch === n[i]) i++; return i === n.length; };
      const want = "'"$1"'".toLowerCase();
      let looked = 0;
      for (const n of all) {
         if (++looked % 20 === 0) await phoenix.sleep(0);
         const l = n.toLowerCase();
         if (seen[n] !== 1 || l === want || fuzzy(want, l) || fuzzy(l, want)) continue;
         if (names.some(o => o !== l && fuzzy(l, o))) continue;
         globalThis.__vimcordBig = "ok " + n;
         return;
      }
      globalThis.__vimcordBig = "none";
   }).catch(e => { globalThis.__vimcordBig = "error " + e; }); 1' 90
}

# One try at opening text channel #$1 of server $2 with the quick switcher
# (# looks for text channels only; Return opens the top hit), from the
# channel whose window title is $3. The name is typed, and Return pressed
# once the search has drawn its hits, only with the switcher open: else the
# check ends (task B159b). A Return before the hits opens the top of the
# switcher's Previous Channels (task B104). Returns 0 when the window title
# names the channel; else says what opened, goes back to $3 and returns 1.
# $4, when given, is typed instead of $1: a decoy that opens another channel
# (task T88).
check_walk_switch_to() {
   switch_want="#$1 | $2 - Discord"
   check_step "Ctrl+K" -M ctrl -k k -m ctrl || exit 1
   check_switcher_open_channel "open a channel with $CHECK_WALK_LONG_ABOVE messages or more above the newest" "${4:-$1}"
   # Under load the title can change a while after Return (task B105): up
   # to 5 s.
   switch_tries=0
   switch_now=$(check_title)
   while [ "$switch_now" != "$switch_want" ] && [ "$switch_tries" -lt 25 ]; do
      sleep 0.2
      switch_now=$(check_title)
      switch_tries=$((switch_tries + 1))
   done
   # What the try opened: long, nothing or other (task T95 reads it).
   CHECK_WALK_SWITCH_OPENED=long
   [ "$switch_now" = "$switch_want" ] && return 0
   if [ "$switch_now" = "$3" ]; then
      CHECK_WALK_SWITCH_OPENED=nothing
      echo "   this try opened nothing: the window title did not change"
      # Nothing opened: the switcher may still be open.
      check_keys -k Escape
      sleep 1
      # Live, that Escape left the switcher open (task T95). Ctrl+K closes
      # it; Escape brings vimcord back to NORMAL.
      if [ "$(check_switcher_open)" = open ]; then
         echo "   Escape left the quick switcher open: Ctrl+K closes it"
         check_keys -M ctrl -k k -m ctrl -s 800 -k Escape
         sleep 1
      fi
   else
      CHECK_WALK_SWITCH_OPENED=other
      echo "   this try opened another channel"
      # Back to the walk's channel, the switcher's most recent one.
      check_step "Ctrl+K" -M ctrl -k k -m ctrl || exit 1
      check_switcher_return "back to the channel before (Ctrl+K Return)" || exit 1
      switch_tries=0
      while [ "$(check_title)" != "$3" ] && [ "$switch_tries" -lt 25 ]; do
         sleep 0.2
         switch_tries=$((switch_tries + 1))
      done
      if [ "$(check_title)" != "$3" ]; then
         check_fail "Ctrl+K Return did not open the channel the walk ran in again"
      fi
   fi
   return 1
}

# Opens a channel with at least CHECK_WALK_LONG_ABOVE messages above the
# newest with the quick switcher, for the held k (task T56), and puts the
# cursor on its newest message. Sets CHECK_WALK_LONG_FROM to the window
# title before, when it opened one. Fails (status 1) with a line saying why
# when it found or opened none.
check_walk_open_long() {
   CHECK_WALK_LONG_FROM=""
   picked=$(check_walk_long_pick)
   case "$picked" in
      "ok "*) ;;
      *)
         echo "   no channel with $CHECK_WALK_LONG_ABOVE messages above the newest found: ${picked:-no answer from the debug shell}"
         return 1
         ;;
   esac
   picked=${picked#ok }
   long_name=${picked%% *}
   long_guild=${picked#* }
   echo "   the long channel: #$long_name"
   before=$(check_title)
   # A retry asked for (CHECK_WALK_LOSE_FIRST) runs only on a try from
   # another channel: with the long channel open already, the run left it
   # untested and passed (task B123). Ctrl+K Return opens the switcher's
   # most recent other channel first.
   if [ "$before" = "#$long_name | $long_guild - Discord" ] && [ "${CHECK_WALK_LOSE_FIRST:-0}" != 0 ]; then
      check_step "Ctrl+K" -M ctrl -k k -m ctrl || exit 1
      check_switcher_return "leave the long channel, so the asked retry runs (Ctrl+K Return)" || exit 1
      leave_tries=0
      while [ "$(check_title)" = "$before" ] && [ "$leave_tries" -lt 25 ]; do
         sleep 0.2
         leave_tries=$((leave_tries + 1))
      done
      before=$(check_title)
      if [ "$before" = "#$long_name | $long_guild - Discord" ]; then
         check_fail "CHECK_WALK_LOSE_FIRST: the long channel is open and Ctrl+K Return did not leave it"
         return 1
      fi
      # The place it opened still loads (live, a DM's profile panel).
      sleep 5
   fi
   if [ "$before" = "#$long_name | $long_guild - Discord" ]; then
      echo "   a channel with $CHECK_WALK_LONG_ABOVE messages or more above the newest is open already"
   else
      # A Return that reached the switcher before the typed name did opened
      # the top of its Previous Channels instead (task B104): another try,
      # up to 3.
      long_try=1
      # CHECK_WALK_LOSE_FIRST=1 types a decoy channel's name on the first
      # try, so the retry below runs live (task T88). The decoy uses one of
      # the 3 tries.
      long_decoy=""
      long_lose=""
      if [ "${CHECK_WALK_LOSE_FIRST:-0}" = 1 ]; then
         long_decoy=$(check_walk_decoy_pick "$long_name")
         case "$long_decoy" in
            "ok "*)
               long_decoy=${long_decoy#ok }
               long_lose=other
               echo "   CHECK_WALK_LOSE_FIRST: the first try types #$long_decoy"
               ;;
            *)
               # Asked for the retry: a run without it must not pass.
               check_fail "CHECK_WALK_LOSE_FIRST: no decoy channel found: ${long_decoy:-no answer from the debug shell}"
               long_decoy=""
               ;;
         esac
      fi
      # CHECK_WALK_LOSE_FIRST=nothing types a name no channel has on the
      # first try, so the retry after a try that opened nothing runs live
      # (task T95).
      if [ "${CHECK_WALK_LOSE_FIRST:-0}" = nothing ]; then
         long_decoy=zqxjvkzqxjvk
         long_lose=nothing
         echo "   CHECK_WALK_LOSE_FIRST=nothing: the first try types #$long_decoy, a name no channel has"
      fi
      while ! check_walk_switch_to "$long_name" "$long_guild" "$before" ${long_decoy:+"$long_decoy"}; do
         # Asked for one kind of retry: a first try that took the other
         # branch does not check it.
         if [ -n "$long_lose" ] && [ "$CHECK_WALK_SWITCH_OPENED" != "$long_lose" ]; then
            check_fail "CHECK_WALK_LOSE_FIRST: the first try opened $CHECK_WALK_SWITCH_OPENED, not $long_lose"
         fi
         long_lose=""
         long_decoy=""
         if [ "$long_try" -ge 3 ]; then
            check_fail "the long channel did not open in 3 tries: the held k's rate is not checked"
            return 1
         fi
         # Not back in the walk's channel: a next try would leave the wrong one.
         [ "$(check_title)" = "$before" ] || return 1
         long_try=$((long_try + 1))
         echo "   try $long_try"
      done
      if [ -n "$long_lose" ]; then
         check_fail "CHECK_WALK_LOSE_FIRST: the first try opened the long channel, so no retry ran"
      fi
      CHECK_WALK_LONG_FROM="$before"
      # A server's first open loads its channel list and members.
      sleep 5
   fi
   check_step "G: to the long channel's newest message" -M shift -k g -m shift || exit 1
}

# VIMCORD_CHECK_LONG_FIRST=1 (task T115): the areas start in a channel with
# many messages, the one check_walk_open_long picks, not in the one Ctrl+K
# Return opened: that may hold one message, and the slow walk and the fast
# bursts are then skipped. Run after check_open_channel and
# check_honeypot_leave. Exits the check when it opens none: a run asked to
# walk a long channel must not pass without it.
check_walk_long_first() {
   echo "-- VIMCORD_CHECK_LONG_FIRST: a channel with many messages first"
   # CHECK_WALK_LOSE_FIRST's retry is for the held k's own opening.
   first_lose=${CHECK_WALK_LOSE_FIRST:-0}
   CHECK_WALK_LOSE_FIRST=0
   if ! check_walk_open_long; then
      check_fail "VIMCORD_CHECK_LONG_FIRST: no channel with many messages opened"
      exit 1
   fi
   CHECK_WALK_LOSE_FIRST=$first_lose
   if first_why=$(check_honeypot_open); then
      check_fail "VIMCORD_CHECK_LONG_FIRST: the long channel is not safe to press keys in: $first_why"
      exit 1
   fi
}

# A held k from the newest message, then a held j back down, at the
# repeat rate Omarchy sets (40 a second after 250 ms); set back after.
check_cursor_hold_steps() {
   echo "-- hold k, then j, for 2 s: the cursor keeps up with the repeats, $CHECK_HOLD_LEAST messages or more"
   # The held k's rate needs a long channel (task T56): the one Ctrl+K
   # Return opened may hold only a few messages.
   least="$CHECK_HOLD_LEAST"
   judge_repeats=repeats
   if ! check_walk_open_long; then
      judge_repeats=""
      echo "   NOTE: the moves are not checked against the key repeats: that needs the long channel"
      # Without one, the rate is not checked: in a channel shorter than the
      # hold, k stops at its oldest message, and this channel's length is
      # known only when the walk reached its oldest.
      if [ -n "${CHECK_WALK_ABOVE:-}" ] && [ "$CHECK_WALK_ABOVE" -lt "$least" ]; then
         least="$CHECK_WALK_ABOVE"
         echo "   NOTE: the held k's rate is not checked: this channel has $CHECK_WALK_ABOVE messages above the newest, so the held k needs only reach its oldest"
      else
         least=1
         echo "   NOTE: the held k's rate is not checked: this channel's length is not known, so the held k needs only move"
      fi
   fi
   swaymsg -q 'input type:keyboard repeat_rate 40' 2>/dev/null
   swaymsg -q 'input type:keyboard repeat_delay 250' 2>/dev/null
   check_cursor_hold_key k 40 250 "$least" "$judge_repeats"
   # j walks back over what k moved: with nothing moved it would check nothing.
   if [ "$CHECK_HOLD_MOVED" -gt 0 ]; then
      least="$CHECK_HOLD_LEAST"
      [ "$CHECK_HOLD_MOVED" -lt "$least" ] && least="$CHECK_HOLD_MOVED"
      # Further up first: a held j as fast as the k was would reach the
      # newest message before it is let go, and stand still there.
      if [ -n "$judge_repeats" ]; then
         check_step "hold k for 1 s more: room for the held j" -P k -s 1000 -p k || exit 1
         check_walk_quiet "the held k"
      fi
      check_cursor_hold_key j 40 250 "$least" "$judge_repeats"
   else
      check_fail "k held: the cursor did not move, so the held j has nothing to walk back"
   fi
   check_alive "cursor hold" || exit 1
   swaymsg -q 'input type:keyboard repeat_rate 25' 2>/dev/null
   swaymsg -q 'input type:keyboard repeat_delay 600' 2>/dev/null
   check_step "G: back to the newest message" -M shift -k g -m shift || exit 1
   # The areas after start where this one left Discord: back to the channel
   # the walk ran in, the quick switcher's most recent one.
   if [ -n "${CHECK_WALK_LONG_FROM:-}" ]; then
      check_step "Ctrl+K" -M ctrl -k k -m ctrl || exit 1
      check_switcher_return "back to the channel before (Ctrl+K Return)" || exit 1
      if [ "$(check_title)" != "$CHECK_WALK_LONG_FROM" ]; then
         echo "   NOTE: Ctrl+K Return did not open the channel the walk ran in again"
      fi
   fi
}

# How many times the cursor_open area opens a channel and presses k k at
# once, and then G k k k (the person saw both, task F56).
CHECK_OPEN_TIMES=10
CHECK_OPEN_G_TIMES=4

# Opens the quick switcher's most recent other channel (Ctrl+K Return) and,
# 40 ms after Return, presses keys $2... before the channel's first draw;
# $1 says what. Fails, and returns 1, when the title is neither $open_a nor
# $open_b after it (no key of the check's own goes there then), or when the
# cursor's bar is not on screen 1.5 s on: right after a channel opened, a k
# left the cursor on a row entirely above the view (task B182).
check_cursor_open_once() {
   open_what="$1"
   shift
   open_was=$(check_title)
   check_keys -M ctrl -k k -m ctrl || return 1
   check_switcher_must "$open_what"
   echo "-- $open_what"
   check_keys -k Return "$@" || return 1
   check_honeypot_title_moved "$open_was" || true
   sleep 1.5
   check_snap "$open_what"
   check_alive "$open_what" || return 1
   open_now=$(check_title)
   if [ "$open_now" != "$open_a" ] && [ "$open_now" != "$open_b" ]; then
      check_fail "'$open_what' opened neither of the two channels: the area stops"
      return 1
   fi
   open_bar=$(check_cursor_bar)
   if [ -z "$open_bar" ]; then
      check_fail "'$open_what': no cursor bar on screen"
   else
      echo "   cursor bar at rows $open_bar"
   fi
}

# VIMCORD_CHECK_AREAS=cursor_open (task B182): opens a channel and at once
# presses k k, $CHECK_OPEN_TIMES times, then G k k k, back and forth
# between the long channel and the one before it (both checked for a
# honeypot first), and the cursor's bar must be on screen after each.
check_cursor_open_steps() {
   echo "-- open a channel and press k k at once, $CHECK_OPEN_TIMES times (then G k k k $CHECK_OPEN_G_TIMES times): the cursor's bar stays on screen"
   if ! check_walk_open_long; then
      check_fail "cursor_open: no channel with many messages opened"
      return 1
   fi
   open_b=$(check_title)
   open_a=${CHECK_WALK_LONG_FROM:-}
   if [ -z "$open_a" ]; then
      # The long channel was open already: the switcher's most recent other
      # channel is the second one, once it is safe.
      check_step "Ctrl+K" -M ctrl -k k -m ctrl || return 1
      check_switcher_return "cursor_open: the other channel (Ctrl+K Return)" || return 1
      check_honeypot_title_moved "$open_b" || true
      open_a=$(check_title)
      if [ "$open_a" = "$open_b" ]; then
         check_fail "cursor_open: Ctrl+K Return opened no other channel"
         return 1
      fi
   fi
   # The long one is picked safe and the area's first was looked at when it
   # opened; this is the one open now.
   if open_why=$(check_honeypot_open); then
      check_fail "cursor_open: the channel open is not safe to press keys in: $open_why"
      return 1
   fi
   check_cursor_open_tries "" || return 1
   [ "${VIMCORD_CHECK_OPEN_ACCESSORY:-0}" = 1 ] || return 0
   # A plugin's line under every message (addMessageAccessory) makes each
   # row taller (F56 had none installed). It goes in through the debug
   # shell as the double_click area's does, under its name variable, so an
   # interrupted check removes it too.
   source='// @description vimcord-check: a line under every message.
phoenix.ui.addMessageAccessory({ render: () => "vimcord-check accessory line" });
'
   open_plugin=$CHECK_DOUBLE_CLICK_PLUGIN
   CHECK_DOUBLE_CLICK_PLUGIN=check-cursor-open-accessory
   echo "-- install a plugin that draws a line under every message"
   if printf '%s' "$source" | check_double_click_api PUT "/plugins/$CHECK_DOUBLE_CLICK_PLUGIN" \
      --data-binary @- >/dev/null; then
      CHECK_DOUBLE_CLICK_INSTALLED=1
      if check_double_click_api POST "/plugins/$CHECK_DOUBLE_CLICK_PLUGIN/enable" >/dev/null; then
         sleep 2
         check_cursor_open_tries "with accessory lines, " || true
      else
         check_fail "could not turn the accessory plugin on"
      fi
      check_double_click_uninstall
   else
      check_fail "could not install the accessory plugin through the debug shell"
   fi
   CHECK_DOUBLE_CLICK_PLUGIN=$open_plugin
}

# The opens of check_cursor_open_steps, each step named after $1:
# $CHECK_OPEN_TIMES with k k, then $CHECK_OPEN_G_TIMES with G k k k, as
# many into each channel.
check_cursor_open_tries() {
   open_n=1
   while [ "$open_n" -le "$CHECK_OPEN_TIMES" ]; do
      check_cursor_open_once "${1}open $open_n: Return k k" -s 40 -k k -s 40 -k k || return 1
      open_n=$((open_n + 1))
   done
   open_n=1
   while [ "$open_n" -le "$CHECK_OPEN_G_TIMES" ]; do
      check_cursor_open_once "${1}open $open_n: Return G k k k" -s 40 -M shift -k g -m shift -k k -k k -k k || return 1
      open_n=$((open_n + 1))
   done
}
