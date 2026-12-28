# B192: vimcord's + works on Discord 2.0.101652

2026-12-28, on branch task/B192.

## Result

Fixed, in crates/runtime-desktop/src/reactions/picker.rs only (plus one README line).

## Before (the check failing on main's code)

- `DISCORD_APP=<2.0.101652>/bin/discord-phoenix scripts/dev-linux/check-microcord.sh mc_react` on main's code, 1 run: FAIL.
- The log says "reaction picker: at_point ran, but the picker did not open on <message>", then the toast "Discord's reaction picker did not open on that message".
- But the step's screenshot shows the picker open beside the message, with vimcord's status bar in NORMAL. So the picker did open. The runtime wrongly said it had not.
- vimcord then sent the picker's keys nowhere useful: 8 FAIL lines.

## Cause

Read in both builds' disassembly with sigscan.

- On g66c2368 (2.0.100825), at_point calls toggle. The app-api hook tail-jumps to the picker's `open` with the leased chat pane. So `open` ran before at_point returned, and the runtime checked for it right then.
- On 2.0.101652, the app-api hook wrapper (0xf8e0d07) gives the hook a handle to the pane, not the leased pane. `open` (0xce450f9) is called from closures of a separate entity update (0xcd48772, 0xcda6c32). That runs after at_point returned.
- The locators (open, toggle, at_point, pane update) all find the right functions on 2.0.101652. Nothing changed in crates/sigs.

## The fix

When at_point ran and `open` has not, the call is not failed. It goes to a new stage, Opening(message). The detour on `open` settles it when `open` runs on that message. The log says "opened on message <id>, after at_point returned".

If `open` does not run on that message within OPEN_WAIT (5 s, a chosen value, not measured), the call fails with the old log line.

Builds that open inside at_point go the old way.

## After

- 2.0.101652, same command, 3 runs: 3 PASS. Each run has three "opened on message ..., after at_point returned" lines.
- 2.0.101652 once more with the final code (after the spec review): PASS.
- g66c2368, 1 run: PASS, with the old "opened on message" line.
- Host tests: the 8 picker tests pass. a_call_fails_only_when_its_act_never_runs now also covers a picker that opens late (succeeds) and a picker that opens only on another message (fails).

## Spec review

Nothing missing and nothing extra. Two doubts, both fixed:

- OPEN_WAIT was 2 s, close to the 1.3 s hang B187 saw under load. It is 5 s now.
- The end of that wait wrote the failure without checking that the stage was still this call's. It checks now.

The live runs under After, but for the one with the final code, are from before these two changes.

## Not verified

- 2.0.101321: not installed here.
- How long after at_point `open` runs: not timed.
- A real late failure, where `open` never runs: covered only by the host test, not live.
