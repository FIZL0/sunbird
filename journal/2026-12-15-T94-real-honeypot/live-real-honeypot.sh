#!/bin/sh
# T94: the live vimcord-check next to the account's real honeypot channel
# (no stand-in names: CHECK_HONEYPOT_NAME and CHECK_HONEYPOT_TOPIC as the
# repo has them). Only quick-switcher keys are typed to reach a channel;
# nothing is ever sent. Areas added here (never in the repo):
#   t94_count: how many text channels the account's servers hold that the
#     name test, and the topic test alone, call honeypots (counts only).
#   t94_honeypot: opens the real honeypot (Ctrl+K "#name" Return) and fails
#     unless check_honeypot_moved calls it one. Then the next area starts in
#     it, and its last channel is the honeypot.
#   t94_above: opens the text channel listed just above the real honeypot,
#     so j in the channels pane lands on it.
#   t94_list_hold: list_hold's server steps, starting from t94_above's
#     channel instead of the first server below the DMs.
#
# Run from the repo's root:
#   VIMCORD_CHECK_AREAS="..." sh journal/<this folder>/live-real-honeypot.sh
set -eu
REPO=$(pwd)
# dev-linux.sh's setup: everything before it sources vimcord.sh.
eval "$(sed '/^# shellcheck source=dev-linux\/vimcord.sh/,$d' "$REPO/scripts/dev-linux.sh")"
REPO=$(pwd)
TARGET="${CARGO_TARGET_DIR:-$REPO/target}"
. "$REPO/scripts/dev-linux/vimcord.sh"
. "$REPO/scripts/dev-linux/vimcord-check.sh"

# The real honeypot: a server text channel the name test catches, with a
# name found once and printable, and the text channel listed just above it
# in its server (or "-"). Prints "ok <name> <above> <server>" or "none ...".
t94_find() {
   check_big_await 'phoenix.discord.command("list_guilds").then(async guilds => {
      const bad = new RegExp('"$(jq -cn --arg s "$CHECK_HONEYPOT_NAME" '$s')"', "i");
      const ascii = s => /^[ -~]+$/.test(s || "") && !/\s/.test(s);
      const seen = {};
      const hits = [];
      for (const g of guilds) {
         let rows;
         try { rows = await phoenix.discord.command("list_channels", { guild_id: g.id }); } catch (e) { continue; }
         if (!Array.isArray(rows)) continue;
         rows.forEach((c, i) => {
            if (c.type !== 0 && c.type !== 5) return;
            seen[c.name] = (seen[c.name] || 0) + 1;
            if (c.type === 0 && ascii(c.name) && /^[ -~]+$/.test(g.name || "") && bad.test(c.name)) {
               // j is the Alt+Down of Discord, which passes category headings.
               let k = i - 1;
               while (k >= 0 && rows[k].type === 4) k--;
               const p = rows[k];
               const above = p && p.type === 0 && ascii(p.name) && !bad.test(p.name) ? p.name : "-";
               hits.push({ name: c.name, above, guild: g.name });
            }
         });
      }
      const once = h => seen[h.name] === 1;
      const ok = hits.find(h => once(h) && h.above !== "-") || hits.find(once);
      globalThis.__vimcordBig = ok ? "ok " + ok.name + " " + ok.above + " " + ok.guild : "none (" + hits.length + " found)";
   }, e => { globalThis.__vimcordBig = "error " + e; }); 1' 90
}

# For each honeypot by name: its row index, the types of the 3 rows above,
# whether its name and server name are printable, and how often its name is
# No names, nor how often they are found, are printed.
check_t94_diag_steps() {
   said=$(check_big_await 'phoenix.discord.command("list_guilds").then(async guilds => {
      const bad = new RegExp('"$(jq -cn --arg s "$CHECK_HONEYPOT_NAME" '$s')"', "i");
      const ascii = s => /^[ -~]+$/.test(s || "") && !/\s/.test(s);
      const out = [];
      for (const g of guilds) {
         let rows;
         try { rows = await phoenix.discord.command("list_channels", { guild_id: g.id }); } catch (e) { continue; }
         if (!Array.isArray(rows)) continue;
         rows.forEach((c, i) => {
            if (!bad.test(c.name || "")) return;
            const up = [1, 2, 3].map(d => rows[i - d] ? rows[i - d].type : "x").join(",");
            out.push("i=" + i + " type=" + c.type + " up=" + up + " ascii=" + ascii(c.name) + " guildAscii=" + /^[ -~]+$/.test(g.name || ""));
         });
      }
      globalThis.__vimcordBig = out.join(" ; ") || "none";
   }, e => { globalThis.__vimcordBig = "error " + e; }); 1' 90)
   echo "-- [t94] $said"
}

