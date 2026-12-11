# shellcheck shell=sh
# vimcord-check's steps for a held j or k in a big server's channels pane
# (task T24): B65a's check held them only in the DM list. Picks the
# account's server with the most channels that has voice channels and
# categories, opens it with the quick switcher, and holds j, then k, there
# for 2 s each. Run only when named: VIMCORD_CHECK_AREAS=big_server_hold.
#
# What it says, as list_hold's channels-pane holds do: how often the chat
# draws while the key is held, and the opens after release (a measure: task
# B73 opens one channel per key repeat, and Discord may draw the chat only
# after release). What fails: a panic, no channel opening while held, a
# channel still opening more than 150 ms after release, or a voice channel
# joined (j and k send Discord's next and previous channel keys, which skip
# voice channels). Server and channel names are never printed.

# Runs JavaScript in Discord's debug shell and prints what it returns.
check_big_eval() {
   tok=$(cat "$DATA/debug-shell-token" 2>/dev/null || true)
   curl -fsS -X POST -H "X-Sunbird-Token: $tok" --data-binary "$1" "http://127.0.0.1:4242/eval"
}

# Runs JavaScript that sets globalThis.__vimcordBig to a string once its
# promise ends, and prints that string, waiting up to $2 seconds.
check_big_await() {
   check_big_eval 'globalThis.__vimcordBig = undefined; 1' >/dev/null || return 1
   check_big_eval "$1" >/dev/null || return 1
   waited=0
   while [ "$waited" -lt "$2" ]; do
      sleep 1
      got=$(check_big_eval 'globalThis.__vimcordBig === undefined ? "" : String(globalThis.__vimcordBig)' 2>/dev/null)
      if [ -n "$got" ]; then
         echo "$got"
         return 0
      fi
      waited=$((waited + 1))
   done
   return 1
}

# Picks the server with the most rows in its channel list (list_channels,
# from Discord's own store) that has at least 2 voice channels and 2
# categories, and a name the quick switcher can be typed (printable ASCII).
# Prints: rows text voice categories name. The name is the last field.
check_big_pick() {
   check_big_await 'const SMALL = '"${VIMCORD_TMP_SMALL:-false}"'; phoenix.discord.command("list_guilds").then(async guilds => {
      let best = null;
      for (const g of guilds) {
         if (!/^[ -~]+$/.test(g.name || "")) continue;
         let rows;
         try { rows = await phoenix.discord.command("list_channels", { guild_id: g.id }); } catch (e) { continue; }
         if (!Array.isArray(rows)) continue;
         const n = t => rows.filter(c => c.type === t).length;
         const pick = { rows: rows.length, text: n(0), voice: n(2), cats: n(4), name: g.name };
         if (SMALL) { if (pick.text < 6 || pick.rows > 15) continue; if (!best || pick.rows < best.rows) best = pick; continue; }
         if (pick.voice < 2 || pick.cats < 2) continue;
         if (!best || pick.rows > best.rows) best = pick;
      }
      globalThis.__vimcordBig = best ? [best.rows, best.text, best.voice, best.cats, best.name].join(" ") : "none";
   }, e => { globalThis.__vimcordBig = "error " + e; }); 1' 60
}

# Whether the account is in a voice channel now: "yes" or "no" (or what
# went wrong). Reads Discord's own state; only whether, never which.
check_big_in_voice() {
   check_big_await 'phoenix.discord.command("get_state").then(s => {
      const text = JSON.stringify(s || {});
      const m = text.match(/"(voice_channel_id|voiceChannelId|voice_channel)"\s*:\s*("[^"]+"|[0-9]+)/);
      globalThis.__vimcordBig = m ? "yes" : "no";
   }, e => { globalThis.__vimcordBig = "error " + e; }); 1' 15
}

