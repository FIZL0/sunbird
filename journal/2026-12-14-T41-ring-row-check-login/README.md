# T41: run the check R18 skipped, that a found call rings a drawn DM row

## Result (second attempt, 2026-12-14)

The check ran signed in, and it failed. `ui.ring-row` returns Ok but rings no row. It makes the DM list's ring vanish. Filed as B97.

- Signed in by setting `LIBDISCORD_DATA_DIR=~/.local/share/discord-phoenix`. T72 found that the installed Discord Phoenix now keeps its data in ~/.config/discord-phoenix, which is signed out.
- Command: `LIBDISCORD_DATA_DIR=~/.local/share/discord-phoenix VIMCORD_CHECK_AREAS=t41ring sh scripts/dev-linux.sh vimcord-check`
- Probe: a temporary change in plugins/vimcord/src/press.rs. On G in the channels pane it calls `ui::ring_row(<id>)` and logs it. Steps: 1, Return, 2, g g, screenshot, G, screenshot, +1 s, screenshot, pointer over the DM list, screenshot, pointer away, screenshot, Down, screenshot. Ring position read as pixels (0,176,244) with journal/2026-12-10-R30-ring-row-miss/tools/ring.py at 1280x800.
- `ring_row(108)` (Shop): log `Ok(())`. The ring was on Friends (y 182-225). After the call, and after every later step, no ring showed anywhere.
- Control, G with no call: the ring stayed on Friends. Down moved it to Message Requests (y 222-265). So the key alone does not clear the ring. The call does.
- `ring_row(105)` (Friends) after g g and Down: Down had not moved the ring, so the write was of the id already rung. This tells nothing more.
- `ring_row(106)` (Message Requests, the next row) from Friends: log Ok. The ring vanished, as with 108, and Down did not bring it back. So a wrong id for Shop is not the whole story. The written slot may no longer hold the ring's row id on this build, or the row ids changed. Not proven.
- Screenshot: ring-row-106-before-after.png (in this folder) shows the top of the DM list before the 106 call and after it plus Down. It shows no chats.
- Two runs first stopped on "Discord Phoenix is running; close it first". Another task's check had a Discord up in its own headless sway. I waited for that pid to exit and ran again. I did not close anyone's Discord.
- Cleanup: reverted the probe lines (git checkout of the two files, git status clean), deleted the /tmp/vimcord-shots.* folders from my runs and the scratchpad screenshots, and put a clean dev pack of vimcord back in ~/.local/share/discord-phoenix/sunbird/plugins.
- **Not verified**: why the ring vanishes (which slot is written, and what the ids are now). That is B97's work.
- The build-expiry banner still applies. It says the build expires about 2026-12-20.

Next: B97.

## First attempt (logged out)

Result then: not possible. Discord Phoenix was logged out on this machine, so there was no DM list to ring.

Background: R18 (journal/2026-12-10-R18-dm-row-focus-call) found no call. Since then F47a added the runtime call `ui.ring-row` (crates/runtime-desktop/src/ring_slot.rs). F47a's live check saw it move the ring to Shop (id 108). B84 also masked the page header's flag bits. So the found call to check is `ui.ring-row`.

### What I did

- Added a temporary probe in plugins/vimcord/src/press.rs. On G it called `ui::ring_row(108)` and logged the result.
- Wrote a temporary area file `check-t41ring.sh` in the scratchpad, sourced by a temporary line in scripts/dev-linux/vimcord-check.sh. Steps: `1, Return, 2, g g`, screenshot, `G`, wait 1.5 s, screenshot, pointer over the DM list, screenshot, pointer away, screenshot.
- Read ring positions with pixel 0,176,244 using journal/2026-12-10-R30-ring-row-miss/tools/ring.py.
- Ran `VIMCORD_CHECK_AREAS=t41ring sh scripts/dev-linux.sh vimcord-check`.
- Cleanup: reverted the probe edits, deleted the screenshots, and replaced the installed vimcord.wasm with a clean dev pack. Nothing was committed.

### What the run showed

- Discord Phoenix opened on Discord's login page. The account was logged out. No Discord login is in ~/.claude/ACCESS.md.
- Every vimcord step failed. The title and status bar did not change.
- All four screenshots showed the login page. The probe never logged a line, because the DM list never had focus.
- A banner said "This build expires in 6 days", seen on 2026-12-14. The ring_slot.rs offsets are tied to this build.

### Not verified

The ring-row call itself, with a screenshot of a drawn DM row. It needed Discord Phoenix logged in.
