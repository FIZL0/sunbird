"""The Microcord fixture for vimcord's checks (scripts/dev-linux/check-microcord.sh).

Runs inside that check's isolated guest only, after fixture.py's seed. Its
subcommands read data/microcord.json (MICROCORD_DATA) and only talk to the
local Microcord on loopback:

   seed DATA            adds what the checks need to the seeded fixture
   reactions KEY        how many reactions the newest 50 messages of channel KEY hold
   groups N             adds N more group DMs, for a DM list longer than the window
   last KEY             the newest message of channel KEY: "me <text>" or "other <text>"
   above KEY ID         how many messages of channel KEY are newer than message ID
   changed A B          the box round the pixels that differ between two PPM shots: x y w h
   picker SHOT [N]      where the reaction picker's result N (default 0) is in a PPM shot: x y, or none

KEY is a channel's key in data/microcord.json (channel, open_channel, long_channel, tall_channel, dm, group).
"""
import json
import os
import sys
from pathlib import Path

from fixture import request

# vimcord-check's look area once took any title holding " | " for a server
# channel (task B157): the DM's name holds one, and so does the group DM's.
FRIEND_NAME = "Sunny | away"
GROUP_NAME = "Sunny | Visitor"
# Enough rows that the newest message is far below the top of the view, so a
# cursor left on a row above it shows no bar (task B182).
HISTORY = 40
# More than the 50 messages Discord loads at once, for a held k (task B111).
LONG_HISTORY = 150
# Messages taller than the screen, by lines: one and over two screens.
TALL_HISTORY = 30
TALL = {26: 45, 21: 80}


def data_dir():
    return Path(os.environ.get("MICROCORD_DATA", "data"))


def load(data):
    return json.loads((data / "microcord.json").read_text())


def history(path, tokens, label, count=HISTORY, tall=None):
    for n in range(1, count + 1):
        token = tokens[n % len(tokens)]
        words = " ".join(["line"] * (1 + n % 4))
        body = f"{label} {n}: a {words} of history"
        body += "".join(f"\nline {i}" for i in range((tall or {}).get(n, 1) - 1))
        request("POST", path, token, {"content": body})


def seed(data):
    import subprocess as sp

    test = load(data)
    me, friend, stranger = test["me"], test["friend"], test["stranger"]
    owner = request("GET", "/users/@me", me)["id"]
    friend_id = request("GET", "/users/@me", friend)["id"]
    visitor_id = str(test["visitor"])
    request("PATCH", "/users/@me", friend, {"global_name": FRIEND_NAME})
    # A second server, in the harness's ID range as the first, joined after it
    # and in no server folder: the account's settings name no folders at all.
    server = test["server"] + 1
    sp.run(["psql", "-Xq", "-h", os.environ["PGHOST"], "-d", "postgres", "-v", "ON_ERROR_STOP=1",
            "-v", f"guild={server}", "-v", "owner=" + owner], check=True, text=True,
           input="""
        BEGIN;
        INSERT INTO guilds (id, name, owner_id) VALUES (:'guild', 'Open Server', :'owner');
        INSERT INTO members (guild_id, user_id) VALUES (:'guild', :'owner');
        INSERT INTO roles (id, guild_id, name, permissions)
          VALUES (:'guild', :'guild', '@everyone', (1<<6) | (1<<10) | (1<<11) | (1<<14) | (1<<16));
        COMMIT;
    """)
    channel = int(request("POST", f"/guilds/{server}/channels", me, {"name": "lobby", "type": 0})["id"])
    invite = request("POST", f"/channels/{channel}/invites", me, {})
    request("POST", "/invites/" + invite["code"], friend, {})
    history(f"/channels/{test['channel']}/messages", [friend, me], "General")
    history(f"/channels/{channel}/messages", [friend, me], "Lobby")
    long = int(request("POST", f"/guilds/{test['server']}/channels", me, {"name": "long", "type": 0})["id"])
    history(f"/channels/{long}/messages", [friend, me], "Long", LONG_HISTORY)
    tall = int(request("POST", f"/guilds/{test['server']}/channels", me, {"name": "tall", "type": 0})["id"])
    history(f"/channels/{tall}/messages", [friend, me], "Tall", TALL_HISTORY, TALL)
    dm = int(request("POST", "/users/@me/channels", me, {"recipient_id": friend_id})["id"])
    request("POST", f"/channels/{dm}/messages", friend, {"content": "Hi from your DM"})
    group = request("POST", "/users/@me/channels", me, {"recipients": [friend_id, visitor_id]})
    group = int(group["id"])
    request("PATCH", f"/channels/{group}", me, {"name": GROUP_NAME})
    request("POST", f"/channels/{group}/messages", stranger, {"content": "Hi from the group"})
    test.update(open_server=server, open_channel=channel, long_channel=long, tall_channel=tall, dm=dm, group=group)
    pending = data / "microcord.tmp"
    pending.write_text(json.dumps(test))
    pending.replace(data / "microcord.json")


