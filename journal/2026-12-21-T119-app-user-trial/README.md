# T119: agent-runner's app user tried on vimcord

Result: worth keeping. One pass at fdc5ee25 (8 minutes) found nine faults. Six were new: five filed as B169 to B173, one noted on B140 (e). It missed B129, the one that needed Escape on an open search. Verdict and table: /home/ryha/.local/share/vimcord-audit/app-user-trial.md

Task: give sunbird its `[app_user]` block, then one pass at fdc5ee25 by an agent that is not told which bugs are known there.

## What was added

- runner.toml: `[app_user]` with start, input, shot, stop and the off limits. agent-runner 0.131.0 reads it (checked by printing the brief its `app_user.brief` makes from this file). `agent-runner settings` does not list the block, though the feature is in the release: the settings page is made from config.py, which has no entry for it.
- scripts/dev-linux/app-user.sh, run as `scripts/dev-linux.sh app-user <start|key|type|click|double|wheel|shot|stop>`. It runs vimcord-check itself with an area of its own that only waits for `stop`, so the lock, the headless sway, the sign-in check and the cleanup are vimcord-check's.
- Another checkout can be started (`start <checkout>`): its loader and vimcord are built into this checkout's target folder, with this checkout's scripts. That is how a commit from before app-user.sh can be used.
- stop puts back the person's vimcord.wasm and plugins.json, which vimcord-check alone does not do (it leaves the vimcord it built).

## Safety

- A request hook in the debug shell drops every POST, PUT, PATCH and DELETE of Discord's own but its searches. It is set as soon as the debug shell answers: 4 requests were dropped before the first key. Start fails when it cannot be set.
- The spec review found that a plugin's own requests skip that hook, so vimcord's pin, react, forward, delete and mark unread were not covered during the trial pass. The pass's commands were read back: it pressed none of those keys. Now `key` refuses them in NORMAL, with `Space r`, `Space v m` and `Space v d`, and `type` refuses to type outside INSERT. Tried live: 10 refused, `Space p` and typing in INSERT let through.
- Joining voice skips the hook too. The first version asked Discord with check_big_in_voice, which never worked: Discord answers 403 "Only bots can use this endpoint" (12 of 12 servers), and the script took that as no. Now the script looks every second whether Discord records sound (pactl) and closes it when it does or when that cannot be read. big_server_hold still uses the broken check: filed.
- Screenshots are also deleted, and the person's files put back, when the pass ends by itself: tried with APP_USER_MAX=30.

## The pass

One fresh subagent, given agent-runner's app-use brief plus an everyday-use list, told of no bug, kept off the plan, journal, docs and git history, filing nothing. 06:11:17 to 06:19:17 on 2026-12-21: 8 minutes, 587 s in its session, 207,121 tokens as Claude Code counts a subagent, 271 tool calls, 69 screenshots. agent-runner's own runner did not start it, so its cap was not exercised. Full report with the table of findings, false alarms, cost and limits: /home/ryha/.local/share/vimcord-audit/app-user-trial.md

Known bugs: B129 missed (no Escape on an open search); B128 not seen (no proof either way). Of the nine other findings, a, c, f, g and h are filed as B169, B170, B171, B172 and B173 (later); e is noted on B140; b is noted on B137; d is B130, fixed on main; i is small and not filed.

## Rechecked by hand

- a (gg leaves no message cursor): still there on main, in a DM.
- c (hidden cursor after Ctrl-u): still hidden, only a sliver shows. The reply part was not rechecked.
- f (toast over the which-key box): still there on this branch (Space within a second of a toast).
- h (bar names the old place on Friends or Favorites): on this branch the DM's name was still there 8 s after opening Favorites.
- B129 (one Escape after `/`), at fdc5ee25: in a server channel the popup stays open after one Escape and the bar says NORMAL; in a DM one Escape closes it.

## Not verified

- b, e, i and g on main. (b is noted on B137, e on B140, g was seen only at fdc5ee25.)
- That a pass started by agent-runner itself works here: its token cap, its report line, and its queueing after `every` changes.
- That joining voice closes Discord: never joined. The look at recording programs was tried on another program (yes, no and unknown all right).
- That the request guard drops each kind of request: one drop was seen after `J`, not told apart by kind.

