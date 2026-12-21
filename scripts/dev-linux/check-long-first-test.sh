# shellcheck shell=sh
# Offline test of VIMCORD_CHECK_LONG_FIRST (task T115), with no Discord:
# check_walk_long_first must leave the areas in the long channel, and end
# the check when none opens or the one opened is a honeypot; and the pick
# itself must pass over honeypots (needs node).
# Run: sh scripts/dev-linux/check-long-first-test.sh

REPO=$(cd "$(dirname "$0")/../.." && pwd)
# shellcheck source=check-lib.sh
. "$REPO/scripts/dev-linux/check-lib.sh"
# shellcheck source=check-honeypot.sh
. "$REPO/scripts/dev-linux/check-honeypot.sh"
# shellcheck source=check-cursor-walk.sh
. "$REPO/scripts/dev-linux/check-cursor-walk.sh"

TEST_FAILED=0

# The pick's own JavaScript, run by node on a stand-in Discord whose first
# long channels but the last are honeypots, by name, by topic and by a bot's
# message, or not on the account's channel list.
check_big_await() {
   node -e '
      const rows = [
         { k: "9:1", type: 0, name: "do-not-type", topic: "", position: 1 },
         { k: "9:2", type: 0, name: "lobby", topic: "Do not send messages here", position: 2 },
         { k: "9:3", type: 0, name: "nuker", position: 3 },
         { k: "9:4", type: 0, name: "hidden", position: 4 },
         { k: "9:5", type: 0, name: "tavern", topic: "Talk about anything", position: 5 },
      ];
      const settings = { guild_id: "9", flags: 16384, channel_overrides:
         ["1", "2", "3", "5"].map(channel_id => ({ channel_id, flags: 4096 })) };
      const warning = { author: { bot: true }, embeds: [{ title: "DO **NOT** SEND messages here" }] };
      const said = { author: {}, content: "do not send messages at night, please" };
      const messages = path => ({ ok: true, json: () =>
         Array(99).fill(said).concat(path.includes("/3/") ? warning : said) });
      globalThis.phoenix = {
         sleep: async () => {},
         stores: {
            sql: async query => /FROM guilds/.test(query) ? [{ k: "9", name: "Srv" }] :
               /FROM user_guild_settings/.test(query) ? [{ v: JSON.stringify(settings) }] : rows,
         },
         discord: {
            get: async path => messages(path),
         },
      };
      (0, eval)(process.argv[1]);
      setTimeout(() => console.log(globalThis.__vimcordBig), 200);
   ' "$1"
}
picked=$(check_walk_long_pick)
if [ "$picked" = "ok tavern Srv" ]; then
   echo "ok: the pick passes over honeypots"
else
   echo "FAIL: the pick passes over honeypots: got '$picked'" >&2
   TEST_FAILED=1
fi

picked=$(check_honeypot_pick)
if [ "$picked" = "ok tavern Srv" ]; then
   echo "ok: the pick to leave a honeypot passes over the others"
else
   echo "FAIL: the pick to leave a honeypot passes over the others: got '$picked'" >&2
   TEST_FAILED=1
fi
for open_case in "nuker 0" "hidden 1" "tavern 1"; do
   OPEN_NAME=${open_case% *}
   check_title() { echo "#$OPEN_NAME | Srv - Discord"; }
   check_honeypot_open >/dev/null
   if [ "$?" = "${open_case#* }" ]; then
      echo "ok: the open channel $OPEN_NAME is read right"
   else
      echo "FAIL: the open channel $OPEN_NAME is read wrong" >&2
      TEST_FAILED=1
   fi
done

# The opening itself is check-cursor-walk-test.sh's: here it works or not.
check_walk_open_long() {
   echo "opening, lose first: $CHECK_WALK_LOSE_FIRST"
   return "$OPEN_STATUS"
}
check_honeypot_open() {
   [ "$HONEYPOT" = 1 ] && echo "its name"
}

# test_first <what> <check_walk_open_long's status> <1 for a honeypot>
# <what the output must hold>
test_first() {
   OPEN_STATUS=$2
   HONEYPOT=$3
   CHECK_WALK_LOSE_FIRST=nothing
   CHECK_FAILED=0
   out=$(check_walk_long_first 2>&1; echo "areas run, lose first: $CHECK_WALK_LOSE_FIRST, failed: $CHECK_FAILED")
   if ! printf '%s\n' "$out" | grep -qF "$4" || ! printf '%s\n' "$out" | grep -qxF "opening, lose first: 0"; then
      echo "FAIL: $1: no '$4'" >&2
      printf '%s\n' "$out" | sed 's/^/   | /' >&2
      TEST_FAILED=1
      return
   fi
   # A failed opening ends the check: no area runs after it.
   if [ "$2$3" != 00 ] && printf '%s\n' "$out" | grep -q "areas run"; then
      echo "FAIL: $1: the areas still run" >&2
      TEST_FAILED=1
      return
   fi
   echo "ok: $1"
}

test_first "the long channel opens" 0 0 "areas run, lose first: nothing, failed: 0"
test_first "no long channel opens" 1 0 "no channel with many messages opened"
test_first "the long channel is a honeypot" 0 1 "not safe to press keys in: its name"

if [ "$TEST_FAILED" -ne 0 ]; then
   echo "check-long-first-test failed" >&2
   exit 1
fi
echo "check-long-first-test passed"
