# R3: vimcord-check on the default build, main does not fail the same way (2026-12-07)

On main (579af51) the default Discord Phoenix build, 2.0.100825, no longer fails at 'k held' or at the message keys. The cursor now lands, because B29 and B34 fixed the row helper. One check still fails: 'j' changed nothing on screen. That is the cursor being moved but not drawn on table-drawn rows, which is B35. With DISCORD_APP set to 2.0.1 the whole check passes.

What I did:
- Ran vimcord-check on main, default build (2.0.100825).
- Ran vimcord-check on main with DISCORD_APP set to 2.0.1, downloaded fresh from the development distro for that version.
- Checked the sigscan locators on both builds.
- Took screenshots of 'G then k' on both builds to see where the cursor is drawn.

Findings:
- The first failure (F18's run, 'k held went only as far as one k' and 'Put the cursor on a message first') came from F18's branch starting at ae70560, before B29 merged (296830b, 12:11). That run did not have the fix.
- On 2.0.100825, chat rows are drawn by the row helper through a renderer table. MessageRow::render never runs, so ui.drawn-messages was empty and the cursor never landed. B29 made the helper's detour record each row for the cursor, and B34 (merged 5a31aac, 12:58) gives those rows message JSON.
- Default build on main: 'k held scrolled past where one k goes' passed. y i, y l and y y copied ID, link and text. r, Escape and g d ran. The log had no 'Put the cursor' toast, and the row helper hook installed.
- Default build on main: one FAIL, 'j' changed nothing on screen. So the check as a whole failed.
- DISCORD_APP 2.0.1 on main: "vimcord-check passed: no panic, every key had its effect".
- Screenshots of 'G then k': 2.0.1 draws the cursor highlight on the newest message. 2.0.100825 draws none.
- The sigscan check showed every locator ok on both builds.
- The link between the 'j' failure and B35 is an inference from the screenshots and the cursor code (plugins/vimcord/src/cursor.rs `along`). It is not a confirmed cause.

What failed:
- The first run waited on another slot's vimcord-check lock before it started.

Changes:
- No code changed. No new task filed; the fix for the remaining failure is B35.
- The check copied vimcord.wasm into the Sunbird plugins folder, as it always does.
- Screenshots, logs and the downloaded build were deleted from the session scratch folder.

**Not verified**
- Whether the 'j' failure repeats on a second run. There was one run per build.
- Why the 'k' just before 'j' counted as "screen changed". I did not look into it.

Next: B35 (draw the cursor on table-drawn rows). After that, vimcord-check should pass on the default build.
