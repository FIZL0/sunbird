# T153: does the check tool see Discord record sound?

Worked on 2026-12-28 on this branch (task/T153). T119 could not run the voice-channel check because agents may not join voice. This task checked the part agents can test: whether the check tools see Discord recording sound. That is how app-user closes Discord, and how vimcord-check's `big_server_hold` fails after a voice channel was joined.

## Result

The detection was broken. `app_user_records` in `scripts/dev-linux/app-user.sh` looked for `application.process.binary` on pactl's source-outputs. Discord Phoenix records through PipeWire natively. Its stream (`node.name` discord-capture, `application.name` Discord) has no such property; only its pactl client has it. So the answer was always "no": joining voice would never have closed Discord or failed `big_server_hold`.

## How it was found

- Stand-ins first: copies of arecord (ALSA) and pw-cat (native PipeWire), named discord-phoenix and recording to /dev/null. Both answered "no".
- Then the real Discord in the headless sway (`app-user start`): Settings > Voice & Video > Mic Test, which joins no channel. It recorded and the detection said "no". The real microphone was used for a few seconds and played back through the speakers by Mic Test. Nothing was saved.

## The fix

`app_user_records` also looks up the stream's client in `pactl list clients`. Streams are listed before clients, so each stream's client is there. PulseAudio-interface programs (client null, name on the stream) still work.

`scripts/dev-linux/check-big-pick-test.sh`: the stand-in pactl now lists clients too, in the shape seen from the real Discord. New cases cover a PulseAudio program and nothing recording. All `scripts/dev-linux/*-test.sh` pass.

## Live after the fix

- Discord signed in and idle for over 2 minutes: no recording, and it stays open.
- Quick switcher, settings and the settings list: it stays open.
- Opening the Voice & Video page: Discord opens the microphone at once, before Mic Test is pressed. app-user closed it within about a second and put the files back. So that page is a false alarm. The message and help text say so. It is left as is, because it errs on the safe side.
- After Mic Test stops or settings closes, the stream stays for some seconds: over 5 s, gone after about 25 s.

Other machines were not used. The rule against joining voice holds on every machine, the MacBook Air is off limits to agents, and this detection is about this Linux desktop's sound system.

## Not verified

- That 2, G or Ctrl-d, then Return on a voice channel joins it. Joining voice is for the person only.
- That a real voice channel gives the same capture stream as Voice & Video settings. It is likely, since the same discord-capture stream is expected. Also unknown: whether Discord still records when joining muted or deafened. If it does not, these tools would miss that join.
- `big_server_hold` itself was not run live after the fix. Only its offline test was run.
- shellcheck is not installed here. Only `sh -n` was run.
