# T138 triage by-hand list

Cut the "Try these by hand" list from 11 checks to 8, under the limit of 10. The list is in `.runner/outcome/by-hand.json` in the main checkout (git-ignored runner state, no CLI edits it), so it was edited directly. A copy of the old file is in the session scratchpad.

- B114 dropped as stale: closed by the runner's taken answer "Close it: not seen in 11 runs".
- R20 dropped: ran the Discord-build check here (`sh scripts/check-discord.sh <platform> target/release/sigscan <cache>`). Windows x86-64 and aarch64, macOS x86-64 and aarch64 exit 0. linux-aarch64 exits 1: the window dispatch locator is Linux only and not ported, so nothing to check there yet.
- C5 folded into F35, which already asks for Windows and macOS by hand.
- B71 kept: vimcord-check's double-click area tests a reply handler, not editing one's own message.

Left (8): F35, B71, B86, F38a1b, B127, B125, T119, B157. All need the person's own account, keyboard or a device this machine lacks.

Found outside the task: linux-aarch64 pin 0.1.0.2498 misses 4 locators in check-discord.sh. Filed as T139.

**Not verified**: the run page / Needs you showing the shorter list. The runner hides the list while T138 is open and shows it again once T138 lands, so this can only be seen after the merge.
