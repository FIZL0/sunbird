# shellcheck shell=sh
# Keeps vimcord-check out of a server's honeypot channel (task B106): a
# channel where any message sent gets the account banned or softbanned, as
# #do-not-type in one of the account's servers. Ctrl+K Return opened it as
# the most recent channel and the areas pressed keys there; they stay in
# NORMAL, but a step that slipped into INSERT would post. A channel counts
# as one when its name reads like do-not-type or honeypot, or its topic (the
# line Discord shows at the channel's top) says not to send or that senders
# are banned, or a bot's message among its newest 20 does (task C5: one had
# a plain name, no topic, and a bot's warning). Names and topics are never printed; the debug shell's log
# (SUNBIRD_LOG) has them, as it has every eval's answer.

# Names that mark a honeypot channel, for grep -Ei on the window title and,
# the same, in JavaScript on Discord's store.
CHECK_HONEYPOT_NAME='do-?(not|nt)-?(type|send|post|write|talk|chat|message)|no-?(typing|posting|messages)|honey-?pot|(bot|spam)-?trap'
# Topics that mark one, for JavaScript (case-insensitive).
CHECK_HONEYPOT_TOPIC="(do not|don.?t|never) (type|send|post|write|talk|chat|message)|honey ?pot|(soft|auto|insta)[- ]?ban|(will|get|gets|be) (soft)?banned|(bot|spam) trap"

