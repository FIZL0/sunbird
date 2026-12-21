# shellcheck shell=sh
# vimcord-check's steps for j and k in a big server's channels pane (task
# T24): B65a's check held them only in the DM list. Picks the account's
# server with the most channels that has voice channels and categories,
# opens the text channel just above its first voice channels with the quick
# switcher, and there sends one j, which should open the next text channel
# past the voice channels (and any category) between, then holds j, then k,
# for 2 s each. Run only when named: VIMCORD_CHECK_AREAS=big_server_hold.
#
# The holds are a measure, as list_hold's channels-pane holds are (task
# B73: one open per key repeat; Discord may draw the chat only after the key
# is let go): how often the chat draws while held, how many times the window
# title changed while held and after, and how far the open channel moved
# (screenshots). Where the single j landed is said, never failed. What
# fails: a panic, no channel opening in a hold, or the account in a voice channel
# after (j and k send Discord's next and previous channel keys, which skip
# voice channels). Server and channel names are typed into the switcher and
# compared with the window title, never printed; the debug shell's log
# (SUNBIRD_LOG) has them, as it has every eval's answer.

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

# Picks, from Discord's own cache (CHECK_STORE_JS, in the order the list
# shows them), the server with the most rows that has 2 voice
# channels and 2 categories, a name the switcher can be typed (printable
# ASCII), and a text channel just above voice channels with a text channel
# after them. The first one's name is typed into the switcher, so it is found
# once among all the servers and not inside another channel's name (as
# check_honeypot_pick, task B167); the next one's is only compared with the
# window title, so once in its server is enough. A server where Discord does
# not say whether the account is in a voice channel (a 403) is passed over:
# the area could not tell at its end. Prints: rows text voice categories,
# the voice channels and categories between the two text channels, the first
# text channel, the next one, and the server's name last; or "none" and why.
check_big_pick() {
   check_big_await "$CHECK_STORE_JS"'storeGuilds().then(async guilds => {
      const ascii = s => /^[ -~]+$/.test(s || "") && !/\s/.test(s);
      const bad = new RegExp('"$(jq -cn --arg s "$CHECK_HONEYPOT_NAME" '$s')"', "i");
      const badTopic = new RegExp('"$(jq -cn --arg s "$CHECK_HONEYPOT_TOPIC" '$s')"', "i");
      const honeypot = c => bad.test(c.name || "") || badTopic.test(String(c.topic || ""));
      const seen = {};
      for (const g of guilds) {
         for (const c of g.channels) {
            // # in the switcher finds announcement channels (5) too.
            if (c.type !== 0 && c.type !== 5) continue;
            const name = String(c.name || "").toLowerCase();
            seen[name] = (seen[name] || 0) + 1;
         }
      }
      const names = Object.keys(seen);
      const unique = name => {
         const n = name.toLowerCase();
         return seen[n] === 1 && !names.some(o => o !== n && o.includes(n));
      };
      const found = [];
      for (const g of guilds) {
         if (!/^[ -~]+$/.test(g.name || "")) continue;
         const rows = g.channels.filter(c => c.listed);
         const n = t => rows.filter(c => c.type === t).length;
         if (n(2) < 2 || n(4) < 2) continue;
         const once = name => rows.filter(c => c.type === 0 && c.name === name).length === 1;
         for (let i = 0; i + 1 < rows.length; i++) {
            if (rows[i].type !== 0 || rows[i + 1].type !== 2) continue;
            let j = i + 1;
            while (j < rows.length && (rows[j].type === 2 || rows[j].type === 4)) j++;
            if (j >= rows.length || rows[j].type !== 0) continue;
            if (!ascii(rows[i].name) || !ascii(rows[j].name) || !once(rows[j].name)) continue;
            // Never a honeypot to start in or to land on (task B110).
            if (honeypot(rows[i]) || honeypot(rows[j])) continue;
            if (!unique(rows[i].name)) continue;
            const between = rows.slice(i + 1, j);
            found.push({ id: g.id, rows: rows.length, text: n(0), voice: n(2), cats: n(4),
               crossVoice: between.filter(c => c.type === 2).length,
               crossCats: between.filter(c => c.type === 4).length,
               from: rows[i].name, to: rows[j].name, name: g.name });
            break;
         }
      }
      found.sort((a, b) => b.rows - a.rows);
      let best = null;
      for (const f of found) {
         // The read check_big_in_voice makes: 200 in a voice channel, 404 not.
         try {
            const r = await phoenix.discord.get("/guilds/" + f.id + "/voice-states/@me");
            if (r.ok || r.status === 404) { best = f; break; }
         } catch (e) {}
         await phoenix.sleep(250);
      }
      globalThis.__vimcordBig = best ? [best.rows, best.text, best.voice, best.cats, best.crossVoice, best.crossCats, best.from, best.to, best.name].join(" ") :
         found.length ? "none (voice state unknown in " + found.length + " servers)" : "none";
   }).catch(e => { globalThis.__vimcordBig = "error " + e; }); 1' 90
}

