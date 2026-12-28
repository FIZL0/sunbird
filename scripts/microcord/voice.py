"""Microcord's side of the mc_voice area (scripts/microcord/voice.sh).

Runs inside check-microcord.sh's isolated guest only, and only talks to the
local Microcord on loopback:

   add      adds VOICES voice channels to the first server, below its text channels
   state    the account's voice state there: "none", or "in", then "deafened", "muted" or "unmuted", then the channel's name
   leave    disconnects the account from voice
   ring PPM where Discord's focus ring is in a 1280x800 shot: "row" of the channel list, "divider" beside it, or "none"
"""
import json
import os
import sys
from pathlib import Path

from fixture import request
from vimcord import ppm


# More than the 8 rows Ctrl-d moves, so that both it and G ring a voice channel.
VOICES = 12


def ring(shot):
    width, _, pixels = ppm(shot)

    def blue(x, y):
        red, green, blue = pixels[(y * width + x) * 3:(y * width + x) * 3 + 3]
        return red < 60 and 130 < green < 210 and blue > 200

    # A row's ring has its left edge at x 86; the divider is a bar at 370 to 380.
    if any(blue(x, 400) for x in range(368, 383)):
        return "divider"
    return "row" if any(blue(86, y) for y in range(110, 730)) else "none"


def main(cmd, *args):
    if cmd == "ring":
        print(ring(*args))
        return
    test = json.loads((Path(os.environ["MICROCORD_DATA"]) / "microcord.json").read_text())
    me, guild = test["me"], f"/guilds/{test['server']}"
    if cmd == "add":
        for n in range(1, VOICES + 1):
            request("POST", guild + "/channels", me, {"name": f"voice {n}", "type": 2})
    elif cmd == "state":
        try:
            state = request("GET", guild + "/voice-states/@me", me)
        except RuntimeError as error:
            # Discord's answer for an account in no voice channel.
            if not str(error).endswith("returned 404"):
                raise
            state = None
        if not state or not state.get("channel_id"):
            print("none")
        else:
            channel = request("GET", f"/channels/{state['channel_id']}", me)["name"]
            print("in", "deafened" if state["self_deaf"] else "muted" if state["self_mute"] else "unmuted", channel)
    elif cmd == "leave":
        request("PATCH", f"{guild}/members/{test['account']}", me, {"channel_id": None})
    else:
        raise SystemExit(__doc__)


if __name__ == "__main__":
    main(*(sys.argv[1:] or [""]))
