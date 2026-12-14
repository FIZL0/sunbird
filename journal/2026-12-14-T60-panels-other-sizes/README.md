# T60: the which-key boxes at other window sizes and on Discord 2.0.1 (2026-12-14)

Outcome: the which-key boxes now fit their key hints at 1024x600, 1024x700 and 1280x800. Ctrl-u now undoes Ctrl-d in the ? box. The fix is in `crates/runtime-desktop/src/which_key.rs`. Discord 2.0.1 at 1280x800 passed the keys_page check with the fix: "vimcord-check passed: no panic, every key had its effect."

The second session ran on 2026-12-14, after a person signed Discord Phoenix in on this machine (omarchy-desktop). The first session below could not run the live check because Discord was logged out.

Second session (2026-12-14)

Runs were headless, with `VIMCORD_CHECK_AREAS=keys_page scripts/dev-linux.sh vimcord-check` and `VIMCORD_CHECK_W` and `VIMCORD_CHECK_H` set. Discord was the installed 2.0.100825 unless noted.

- 1600x1000: every which-key box step passed (Space, g, z, `]`, `[`, `y`, Space v, Backspace, ?). One step failed: "Ctrl-d left the ? box as it was: it did not scroll." At 1000 px tall the ? column (34 lines) fits whole. Its border shows no "↓ more", so Ctrl-d rightly does nothing. The check assumes a column taller than the box. Check script issue, filed as B103.
- 1024x700: every box step passed, and Ctrl-d and Ctrl-u scrolled the ? box. One step failed: "Down with Space waiting reached Discord: the message list moved." But the step's own watch counted 0 changes, and screenshots before and after Down show the same list. At 1024 wide the Space box covers part of the check's fixed list patch (CHECK_LIST 340,90 560x480, made for 1280 wide). Check script issue, also in B103.
- Real bug found at 1024x700: the ? box's bottom-border hints ("↑ 9 <esc> close ? close <c-d>/<c-u> scroll") were wider than the box. They ran past its left side and were cut off at the window's right edge. At 1600x1000 they also stuck out a little past the left side.
- Fix: `Grid::fitting_hints` in `crates/runtime-desktop/src/which_key.rs` widens the box so its hints fit within the bottom border, clear of the rounded corners. When the column scrolls, it reserves room for both "↑ n" and "↓ n more" (n is the most lines out of view), so the box keeps its width while it scrolls. The width is still capped at the 50-character column. New unit test `the_hints_fit_within_the_bottom_border`. 17 which_key tests pass, and clippy is clean for the file.
- 1024x700 with the fix: the hints sit inside the box, at the top ("↓ 9 more ...") and after Ctrl-d ("↑ 9 ..."). The same B103 false failure on Down remains. Everything else passed.
- Discord 2.0.1 at 1280x800 with the fix: "vimcord-check passed: no panic, every key had its effect." The ? box's hints fit ("↑ 5 <esc> close ..."). This is Sunbird's pin. It was downloaded from Discord's public full.distro into the session scratchpad, and its sha256 1c12ce8e… matches the pin. The person's install was not touched.
- A spec review of the fix found a gap. On windows under about 700 px tall, with 10 or more lines out of view, `↑ 10 ↓ 10 more` plus the ? key hints need about 52 characters. That is past the 50-character cap, so the hints would overflow again. Fix: when the full hints would pass the widest box, the count below drops its "more" (`↓ 12`). The unit test `the_hints_fit_within_the_bottom_border` now checks every scroll of 34-, 60- and 150-line columns in windows from 200 to 1500 px tall.
- Live run at 1024x600 (2.0.100825) with that fix: the key hints fit, with short counts ("↓ 13 …", "↑ 11 ↓ 2 …", "↑ 1 ↓ 12 …"). But a new failure: "Ctrl-u did not bring the ? box back to its first lines." The cause is an older bug in `scrolled` in `which_key.rs`. With 21 lines in view, half a page is 10.5. Ctrl-d rounded 0 + 10.5 to 11. Ctrl-u rounded 11 - 10.5 = 0.5 to 1. It only shows with an odd number of lines in view. 1280x800 (30 lines) never has one. Fix: the step is rounded once, so half a page up undoes half a page down. New unit test `half_a_page_up_undoes_half_a_page_down`. 18 which_key tests pass, and clippy is clean.
- Rerun at 1024x600 with both fixes: Ctrl-d "the box shows other lines", Ctrl-u "the box is back at its first lines". The only failure was the B103 false failure on Down.

Screenshots showed private chats. They were looked at and then deleted. None are committed.

Not verified (this replaces the first session's list)

- 2.0.1 at sizes other than 1280x800. One 2.0.1 run was done, to keep the shared check lock free. The box code is the same for both builds.
- Windows and macOS. The box is Linux only.
- Widths under 430 px (from the first session).
- A clean pass of the whole keys_page area at 1600x1000, 1024x700 and 1024x600. This is blocked by the check-script false failures in B103.
- A column of 1000 or more lines (4-digit counts) could still overflow its key hints. No panel is near that.

First session (2026-12-14, Discord logged out)

Found: Discord Phoenix is logged out on this machine, so the live check could not run.

Next: a person logs in to Discord Phoenix on this machine, then reruns `VIMCORD_CHECK_AREAS=keys_page VIMCORD_CHECK_W=<w> VIMCORD_CHECK_H=<h> scripts/dev-linux.sh vimcord-check` at e.g. 1600x1000 and 1024x700, and with DISCORD_APP pointing at 2.0.1. 2.0.1 expires about 2026-12-17. T59 notes that discord.json now pins 2.0.101321.

T33 checked the `]`, `[` and `y` which-key boxes live only at 1280x800 on Discord 2.0.100825. T60 is to run them at other window sizes and on 2.0.1.

What I did:
- Ran `VIMCORD_CHECK_AREAS=keys_page VIMCORD_CHECK_W=1600 VIMCORD_CHECK_H=1000 scripts/dev-linux.sh vimcord-check` headless with the installed Discord. Discord opened on its login page ("Welcome back!", banner "This build expires in 6 days"), so opening a channel failed. Every which-key step failed with "left the window's bottom right as it was". The screenshots were deleted.
- Offline instead: added the unit test `the_widest_box_fits_every_window_from_430_px_wide` in crates/runtime-desktop/src/which_key.rs. The widest box (a 50-character column, frame included, about 416 px) plus its 8 px right margin fits every window width from 430 to 4000 px. From 1024 px wide it takes less than half the window. Heights were already covered by `the_view_follows_the_window_height` and `the_view_and_frame_fit_every_window_from_200_px`.
- `cargo test -p phoenix-runtime-desktop which_key`: 16 passed.
- No product code changed in this session.
