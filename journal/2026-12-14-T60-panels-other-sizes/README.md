# T60: the which-key panels at other window sizes and on Discord 2.0.1 (2026-12-14)

Found: Discord Phoenix is logged out on this machine, so the live check could not run.

Next: a person logs in to Discord Phoenix on this machine, then reruns `VIMCORD_CHECK_AREAS=keys_page VIMCORD_CHECK_W=<w> VIMCORD_CHECK_H=<h> scripts/dev-linux.sh vimcord-check` at e.g. 1600x1000 and 1024x700, and with DISCORD_APP pointing at 2.0.1. 2.0.1 expires about 2026-12-17. T59 notes that discord.json now pins 2.0.101321.

T33 checked the `]`, `[` and `y` which-key boxes live only at 1280x800 on Discord 2.0.100825. T60 is to run them at other window sizes and on 2.0.1.

What I did:
- Ran `VIMCORD_CHECK_AREAS=keys_page VIMCORD_CHECK_W=1600 VIMCORD_CHECK_H=1000 scripts/dev-linux.sh vimcord-check` headless with the installed Discord. Discord opened on its login page ("Welcome back!", banner "This build expires in 6 days"), so opening a channel failed. Every which-key step failed with "left the window's bottom right as it was". The screenshots were deleted.
- Offline instead: added the unit test `the_widest_box_fits_every_window_from_430_px_wide` in crates/runtime-desktop/src/which_key.rs. The widest box (a 50-character column, frame included, about 416 px) plus its 8 px right margin fits every window width from 430 to 4000 px. From 1024 px wide it takes less than half the window. Heights were already covered by `the_view_follows_the_window_height` and `the_view_and_frame_fit_every_window_from_200_px`.
- `cargo test -p phoenix-runtime-desktop which_key`: 16 passed.
- No product code changed.

**Not verified**
- The which-key boxes (Space, g, z, `]`, `[`, `y`, Space v, ?) live at any size other than 1280x800, and on Discord 2.0.1. Both need Discord Phoenix logged in on this machine, as in T41 and T59.
- Windows and macOS. The box is Linux only.
- Widths under 430 px. The box's left edge would go past the window's. Not checked. Discord's own minimum window width is likely larger.