def groups(count):
    """COUNT group DMs with a message each, so the DM list scrolls (task B185)."""
    test = load(data_dir())
    friend_id = request("GET", "/users/@me", test["friend"])["id"]
    for n in range(1, int(count) + 1):
        group = request("POST", "/users/@me/channels", test["me"],
                        {"recipients": [friend_id, str(test["visitor"])]})["id"]
        request("PATCH", f"/channels/{group}", test["me"], {"name": f"Group {n}"})
        request("POST", f"/channels/{group}/messages", test["friend"], {"content": f"Hi from group {n}"})


def newest(test, key):
    return request("GET", f"/channels/{test[key]}/messages?limit=50", test["me"])


def reactions(key):
    test = load(data_dir())
    print(sum(r.get("count", 0) for m in newest(test, key) for r in m.get("reactions") or []))


def last(key):
    test = load(data_dir())
    rows = newest(test, key)
    if not rows:
        print("none")
        return
    me = str(test["account"])
    who = "me" if rows[0]["author"]["id"] == me else "other"
    print(who, rows[0]["content"])


def above(key, message):
    """Reads back to message `message`, 100 at a time."""
    test = load(data_dir())
    newer, before = 0, ""
    while True:
        rows = request("GET", f"/channels/{test[key]}/messages?limit=100{before}", test["me"])
        for row in rows:
            if int(row["id"]) <= int(message):
                print(newer)
                return
            newer += 1
        if not rows:
            print("none")
            return
        before = "&before=" + rows[-1]["id"]


def ppm(path):
    raw = Path(path).read_bytes()
    fields, at = [], 0
    while len(fields) < 4:
        while raw[at:at + 1].isspace():
            at += 1
        if raw[at:at + 1] == b"#":
            at = raw.index(b"\n", at)
            continue
        end = at
        while not raw[end:end + 1].isspace():
            end += 1
        fields.append(raw[at:end])
        at = end
    if fields[0] != b"P6" or fields[3] != b"255":
        raise SystemExit(f"{path}: not an 8-bit PPM")
    width, height = int(fields[1]), int(fields[2])
    return width, height, raw[at + 1:at + 1 + width * height * 3]


def changed(a, b):
    width, height, one = ppm(a)
    _, _, two = ppm(b)
    xs, ys = [], []
    for y in range(height):
        row = y * width * 3
        if one[row:row + width * 3] == two[row:row + width * 3]:
            continue
        ys.append(y)
        for x in range(width):
            at = row + x * 3
            if one[at:at + 3] != two[at:at + 3]:
                xs.append(x)
    if not ys:
        print("none")
        return
    print(min(xs), min(ys), max(xs) - min(xs) + 1, max(ys) - min(ys) + 1)


# The reaction picker's focused search field has a 2 px border in Discord's
# blurple; its first result's middle is this far right of and below the
# border's top-left corner, at 100% zoom (measured on 2.0.101321).
SEARCH_BORDER = bytes((88, 101, 242))
FIRST_RESULT = (64, 84)
# From one result's middle to the next one's, along a row.
RESULT_STEP = 48


def picker(shot, index="0"):
    """Where the reaction picker's result number INDEX (0: the first) of its
    first row is, or "none" with no picker: found from the top-left of the
    first row holding 100 px of the search field's border."""
    width, height, pixels = ppm(shot)
    for y in range(height):
        row = pixels[y * width * 3:(y + 1) * width * 3]
        run = 0
        for x in range(width):
            run = run + 1 if row[x * 3:x * 3 + 3] == SEARCH_BORDER else 0
            if run == 100:
                left = x - 99
                print(left + FIRST_RESULT[0] + RESULT_STEP * int(index), y + FIRST_RESULT[1])
                return
    print("none")


if __name__ == "__main__":
    cmd, args = sys.argv[1], sys.argv[2:]
    if cmd == "seed":
        seed(Path(args[0]))
    elif cmd == "reactions":
        reactions(*args)
    elif cmd == "groups":
        groups(*args)
    elif cmd == "last":
        last(*args)
    elif cmd == "above":
        above(*args)
    elif cmd == "changed":
        changed(*args)
    elif cmd == "picker":
        picker(*args)
    else:
        raise SystemExit(__doc__)