# Whether the account is in a voice channel of server $1 now: "yes" or "no"
# (or what went wrong). Asks Discord's API for its own voice state there (a
# read), which is a 404 when it has none; only whether, never which channel.
check_big_in_voice() {
   big_args=$(jq -cn --arg name "$1" '$name')
   check_big_await "$CHECK_STORE_JS"'storeGuilds().then(async guilds => {
      const guild = guilds.find(g => g.name === '"$big_args"');
      const r = guild && await phoenix.discord.get("/guilds/" + guild.id + "/voice-states/@me");
      globalThis.__vimcordBig = !guild ? "error: no such server" : r.ok ? "yes" : r.status === 404 ? "no" : "error: status " + r.status;
   }).catch(e => { globalThis.__vimcordBig = "error " + e; }); 1' 15
}

# Keys repeat as Omarchy sets them (40 a second after 250 ms), as in
# list_hold; the headless sway's own repeat is put back however the steps end.
check_big_server_hold_steps() {
   rate=$(swaymsg -t get_inputs 2>/dev/null | jq -r '[.[] | select(.type == "keyboard") | .repeat_rate // empty][0] // 25')
   delay=$(swaymsg -t get_inputs 2>/dev/null | jq -r '[.[] | select(.type == "keyboard") | .repeat_delay // empty][0] // 600')
   swaymsg -q 'input type:keyboard repeat_rate 40' 2>/dev/null
   swaymsg -q 'input type:keyboard repeat_delay 250' 2>/dev/null
   check_big_server_hold_run
   status=$?
   swaymsg -q "input type:keyboard repeat_rate $rate" 2>/dev/null
   swaymsg -q "input type:keyboard repeat_delay $delay" 2>/dev/null
   return "$status"
}

check_big_server_hold_run() {
   echo "-- pick the server with the most channels, with voice channels and categories"
   picked=$(check_big_pick)
   case "$picked" in
      "" | none* | error*)
         check_fail "no server with 2 voice channels, 2 categories and a text channel above voice channels, named as no other channel, found (${picked:-no answer})"
         return 1
         ;;
   esac
   set -f
   # shellcheck disable=SC2086 # picked is a word list on purpose.
   set -- $picked
   set +f
   echo "   $1 rows: $2 text channels, $3 voice channels, $4 categories"
   echo "   starts on a text channel with $5 voice channels and $6 categories below it before the next text channel"
   big_from="$7"
   big_to="$8"
   # Not $name: check_snap sets that.
   big_name=${picked#"$1 $2 $3 $4 $5 $6 $7 $8 "}
   voice_before=$(check_big_in_voice "$big_name")
   echo "   in a voice channel before: $voice_before"
   # The title is "#<channel> | <server> - Discord". The channel may be
   # open already: the switcher then finds it all the same.
   if [ "$(check_title)" = "#$big_from | $big_name - Discord" ]; then
      echo "   the first text channel is open already"
   else
      check_step "Ctrl+K" -M ctrl -k k -m ctrl || return 1
      # Ends the check when the switcher is not open.
      check_switcher_open_channel "open the text channel above the voice channels" "$big_from"
      if [ "$(check_title)" != "#$big_from | $big_name - Discord" ]; then
         check_fail "the text channel above the voice channels did not open: the window title does not name it"
         check_keys -k Escape
         return 1
      fi
      echo "   the window title names it"
   fi
   # A big server's first open loads its channel list and members: Discord's
   # thread stalled 2 s and more there under load, and keys sent meanwhile
   # did nothing.
   sleep 5
   check_alive "the big server loaded" || return 1
   # check_big_pick leaves honeypots out by name and topic; one it could
   # not tell (task B110) is left before any key of this area.
   if check_honeypot_moved; then
      check_honeypot_leave
      check_fail "the big server's text channel above the voice channels is a honeypot: no key pressed there"
      return 1
   fi
   check_bar_changes "2: the channels pane (the big server's list)" -k 2 || return 1
   echo "   j sent at $(date -u +%T.%3N) UTC"
   check_step "j: past the voice channels to the next text channel" -k j || return 1
   # Under load the open can come late: wait up to 5 s more for it.
   waited=0
   while [ "$(check_title)" != "#$big_to | $big_name - Discord" ] && [ "$waited" -lt 10 ]; do
      sleep 0.5
      waited=$((waited + 1))
   done
   # Only said: in task T24's run Discord opened the server's guide at the
   # top of the list instead, and the rows below were out of view, so a
   # wrap could not be told from channels the store lists but the account
   # cannot see.
   case "$(check_title)" in
      "#$big_to | $big_name - Discord")
         echo "   the next text channel opened ($5 voice channels and $6 categories skipped)"
         ;;
      "#$big_from | $big_name - Discord")
         echo "   NOTE: j left the text channel above the voice channels open"
         ;;
      *" | $big_name - Discord")
         echo "   NOTE: j opened another of the server's channels, not the next text channel in the store's order"
         ;;
      *)
         echo "   NOTE: j opened a page with no channel in the title (the server's guide?), not the next text channel"
         ;;
   esac
   # The holds open channel after channel: one may be a honeypot (task
   # B110). Only the next hold is pressed after one, and
   # check_honeypot_leave runs before Escape. Under load the title changes
   # late (task B118): each look first waits up to 5 s for the title to
   # differ from the one before the hold, else it reads the place before.
   check_honeypot_moved || true
   hold_from=$(check_title)
   check_big_hold j
   check_honeypot_title_moved "$hold_from" || true
   check_honeypot_moved || true
   hold_from=$(check_title)
   check_big_hold k
   check_honeypot_title_moved "$hold_from" || true
   voice_after=$(check_big_in_voice "$big_name")
   echo "   in a voice channel after the holds: $voice_after"
   if [ "$voice_after" = yes ] && [ "$voice_before" != yes ]; then
      check_fail "the account is in a voice channel after j and k in the big server"
   elif [ "$voice_after" != yes ] && [ "$voice_after" != no ]; then
      check_fail "cannot tell whether the account is in a voice channel (${voice_after:-no answer})"
   fi
   if check_honeypot_moved; then
      # Its Escape goes back to the messages pane, and the quick switcher
      # opens another channel.
      check_honeypot_leave
   else
      check_bar_changes "Escape: back to the messages pane" -k Escape || return 1
   fi
}

