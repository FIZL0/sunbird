# shellcheck shell=sh
# Offline test of big_server_hold's pick (task B167), with no Discord: the
# pick's own JavaScript, run by node on a stand-in store. "#name" Return in
# the quick switcher must find the picked channel, so its name may be in no
# other server, nor inside another channel's name; and a server whose voice
# state Discord does not let the account read (a 403) is passed over.
# Run: sh scripts/dev-linux/check-big-pick-test.sh
# CHECK_REPO=<checkout> tests that checkout's scripts instead.

REPO=${CHECK_REPO:-$(cd "$(dirname "$0")/../.." && pwd)}
# shellcheck source=check-lib.sh
. "$REPO/scripts/dev-linux/check-lib.sh"
# shellcheck source=check-honeypot.sh
. "$REPO/scripts/dev-linux/check-honeypot.sh"
# shellcheck source=check-big-server-hold.sh
. "$REPO/scripts/dev-linux/check-big-server-hold.sh"

TEST_FAILED=0

# In Big, #general is also in Small, #lobby is inside Small's #the-lobby,
# and #Rules is Small's announcement channel #rules but for its case; each
# is above a voice channel, and so is #atrium, found once. Mid is smaller
# and its #garden is found once. VOICE is what the voice state read answers
# for each server's id: a status, or "throw".
check_big_await() {
   VOICE=$VOICE node -e '
      const rows = [];
      let id = 100;
      const add = (guild, type, name, parent) => {
         id++;
         rows.push({ k: guild + ":" + id, type, name, position: id, parent: parent || null, topic: "" });
         return String(id);
      };
      // Each text channel in a category of its own, a voice channel below it.
      const server = (guild, names) => names.forEach((name, i) => {
         const head = add(guild, 4, "Category " + i);
         add(guild, 0, name, head);
         if (i + 1 < names.length) add(guild, 2, "Voice " + i, head);
      });
      server("3", ["garden", "harbor", "meadow"]);
      server("1", ["general", "lobby", "Rules", "atrium", "plans"]);
      add("2", 0, "general");
      add("2", 0, "the-lobby");
      add("2", 5, "rules");
      const voice = JSON.parse(process.env.VOICE);
      globalThis.phoenix = {
         sleep: async () => {},
         stores: {
            sql: async query => /FROM guilds/.test(query) ?
               [{ k: "3", name: "Mid Town" }, { k: "1", name: "Big" }, { k: "2", name: "Small" }] :
               /FROM user_guild_settings/.test(query) ? [] : rows,
         },
         discord: {
            get: async path => {
               const status = voice[path.match(/^\/guilds\/(\d+)\/voice-states\/@me$/)[1]];
               if (status === "throw") throw new Error("no answer");
               return { ok: status === 200, status, json: () => ({}) };
            },
         },
      };
      (0, eval)(process.argv[1]);
      setTimeout(() => console.log(globalThis.__vimcordBig), 200);
   ' "$1"
}

# test_pick <what> <each server's voice state answer> <the pick>
test_pick() {
   VOICE=$2
   picked=$(check_big_pick)
   if [ "$picked" = "$3" ]; then
      echo "ok: $1"
   else
      echo "FAIL: $1: got '$picked', not '$3'" >&2
      TEST_FAILED=1
   fi
}

BIG="14 5 4 5 1 1 atrium plans Big"
MID="8 3 2 3 1 1 garden harbor Mid Town"
test_pick "the biggest server's channel whose name is in no other" '{"1": 404, "3": 404}' "$BIG"
test_pick "a server where the account is in a voice channel" '{"1": 200, "3": 404}' "$BIG"
test_pick "a 403 on the voice state: the next server" '{"1": 403, "3": 404}' "$MID"
test_pick "no answer on the voice state: the next server" '{"1": "throw", "3": 404}' "$MID"
test_pick "no server's voice state can be read" '{"1": 403, "3": 403}' "none (voice state unknown in 2 servers)"

# The area stops on that last one before any key.
CHECK_FAILED=0
keys=$(
   check_keys() { echo "key: $*"; }
   check_title() { echo "Friends - Discord"; }
   check_big_server_hold_run 2>&1
   echo "status $?"
)
case "$keys" in
   *"key: "* | *"status 0"*)
      echo "FAIL: the area goes on with no server picked" >&2
      TEST_FAILED=1
      ;;
   *) echo "ok: the area stops before any key with no server picked" ;;
esac

if [ "$TEST_FAILED" -ne 0 ]; then
   echo "check-big-pick-test failed" >&2
   exit 1
fi
echo "check-big-pick-test passed"
