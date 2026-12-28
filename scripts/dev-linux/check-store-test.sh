# shellcheck shell=sh
# Offline test of storeGuilds (check-lib.sh, task T148), with no Discord: its
# own SQL and JavaScript, run by node on a small database in the shape of
# Discord's cache. It must list the channels the account can see, with
# permission overwrites of their own or without, and none it cannot.
# Needs node 22.13 or later (node:sqlite).
# Run: sh scripts/dev-linux/check-store-test.sh
# CHECK_REPO=<checkout> tests that checkout's scripts instead.

REPO=${CHECK_REPO:-$(cd "$(dirname "$0")/../.." && pwd)}
# shellcheck source=check-lib.sh
. "$REPO/scripts/dev-linux/check-lib.sh"

got=$(node --no-warnings -e '
   const { DatabaseSync } = require("node:sqlite");
   const db = new DatabaseSync(":memory:");
   for (const t of ["guilds", "channels", "channel_access", "channel_topics", "user_guild_settings"])
      db.exec("CREATE TABLE " + t + " (k TEXT PRIMARY KEY, v BLOB)");
   const put = (t, k, v) =>
      db.prepare("INSERT INTO " + t + " VALUES (?, ?)").run(k, Buffer.from(JSON.stringify(v)));
   const guild = "00001125899906842624";
   put("guilds", guild, { properties: { name: "Srv" } });
   put("channel_access", guild + ".inputs", [1, true, 2]);
   const VIEW = 1 << 10;
   const SEND = 1 << 11;
   // A channel: its id, type, name, category, permissions, and whether it
   // has permission overwrites of its own.
   const add = (id, type, name, parent, permissions, own) => {
      const k = guild + ":" + String(id).padStart(20, "0");
      put("channels", k, { id: String(id), type, name, position: id, parent_id: parent && String(parent) });
      put("channel_access", k, [7, permissions, null, 0, own]);
   };
   add(101, 0, "plain", null, VIEW | SEND, false);
   add(102, 0, "own", null, VIEW, true);
   add(103, 0, "hidden", null, SEND, true);
   add(104, 0, "hidden-too", null, 0, false);
   add(110, 4, "Open", null, VIEW, false);
   add(111, 0, "inside", 110, VIEW, false);
   add(120, 4, "Closed", null, 0, true);
   add(121, 0, "let-in", 120, VIEW, true);
   add(130, 4, "Shut", null, 0, true);
   add(131, 0, "shut-in", 130, 0, true);
   put("channel_topics", guild + ":" + "101".padStart(20, "0"), "a topic");
   globalThis.phoenix = { stores: { sql: async query => db.prepare(query).all() } };
   (0, eval)(process.argv[1]);
   storeGuilds().then(guilds => console.log(guilds.map(g =>
      g.name + ": " + g.channels.map(c => c.name + (c.topic ? " (" + c.topic + ")" : "")).join(", ")).join("; ")));
' "$CHECK_STORE_JS")
want="Srv: plain (a topic), own, Open, inside, Closed, let-in"
if [ "$got" != "$want" ]; then
   echo "FAIL: storeGuilds lists '$got', not '$want'" >&2
   exit 1
fi
echo "check-store-test passed"
