# R74a: safety audit of vimcord-check

Read `scripts/dev-linux/`'s vimcord-check shell code for six risks on a real account. No code changed, no live
check run. The full findings, with file and line, are kept outside the repo on this machine
(`~/.local/share/vimcord-audit/tests.md`, section 2).

Verdicts: send yes; react possible after a failure; join voice possible, not proven; mark read yes; screenshots
left behind yes; plugin and settings not put back yes. Also a draft can be deleted.

Filed: B158, B159 (parts B159a, B159b, B159c) and B160 as high (data loss, wrong send, leak); B161 to B165,
parked.

Tried: a small script showing this machine's `sh` runs the exit trap on a hang-up, so that is not a finding.

## Not verified

- Anything live: no vimcord-check run and no Discord (the task forbids it).
- That Phoenix restores a draft after a restart.
- That choosing a voice channel in Phoenix's quick switcher connects to it.
- That typing in the check shows others a typing indicator.