# Holds $1 for 2 s in the channels pane and says how often the chat drew and
# how often the window title changed, while held and after. The title
# follows the channel Discord draws, so it counts draws, not opens: B73's
# live check saw it change about 280 ms after release, Discord drawing the
# last open, so changes after release are only said. Fails when the title
# never changed, in the hold or the second after it: nothing opened.
check_big_hold() {
   opens="$CHECK_DIR/big-opens"
   log_before=$(wc -l <"$LOG")
   check_watch_changes check_title_sum >"$opens" &
   opens_pid=$!
   echo "   $1 pressed at $(date -u +%T.%3N) UTC"
   check_hold_key "$1" "hold $1 for 2 s in the big server's channels pane: how often the chat draws" check_chat_header note 0 check_title_sum
   wait "$opens_pid"
   # check_hold_key leaves $released set: when wtype let the key go.
   held=0
   after=0
   last="$released"
   first_after=""
   while read -r at; do
      if [ "$at" -le "$released" ]; then
         held=$((held + 1))
      else
         after=$((after + 1))
         last="$at"
         [ -z "$first_after" ] && first_after="$at"
      fi
   done <"$opens"
   rm -f "$opens"
   echo "   the window title changed $held times while $1 was held, $after after, the last $((last - released)) ms after"
   if [ "$held" -eq 0 ] && { [ -z "$first_after" ] || [ $((first_after - released)) -gt 1000 ]; }; then
      check_fail "no channel opened while $1 was held in the big server's channels pane"
   fi
   check_big_moved "$1" $((held + after))
}

# After check_big_hold: the rows the open channel moved in the hold of $1
# ($2: the window title's changes, while held and after, each naming the
# next channel) beside the opens vimcord sent, from its log line per open
# (task B86). Before B86 vimcord sent one per key repeat (71 in a 2 s hold)
# and the title changed once. The order of CHECK_STORE_JS is not the
# order Alt+Down follows, so rows are counted by the title, not by place in
# that list; a channel Discord opens without drawing is not counted. Fails
# when vimcord sent 4 opens or more and the channel moved fewer rows than
# half of them.
check_big_moved() {
   sent=$(tail -n "+$((log_before + 1))" "$LOG" | grep -a -c '\[vimcord\] channel open sent')
   echo "   the open channel moved $2 rows (title changes); vimcord sent $sent opens"
   if [ "$sent" -ge 4 ] && [ $(($2 * 2)) -lt "$sent" ]; then
      check_fail "hold $1: the open channel moved $2 rows for $sent opens sent"
   fi
}
