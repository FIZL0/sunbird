# T120: the Try these by hand list, from 17 checks to 8

Goal: at most 10 (`by_hand_max`).

## What I did

- The list is the runner's state file `.runner/outcome/by-hand.json` in the main checkout (not in git). I edited it with the file editor, as T116 did. No repo code changed.
- The task said 11 checks. When it ran there were 16 entries with 17 checks.
- Live runs on 2026-12-21 used `scripts/dev-linux.sh app-user`: vimcord in a headless Discord, on Discord 2.0.101652, with a copy of the data folder. Discord's own requests that change the account are blocked, so opening a chat does not mark it read. 34 requests were blocked by the end of the key box check. No panic. The screenshots are deleted.
- Passed, so taken off:
  - T20: from a DM far down the DM list, K walked up 27 places to the Friends page, with its header inside the frame. The list's wording was wrong: Space ` only switches between the last server and the DMs, it does not open Friends. The check that was skipped was the K walk.
  - T93: the ? box beside the purple new-messages bar at 110% zoom. The box opens below the bar, and its title and lines are visible.
  - B74: in the DM list, 2, then j (opens the next DM, as the README says), Ctrl-d (8 rows), Ctrl-u, G and Return (opens the last DM). Then G and Return again at 1000x640. g g was not pressed: it crashes Discord, and that is B115's.
  - B176: Return opened an ordinary picture and a video in the media viewer on 2.0.101652.
  - F39b: the video attachment opened full size. The forwarded picture did not open: the toast said "The message has no image, video or link". Filed as B178.
- B71 is half done. Hovering or clicking the message under the cursor changes nothing. The rest is left for the person: double-click one of their own messages. Editing is off limits to agents in `runner.toml`.
- Dropped as stale: the first check of C5 (vimcord live on 2.0.101321). Discord has moved on to 2.0.101652, where vimcord ran live today and in R81.
- Merged:
  - R75's three questions went to: the reaction picker closing on an emoji click into F38a1b; numpad Enter sending into B125; Enter on a ringed voice channel joining into T119.
  - B167 (big_server_hold failing on a joined voice channel) went into T119. Both use the same check of whether Discord records sound (`app_user_records` in `scripts/dev-linux/app-user.sh`).
- Kept, 8:
  - F35 (needs Windows, macOS and arm64 Linux).
  - C5 (Sunbird on Windows, macOS, Android and iOS after the upstream merge).
  - B71.
  - B86 (own desktop and keyboard).
  - F38a1b (adds a real reaction).
  - B127 (needs an Intel Mac).
  - B125 (sends a real message).
  - T119 (joins voice).
- B160 passed too, so taken off: a real Ctrl+C, typed on a terminal of its own into `VIMCORD_CHECK_AREAS=settings scripts/dev-linux.sh vimcord-check` (Discord 2.0.100825, a fresh copy of the data folder), at a moment when a settings picture was on disk. Afterwards that picture and the check's folder were gone; only the two normal pictures from before settings were left, as designed. I deleted those and both data folder copies.
- The count: 17, less 6 passed (T20, T93, B74, B176, F39b, B160), less 1 stale, less 2 merged (R75, B167), is 8.

## Tried and failed

- My first search for a video used Discord's search box (`has:video`). It only gave link previews. A read-only look through the latest messages in the DMs found an attachment.

- The first Ctrl+C for B160 came 0.3 s after the settings step began, maybe before any settings picture existed, so it proved nothing. The second waited for the picture.

## Not verified

- Whether the run page shows the list with 8 checks. It is hidden until T120 lands.
- The 8 kept checks themselves.
- Forwarded pictures on other builds.
