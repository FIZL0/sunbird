# B149: a held j or k in the DM list does open DMs on Discord 2.0.101321; the check watched a banner

Result: fixed, in the check, not in vimcord. vimcord opened a DM about every 250 ms all along. Discord
showed a red notice above the chat ("This build expires in 3 days. Please update to the latest
version."), which pushes the chat 48 px down, and vimcord-check watched a fixed place for the chat's
header. That place was then inside the notice, which never changes, so it counted 0 draws. No change
to plugins/vimcord/src/channel_open.rs, the file the task named.

## Setup

- Discord 2.0.101321 is no longer staged (the updater has 2.0.101652). I downloaded it from the
  `previous` linux-x86_64 entry in web/discord.json. The sha256 is 50cbc796..., which matches. Build ID
  26e9f236452a9e7954f29fdb326c02c4d29ada31.
- Ran on a copy of the data folder.
- "Short run": only list_hold's DM list holds, started from the Friends page, with a scratch copy of the
  scripts and a zenity stand-in that answers No. Not committed.

## Before (main's check fails, before the fix)

- Loader of B134's base commit a9759619, main's vimcord-check scripts, 2.0.101321.
  - hold j: "0 changes while held ... 0 draws while held; check_title_sum: 2 changes after release".
  - hold k: 0 draws, 1 change after.
- Three runs in all (the full list_hold with B134's own scripts, then two short runs). Each gave 0 and 0.
  The second short run was meant as an after run, but my scratch steps did not call the new
  check_chat_header_find yet; its output was overwritten by the rerun.
- In the full run the log has 'channel open sent' every 225 to 261 ms, all "(the channel changed)", 9 per
  hold. The lines have no time of their own: 9 opens 250 ms apart fill the 2 s the key was down. So current_place is read on this build, and opens go while the key is down.
- The hold's screenshot shows the notice.

## Why main's own loader does not show it

- Main (7b38dcda), unedited list_hold: drew 7 and 7. From the Friends page: 7 and 8.
- Main's log says "build expiry: off". The old one said "build expiry state matched 0 times, leaving it".
  So main hides this notice.
- The likely commit is upstream 220e94fc, "patch both build_expiry twins", merged in C5. Not bisected.
- The check stayed wrong for this notice, and for any other notice above the chat.

## Tried, wrong

- I first guessed that upstream 8b87c3dc (current-place takes the channel from the drawn message box)
  was the fix. Main with that turned off still drew 8 and 8. So it is not.

## The fix

- check_chat_header_find in scripts/dev-linux/check-list-hold.sh, called before each hold (also in
  check-big-server-hold.sh). It finds the grey line on top of the chat (#2E2E30) at y 58, or at y 106
  under the notice. check_chat_header then watches 22 px below that line.
- If the line is not found, it uses the usual place and says so.
- The holds stay a measure that never fails. That is the person's choice in B73.

## After

- Same loader a9759619, same Discord, same notice, fixed scripts: 7 draws for j and 8 for k. The log
  says "a notice above the chat: its header is 48 px lower".
- New offline test scripts/dev-linux/check-chat-header-test.sh passes, with and without the notice, with
  no line, and with no capture. All 18 check-*-test.sh pass.
- Replayed on 89 real screenshots, all as expected. Without the notice, 72 read the header at y 80.
  With it, 16 of 17 read y 128. The other one shows Discord's Nitro page, which has no chat header, so it
  keeps the usual place.
- The task's own check, the full unedited list_hold with this branch's loader and scripts on 2.0.101321:
  "vimcord-check passed: no panic, every key had its effect", 7 draws while j was held and 8 for k, 9
  'channel open sent' lines per hold, 225 to 256 ms apart.

## Why B134's check missed it

It took the 0 for vimcord's. The title and the header were read as numbers, and the notice was not
mentioned.

## Cleanup

The download, the data folder copies, the logs, and the screenshots (private chats; looked at shrunk and
blurred) were deleted, and so was the scratch worktree. The installed Discord and its data folder were
not changed.

## Not verified

- The notice while it comes or goes mid-hold.
- Other notices than the expiry one: other heights and colors. The finder takes any height up to about
  110 px, but it was tested only at 48.
- The full list_hold with the notice showing: only its DM list holds ran there with the fix (the short run).
  The full run is on this branch's loader, which hides the notice.
- big_server_hold live with the new step.
- Which commit made main hide the notice.
