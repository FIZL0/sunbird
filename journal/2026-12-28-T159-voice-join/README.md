# T159: joining a voice channel on Microcord

Result: yes, it joins, whenever 2 rings a channel. In a server with an empty voice channel, 2, then G or Ctrl-d, then Return joins the ringed one. But every second 2 after a G rings the pane divider instead, and then G, Ctrl-d and Return do nothing (bug B195, not tied to voice); the check presses 2 again there and says so. The check tools see Discord record sound there: before the join they say no, at once after it yes, still yes 15 s later, and no again right after leaving. Joined muted (Space v m first) they say yes too, so T153's open question is answered: the tools do not miss a muted join. The ring keys alone (G, Ctrl-d) do not join; Return does.

This is Microcord's own voice server with a disposable account, not the person's account on Discord's real servers. No vimcord code was changed.

## How

- Area `mc_voice` in `scripts/microcord/voice.sh` and `voice.py`, wired into `scripts/dev-linux/check-microcord.sh` and `scripts/microcord/vimcord-steps.sh`. It is not in the default run.
- Microcord's voice role is switched on and `/dev/snd` is hidden. Discord gets its own PipeWire in the guest, with a silent microphone and silent speakers (a wireplumber policy with no hardware). The person's microphone and speakers are never used.
- The area adds 12 voice channels below the text channels.
- Microcord's voice state for the account shows the join, and self_mute when joined muted.
- Needs pipewire, wireplumber, pipewire-pulse and pactl as well.

## What failed

- Run 1: one voice channel, a list of 4 channels. G joined; Ctrl-d did not. First guess: Ctrl-d's 8 Downs ran past the end of the short list. That was wrong.
- Run 2: 12 voice channels. Still failed. The screenshots showed the ring was already on the pane divider right after 2.
- Run 3: Ctrl-d first. Ctrl-d joined; then G failed the same way.
- Control (a temporary check, not committed): 2, G, Escape, then open the channel's link. No join. 2 rang a row, then the divider, then a row, then the divider, strictly every second time. So this is a vimcord bug that has nothing to do with voice. Filed as B195.
- Final run: `mc_voice` now looks where the ring is after 2 (`voice.py` ring), prints a NOTE when it is the divider, and presses Escape and 2 again. It passed.

## Also run

- `mc_dm_send` was rerun after the change to `check-microcord.sh`: `RESULT mc_dm_send: PASS` (in a DM, `i`, a word, Escape, Return sends, and so does numpad Enter, with no toast, B125).

## Not verified

- The person's own account on Discord's real servers. Joining voice there is for the person only. T153 saw the detection work on the real Discord through Mic Test, which records without a channel.
- Joined deafened.
- A real microphone in a channel.
- Windows and macOS. This detection is Linux's sound system.
- That a control session is told "I am in voice" in words. The same function was called instead.
- shellcheck: not installed. Only `sh -n` and `bash -n` were run.
- Other machines. The join was answered on this desktop, whose sound system the check tools look at. The Windows VM was reachable but not tried; the MacBook Air is off limits to agents; the NAS and the iOS simulator run no Discord Phoenix for desktop.
