# B106: vimcord-check leaves a honeypot channel

Found: vimcord-check's first step opened the quick switcher's most recent channel, and in B105's runs that channel was a server's honeypot, where any sent message gets the account softbanned. The areas then pressed keys there. Fixed on this branch: a new check, check_honeypot_leave, runs right after the open step, and leaves a honeypot channel for a safe one before any area presses keys. The brief's check passed the guard path, and the probe showed the honeypot was left within 8 s and never named again.

## What I did

- Added scripts/dev-linux/check-honeypot.sh, sourced by vimcord-check.sh. check_honeypot_leave runs right after check_open_channel.
- The check reads the window title and calls a channel a honeypot when its name matches a pattern: a do-not or dont followed by type, send, post, write, talk, chat or message; no-typing or no-posting or no-messages; honeypot; or bot-trap or spam-trap.
- If the name is not enough, it reads the channel's topic from Discord's store (list_channels). When that row has no topic, it makes a GET to the channel through the debug shell. That is a read only. A topic that says do not, don't or never type, send or post, or mentions a honeypot, soft, auto or insta-ban, or says a sender will or gets banned, also counts.
- When it finds a honeypot, it says why, presses Escape, and picks a server text channel that is no honeypot by name or topic. The pick uses the same rules as cursor_walk's long-channel pick: ASCII only, unique, and not inside another name. It opens that channel with Ctrl+K and the name, then Return. It checks the title names that channel, and runs the check again on the new one.
- If it cannot leave, the check fails and stops. No area presses keys in that channel. The usage text says so too.
- Checked the name pattern with grep on sample names. The honeypot names and the normal names came out as expected, after a first pattern matched a normal channel by accident. I tightened it to do-?(not|nt).
- Checked the topic pattern with a node regex test. It catches the honeypot-style topics and misses the normal and rule-reference topics.
- Syntax check: sh -n passed on both files.

## Before (main)

- The run used VIMCORD_CHECK_AREAS set to an area that does not exist, so no key was pressed after the open step.
- The log said "-- open a channel (Ctrl+K Return)" then "title changed".
- The probe printed "title names a honeypot channel (do-not-type)" at 21:31:29 (it prints only on a change); the title stayed so until the run ended at 21:31:31.
- The check said nothing about it. Main's check would have run every area's keys in that channel.
- Reproduction: the switcher's most recent channel had moved on since B105, because a first main run at 21:28 opened a normal channel. A setup run with a scratch area (never committed, sourced through a temporary line that I removed before the before-run) opened the honeypot from the switcher, which made it the most recent. Only switcher keys were typed, and nothing was sent.
- The probe polled the headless sway's focused title every 0.2 s and printed only whether it named a honeypot. It never printed the title.

## After (this branch)

- Ran `VIMCORD_CHECK_AREAS=cursor_walk sh scripts/dev-linux.sh vimcord-check`, the brief's check.
- The log said "title changed", then "the open channel is not safe to press keys in: its name reads like a channel where sending a message gets the account banned (do-not-type, honeypot); opening another one", then "-- open a channel that is no honeypot (#name, Return)", then "opened another channel, no honeypot". Then the cursor walk ran.
- The probe saw the honeypot at 21:32:15 and the leave at 21:32:23. The title never named a honeypot again for the rest of the run, including cursor_walk's final "back to the channel before (Ctrl+K Return)".
- The run failed only on "FAIL: k held: the cursor moved 58 messages in 2 s (fewer than 60)". That is the held-k rate under load, B105's area, not this change. The walk itself passed.

## Review, and the run after it

- The spec review found two real faults, both fixed: the guard typed the safe channel's name right after Ctrl+K without waiting for the quick switcher to show (a slow switcher would have put those keys in the honeypot's message box), and a topic it could not read counted as safe. Now it waits for the switcher (check_wait_switcher, as check_open_channel does) and stops the check if it never shows, and an unread topic counts as a honeypot. The help text was rewrapped.
- Ran setup again (#do-not-type most recent), then the brief's check on the revised guard: the same three lines as above, the probe saw the honeypot at 21:46:59 and the leave at 21:47:08, never again after, and this time the whole run passed ("vimcord-check passed"; held k and j each moved 61 messages).
- Screenshots of every run were deleted after.
- Leftover state: the switcher's most recent channel is now the channel the guard picked, not the honeypot.

## Not verified

- The topic branch catching a honeypot live: no channel here has such a topic, so only the node regex test covers the match. The lookup itself ran live on a normal channel (a run with no areas after the fix): the debug shell answered "ok" and the guard stayed quiet. Whether that answer came from list_channels' row or the GET fallback is not logged.
- shellcheck is not installed on this machine, so the scripts were not linted.
- Other areas, box's J walk and Space backtick, could still move into a honeypot channel later in a full run. This task's check does not cover them.