# JavaScript: botWarns(messages) says whether a bot's message among them
# reads as CHECK_HONEYPOT_TOPIC, and warned(id) reads a channel's newest 20
# (a read) and resolves to "honeypot", "ok" or "unknown".
CHECK_HONEYPOT_JS='globalThis.botWarns = messages => {
   const re = new RegExp('"$(jq -cn --arg s "$CHECK_HONEYPOT_TOPIC" '$s')"', "i");
   return messages.some(m => m.author && m.author.bot &&
      re.test(JSON.stringify([m.content, m.embeds, m.components]).replace(/[*_~`]/g, "")));
};
globalThis.warned = async id => {
   try {
      const r = await phoenix.discord.get("/channels/" + id + "/messages?limit=20");
      const got = r.ok ? r.json() : null;
      return !Array.isArray(got) ? "unknown" : botWarns(got) ? "honeypot" : "ok";
   } catch (e) { return "unknown"; }
};
'

# Whether the open channel, named by the window title ("#name | server -
# Discord"), is a honeypot. Prints the reason and returns 0 when it is;
# returns 1 when it is not, or when the title names no server channel.
check_honeypot_open() {
   hp_title=$(check_title)
   case "$hp_title" in
      "#"*" | "*" - Discord") ;;
      *) return 1 ;;
   esac
   hp_name=${hp_title#\#}
   hp_name=${hp_name%% | *}
   if printf '%s' "$hp_name" | grep -Eqi "$CHECK_HONEYPOT_NAME"; then
      echo "its name reads like a channel where sending a message gets the account banned (do-not-type, honeypot)"
      return 0
   fi
   hp_guild=${hp_title#*" | "}
   hp_guild=${hp_guild%" - Discord"}
   hp_args=$(jq -cn --arg name "$hp_name" --arg guild "$hp_guild" '[$name, $guild]')
   # The topic from Discord's store, else from Discord's API (a read).
   hp_said=$(check_big_await "$CHECK_STORE_JS$CHECK_HONEYPOT_JS"'storeGuilds().then(async guilds => {
      const [name, guild] = '"$hp_args"';
      const re = new RegExp('"$(jq -cn --arg s "$CHECK_HONEYPOT_TOPIC" '$s')"', "i");
      let topic = null;
      let warns = "ok";
      for (const g of guilds) {
         if (g.name !== guild) continue;
         const rows = g.channels;
         const c = rows.find(r => r.name === name);
         if (!c) continue;
         topic = typeof c.topic === "string" ? c.topic : null;
         if (topic === null) {
            try {
               const r = await phoenix.discord.get("/channels/" + c.id);
               if (r.ok) topic = String(r.json().topic || "");
            } catch (e) {}
         }
         // A forum or a voice channel has no messages of its own to read.
         if (c.type === 0 || c.type === 5) warns = await warned(c.id);
         break;
      }
      globalThis.__vimcordBig = topic === null ? "unknown" : re.test(topic) ? "honeypot" : warns;
   }, e => { globalThis.__vimcordBig = "error " + e; }); 1' 30)
   case "$hp_said" in
      honeypot)
         echo "its topic or a bot's message there says not to send messages, or that senders are banned"
         return 0
         ;;
      ok) return 1 ;;
   esac
   # Unread, it may say not to send: leave it as a honeypot would be left.
   echo "its topic or messages could not be read (${hp_said:-no answer from the debug shell}), so it may say not to send messages there"
   return 0
}

# Picks a server text channel on the channel list that is no honeypot by
# name, topic or a bot's message (20 channels asked at most), from
# Discord's store: printable ASCII without spaces, found once among all the
# servers and not inside another's name (as check_walk_long_pick, so
# "#name" in the quick switcher finds it). Prints "ok", its name and its
# server's, or "none" (or what went wrong).
check_honeypot_pick() {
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
            if (c.type !== 0 && c.type !== 5) continue;
            seen[c.name] = (seen[c.name] || 0) + 1;
            names.push(String(c.name || "").toLowerCase());
            if (!c.listed || c.type !== 0 || !ascii(c.name) || !/^[ -~]+$/.test(g.name || "")) continue;
            if (bad.test(c.name) || badTopic.test(String(c.topic || ""))) continue;
            all.push({ id: c.id, name: c.name, guild: g.name });
         }
      }
      const inside = n => names.some(o => o !== n && o.includes(n));
      let ok;
      let asked = 0;
      for (const c of all) {
         if (asked >= 20) break;
         if (seen[c.name] !== 1 || inside(c.name.toLowerCase())) continue;
         asked++;
         if (await warned(c.id) === "ok") { ok = c; break; }
         await phoenix.sleep(250);
      }
      globalThis.__vimcordBig = ok ? "ok " + ok.name + " " + ok.guild : "none (" + all.length + " channels)";
   }, e => { globalThis.__vimcordBig = "error " + e; }); 1' 90
}

# Waits up to 5 s for the window title to differ from $1, the title before a
# move key (task B117): under load it changes well after the 1.5 s a step
# waits, and read before then it names the place before, so a honeypot
# would pass as safe. Returns 1 when it never changed.
check_honeypot_title_moved() {
   hp_tries=0
   while [ "$(check_title)" = "$1" ] && [ "$hp_tries" -lt 25 ]; do
      sleep 0.2
      hp_tries=$((hp_tries + 1))
   done
   [ "$(check_title)" != "$1" ]
}

# Run after a key that opens another place (J, K, Space `; task B109): when
# the place now open is a honeypot, says so and returns 0, so the caller
# presses no keys of its own there and moves on with its next move key.
# Returns 1 when it is safe.
check_honeypot_moved() {
   hp_why=$(check_honeypot_open) || return 1
   echo "   this channel is not safe to press keys in: $hp_why; moving on"
}

# Run right after check_open_channel: when the channel it opened is a
# honeypot, says why and opens another one with the quick switcher. Exits
# the check when it cannot leave it: no area may press keys there.
check_honeypot_leave() {
   hp_why=$(check_honeypot_open) || return 0
   echo "   the open channel is not safe to press keys in: $hp_why; opening another one"
   check_keys -k Escape || true
   picked=$(check_honeypot_pick)
   case "$picked" in
      "ok "*) ;;
      *)
         check_fail "the open channel is a honeypot and no other channel was found to open: ${picked:-no answer from the debug shell}"
         exit 1
         ;;
   esac
   picked=${picked#ok }
   hp_to=${picked%% *}
   hp_to_guild=${picked#* }
   # The name is typed only once the quick switcher shows: typed before,
   # it would land in the honeypot's message box.
   echo "-- Ctrl+K"
   hp_shot=$(check_shot)
   if ! check_keys -M ctrl -k k -m ctrl; then
      check_fail "wtype could not send Ctrl+K"
      exit 1
   fi
   if ! check_wait_switcher "$hp_shot"; then
      check_fail "the open channel is a honeypot and the quick switcher did not show in 5 s after Ctrl+K"
      exit 1
   fi
   check_step "open a channel that is no honeypot (#name, Return)" "#$hp_to" -s 3000 -k Return || exit 1
   # Under load the title can change a while after Return (task B105).
   tries=0
   while [ "$(check_title)" != "#$hp_to | $hp_to_guild - Discord" ] && [ "$tries" -lt 25 ]; do
      sleep 0.2
      tries=$((tries + 1))
   done
   if [ "$(check_title)" != "#$hp_to | $hp_to_guild - Discord" ]; then
      check_fail "the open channel is a honeypot and the quick switcher did not open another one"
      exit 1
   fi
   if hp_why=$(check_honeypot_open); then
      check_fail "the channel opened instead is a honeypot too: $hp_why"
      exit 1
   fi
   echo "   opened another channel, no honeypot"
   # A server's first open loads its channel list and members.
   sleep 5
}
