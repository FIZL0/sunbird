# T41: run the check R18 skipped, that a found call rings a drawn DM row

Result: not possible today. Discord Phoenix is logged out on this machine, so there is no DM list to ring.

R18 (journal/2026-12-10-R18-dm-row-focus-call) found no call. Since then F47a added the runtime call `ui.ring-row` (crates/runtime-desktop/src/ring_slot.rs). F47a's live check saw it move the ring to a drawn row (Shop, id 108). B84 also masked the page header's flag bits, so chain A no longer misses on 0x4070. So the found call to check is `ui.ring-row`.

## What I did

- Added a temporary probe in plugins/vimcord/src/press.rs. On G it calls `ui::ring_row(108)` (Shop) and logs the result, instead of walking the list.
- Wrote a temporary area file `check-t41ring.sh` in the session scratchpad. A temporary line in scripts/dev-linux/vimcord-check.sh sourced it. The steps were `1, Return, 2, g g`, screenshot, `G` (the call), wait 1.5 s, screenshot, pointer over the DM list (R30 showed a write is drawn at the next redraw), screenshot, pointer away, screenshot.
- Read ring positions with pixel 0,176,244 using journal/2026-12-10-R30-ring-row-miss/tools/ring.py.
- Ran `VIMCORD_CHECK_AREAS=t41ring sh scripts/dev-linux.sh vimcord-check`.
- Cleanup: reverted the probe edits (git status clean), deleted the screenshots, and replaced ~/.local/share/discord-phoenix/sunbird/plugins/vimcord.wasm with a clean dev pack of this branch (`cargo run --release -p plugin-pack -- --dev plugins/vimcord --out ...`). Nothing was committed.

## What the run showed

- Discord Phoenix (~/.local/opt/discord-phoenix, started by the check) opened on Discord's login page: "Welcome back!", email and password, and a QR code. The account is logged out.
- No entry for a Discord login is in ~/.claude/ACCESS.md.
- Every vimcord step failed. "open a channel" left the title as it was, and "1" and "2" left the status bar as it was.
- All four screenshots showed the login page with the same blue focus outline around the email field (y 381-432). Those were the only (0,176,244) pixels.
- The probe never logged a line, because the DM list never had focus.
- The screen also shows a banner: "This build expires in 6 days. Please update to the latest version." It was seen on 2026-12-14, so the build expires about 2026-12-20. After that this build may stop starting. The ring_slot.rs offsets are tied to this build.

## Not verified

The check itself: a ring-row call rings a drawn DM row, with a screenshot. It needs Discord Phoenix logged in on this machine. The nearest evidence is still F47a's live check (the call alone moved the ring to Shop within 1 s) and R30 run C (a written row id was drawn at the next pointer move over the list). Neither has a kept screenshot.

## Next

Once a person logs in to Discord Phoenix on this machine, and the build is updated if it has expired, rerun the same probe. The steps above are enough to rebuild it.
