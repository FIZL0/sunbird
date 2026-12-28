# shellcheck shell=sh
# Offline test of big_server_hold's pick (task B167), with no Discord: the
# pick's own JavaScript, run by node on a stand-in store. "#name" Return in
# the quick switcher must find the picked channel, so its name may be in no
# other server, nor inside another channel's name. Also the area's look for
# a joined voice channel, with a stand-in pactl: it stops before any key
# when that cannot be read.
# Run: sh scripts/dev-linux/check-big-pick-test.sh
# CHECK_REPO=<checkout> tests that checkout's scripts instead.

REPO=${CHECK_REPO:-$(cd "$(dirname "$0")/../.." && pwd)}
# shellcheck source=check-lib.sh
. "$REPO/scripts/dev-linux/check-lib.sh"
# shellcheck source=check-honeypot.sh
. "$REPO/scripts/dev-linux/check-honeypot.sh"
# shellcheck source=check-big-server-hold.sh
. "$REPO/scripts/dev-linux/check-big-server-hold.sh"
# shellcheck source=app-user.sh
. "$REPO/scripts/dev-linux/app-user.sh"

TEST_FAILED=0

# In Big, #general is also in Small, #lobby is inside Small's #the-lobby,
# and #Rules is Small's announcement channel #rules but for its case; each
# is above a voice channel, and so is #atrium, found once. Mid is smaller
# and its #garden is found once.
check_big_await() {
   node -e '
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
      globalThis.phoenix = {
         sleep: async () => {},
         stores: {
            sql: async query => /FROM guilds/.test(query) ?
               [{ k: "3", name: "Mid Town" }, { k: "1", name: "Big" }, { k: "2", name: "Small" }] :
               /FROM user_guild_settings/.test(query) ? [] : rows,
         },
         // What Discord answers any account that reads a voice state.
         discord: { get: async () => ({ ok: false, status: 403 }) },
      };
      (0, eval)(process.argv[1]);
      setTimeout(() => console.log(globalThis.__vimcordBig), 200);
   ' "$1"
}

# test_is <what> <got> <wanted>
test_is() {
   if [ "$2" = "$3" ]; then
      echo "ok: $1"
   else
      echo "FAIL: $1: got '$2', not '$3'" >&2
      TEST_FAILED=1
   fi
}

test_is "the biggest server's channel whose name is in no other" "$(check_big_pick)" "14 5 4 5 1 1 atrium plans Big"

# PACTL is the streams the stand-in pactl lists; empty, it fails. Discord
# records through PipeWire itself, so only its client names the program (T153).
CLIENTS='[{"index":290,"properties":{"application.process.binary":"discord-phoenix"}},{"index":300,"properties":{"application.process.binary":"obs"}}]'
pactl() {
   [ -n "$PACTL" ] || return 1
   case "$*" in
      *clients*) echo "$CLIENTS" ;;
      *) echo "$PACTL" ;;
   esac
}
RECORDS='[{"client":"290","properties":{"application.name":"Discord","node.name":"discord-capture"}}]'
OTHER='[{"client":"300","properties":{"application.name":"OBS"}},{"client":null,"properties":{"application.process.binary":"obs"}}]'
PULSE='[{"client":null,"properties":{"application.process.binary":"discord-phoenix"}}]'
PACTL=$RECORDS
test_is "Discord records sound: in a voice channel" "$(check_big_in_voice)" yes
PACTL=$PULSE
test_is "Discord records through PulseAudio: in a voice channel" "$(check_big_in_voice)" yes
PACTL='[]'
test_is "nothing records: in none" "$(check_big_in_voice)" no
PACTL=$OTHER
test_is "only another program records: in none" "$(check_big_in_voice)" no
PACTL=""
test_is "pactl does not answer: unknown" "$(check_big_in_voice)" unknown

# test_area <what> <pactl before> <pactl once held> <what the area says>
# <keys pressed: yes or no>: the area's steps, with the holds and the title
# as stand-ins.
test_area() {
   PACTL=$2
   held=$3
   out=$(
      CHECK_FAILED=0
      sleep() { :; }
      check_title() { echo "#atrium | Big - Discord"; }
      check_alive() { :; }
      check_honeypot_moved() { return 1; }
      check_honeypot_title_moved() { :; }
      check_bar_changes() { echo "key: $1"; }
      check_step() { echo "key: $1"; }
      check_big_hold() { echo "key: hold $1"; PACTL=$held; }
      check_big_server_hold_run 2>&1
      echo "failed: $CHECK_FAILED"
   )
   keys=no
   case "$out" in *"key: "*) keys=yes ;; esac
   case "$out" in
      *"$4"*) test_is "$1" "keys $keys" "keys $5" ;;
      *) test_is "$1" "$out" "$4" ;;
   esac
}
test_area "the area passes in no voice channel" "$OTHER" "$OTHER" "failed: 0" yes
test_area "the area fails when a hold joined a voice channel" "$OTHER" "$RECORDS" "is in a voice channel after j and k" yes
test_area "the area stops before any key when it cannot tell" "" "" "cannot tell whether" no

if [ "$TEST_FAILED" -ne 0 ]; then
   echo "check-big-pick-test failed" >&2
   exit 1
fi
echo "check-big-pick-test passed"