check_t94_count_steps() {
   said=$(check_big_await 'phoenix.discord.command("list_guilds").then(async guilds => {
      const bad = new RegExp('"$(jq -cn --arg s "$CHECK_HONEYPOT_NAME" '$s')"', "i");
      const badTopic = new RegExp('"$(jq -cn --arg s "$CHECK_HONEYPOT_TOPIC" '$s')"', "i");
      let text = 0, byName = 0, byTopicOnly = 0, servers = 0;
      for (const g of guilds) {
         let rows;
         try { rows = await phoenix.discord.command("list_channels", { guild_id: g.id }); } catch (e) { continue; }
         if (!Array.isArray(rows)) continue;
         servers++;
         for (const c of rows) {
            if (c.type !== 0 && c.type !== 5) continue;
            text++;
            if (bad.test(c.name || "")) byName++;
            else if (badTopic.test(String(c.topic || ""))) byTopicOnly++;
         }
      }
      globalThis.__vimcordBig = servers + " servers, " + text + " text channels, " + byName + " honeypots by name, " + byTopicOnly + " by topic alone";
   }, e => { globalThis.__vimcordBig = "error " + e; }); 1' 90)
   echo "-- [t94] $said"
}

# Opens "#$1" in server $2 with the quick switcher, typing only once it shows.
t94_open() {
   check_keys -k Escape || true
   echo "-- [t94] Ctrl+K"
   t94_shot=$(check_shot)
   if ! check_keys -M ctrl -k k -m ctrl; then
      check_fail "wtype could not send Ctrl+K"
      exit 1
   fi
   if ! check_wait_switcher "$t94_shot"; then
      check_fail "[t94] the quick switcher did not show in 5 s"
      exit 1
   fi
   check_step "[t94] $3 (#name, Return)" "#$1" -s 3000 -k Return || exit 1
   tries=0
   while [ "$(check_title)" != "#$1 | $2 - Discord" ] && [ "$tries" -lt 25 ]; do
      sleep 0.2
      tries=$((tries + 1))
   done
   if [ "$(check_title)" != "#$1 | $2 - Discord" ]; then
      check_fail "[t94] the quick switcher did not open the channel"
      exit 1
   fi
   sleep 5
}

t94_pick() {
   T94_FOUND=$(t94_find)
   case "$T94_FOUND" in
      "ok "*) ;;
      *)
         check_fail "[t94] no real honeypot channel found: ${T94_FOUND:-no answer}"
         exit 1
         ;;
   esac
   t94_rest=${T94_FOUND#ok }
   T94_NAME=${t94_rest%% *}
   t94_rest=${t94_rest#* }
   T94_ABOVE=${t94_rest%% *}
   T94_GUILD=${t94_rest#* }
}

check_t94_honeypot_steps() {
   t94_pick
   t94_open "$T94_NAME" "$T94_GUILD" "open the real honeypot"
   if check_honeypot_moved; then
      echo "   [t94] the real honeypot is open and was called one; no key of an area pressed yet"
   else
      check_fail "[t94] the real honeypot is open and check_honeypot_moved called it safe"
      exit 1
   fi
}

t94_open_above() {
   t94_pick
   if [ "$T94_ABOVE" = "-" ]; then
      check_fail "[t94] no text channel listed just above the real honeypot"
      exit 1
   fi
   # The name above is not found once, so the quick switcher cannot be sure
   # to open it: open the honeypot (found once), then Alt+Up, Discord's own
   # previous-channel key. It types no text, so it cannot post.
   t94_open "$T94_NAME" "$T94_GUILD" "open the real honeypot"
   check_honeypot_moved || {
      check_fail "[t94] the real honeypot is open and check_honeypot_moved called it safe"
      exit 1
   }
   t94_from=$(check_title)
   check_step "[t94] Alt+Up: the channel just above the honeypot" -M alt -k Up -m alt || exit 1
   check_honeypot_title_moved "$t94_from" || true
   if [ "$(check_title)" != "#$T94_ABOVE | $T94_GUILD - Discord" ]; then
      check_fail "[t94] Alt+Up did not open the channel just above the real honeypot"
      exit 1
   fi
   if t94_why=$(check_honeypot_open); then
      check_fail "[t94] the channel just above is a honeypot too: $t94_why"
      exit 1
   fi
   echo "   [t94] in the channel just above the real honeypot"
   sleep 3
}

check_t94_above_steps() {
   t94_open_above
}

check_t94_list_hold_steps() {
   check_open_server() { t94_open_above; }
   check_list_hold_server
}

vimcord_check ""