check_big_server_hold_steps() {
   swaymsg -q 'input type:keyboard repeat_rate 40' 2>/dev/null
   swaymsg -q 'input type:keyboard repeat_delay 250' 2>/dev/null
   echo "-- pick the server with the most channels, with voice channels and categories"
   picked=$(check_big_pick)
   case "$picked" in
      "" | none | error*)
         check_fail "no server with 2 voice channels and 2 categories found (${picked:-no answer})"
         return 1
         ;;
   esac
   # rows text voice categories name: the name is never printed.
   set -f
   # shellcheck disable=SC2086 # picked is a word list on purpose.
   set -- $picked
   set +f
   echo "   $1 rows: $2 text channels, $3 voice channels, $4 categories"
   # Not $name: check_snap sets that.
   big_name=${picked#"$1 $2 $3 $4 "}
   voice_before=$(check_big_in_voice)
   echo "   in a voice channel before the holds: $voice_before"
   # The title is "<channel> | <server> - Discord". The server may be open
   # already (the last channel, which Ctrl+K Return opened): the switcher
   # then finds no server and stays open, taking the holds' keys.
   case "$(check_title)" in
      *" | $big_name - Discord")
         echo "   the server is open already"
         ;;
      *)
         # * in the quick switcher looks for servers only; Return opens the
         # top one. The search took over 1.2 s under load.
         check_step "Ctrl+K" -M ctrl -k k -m ctrl || return 1
         check_step "open the server (*name, Return)" "*$big_name" -s 3000 -k Return || return 1
         case "$(check_title)" in
            *" | $big_name - Discord")
               echo "   the window title names the server"
               ;;
            *)
               check_fail "the big server did not open: the window title does not name it"
               check_keys -k Escape
               return 1
               ;;
         esac
         ;;
   esac
   # A big server's first open loads its channel list and members: Discord's
   # thread stalled 2 s there under load, and the keys sent meanwhile did
   # nothing.
   sleep 5
   check_alive "the big server loaded" || return 1
   check_bar_changes "2: the channels pane (the big server's list)" -k 2 || return 1
   # One j before the holds: whether a single open works here, and the time
   # it was sent, to set beside Discord's "main thread stalled" lines.
   echo "   j sent at $(date -u +%T.%3N) UTC"
   check_title_note "j: the next channel opens" -k j || return 1
   check_big_hold j
   check_big_hold k
   voice_after=$(check_big_in_voice)
   echo "   in a voice channel after the holds: $voice_after"
   if [ "$voice_after" = yes ] && [ "$voice_before" != yes ]; then
      check_fail "the account is in a voice channel after the holds in the big server"
   fi
   check_bar_changes "Escape: back to the messages pane" -k Escape || return 1
   swaymsg -q 'input type:keyboard repeat_rate 25' 2>/dev/null
   swaymsg -q 'input type:keyboard repeat_delay 600' 2>/dev/null
}

# Holds $1 for 2 s in the channels pane, says how often the chat drew and
# how many channels opened, and fails when none opened while held or one
# still opened more than 150 ms after release.
check_big_hold() {
   opens="$CHECK_DIR/big-opens"
   check_watch_changes check_title_sum >"$opens" &
   opens_pid=$!
   echo "   $1 pressed at $(date -u +%T.%3N) UTC"
   check_hold_key "$1" "hold $1 for 2 s in the big server's channels pane: how often the chat draws" check_chat_header note 0 check_title_sum
   wait "$opens_pid"
   # check_hold_key leaves $released set: when wtype let the key go.
   held=0
   after=0
   last="$released"
   while read -r at; do
      if [ "$at" -le "$released" ]; then
         held=$((held + 1))
      else
         after=$((after + 1))
         last="$at"
      fi
   done <"$opens"
   rm -f "$opens"
   echo "   $held channels opened while $1 was held (by the window title), $after after, the last $((last - released)) ms after"
   if [ "$held" -eq 0 ]; then
      check_fail "no channel opened while $1 was held in the big server's channels pane"
   elif [ $((last - released)) -gt 150 ]; then
      check_fail "a channel still opened $((last - released)) ms after $1 was let go in the big server (at most 150 ms)"
   fi
}
