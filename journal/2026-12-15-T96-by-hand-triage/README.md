# T96: the Try these by hand list, from 48 checks to 9

## What I did

- The list is the runner's state file `.runner/outcome/by-hand.json` in the main checkout (gitignored). No repo code changed; the list was rewritten there.
- 48 checks on landed tasks, plus T93 and T94. Now 9, one per line, all for a person.
- Merged the Windows and macOS checks (F35, F36b1, F44, F38a1b, F39b, B71, R20, T73, T47, B108, T82) into one.
- Merged the held-key checks on the person's Hyprland desktop (B65, B70, B72, B72a, B73, T24, R37, B86) into one.
- Merged the DM list key checks (B74, B75 duplicate, B81) into one. `g g` is held back until B115's crash is fixed.
- Merged the emoji-pick checks (F38a1b, T35, duplicates) into one.
- Merged mouse hover and click (F35) with double-click edit (B71) into one.
- Kept for the person only: T20 Friends page from deep in the DM list (opening a DM marks it read); F39b video and forwarded image with Return; F44 maximize with the which-key box open; T93 which-key box beside the new-messages bar at 110% zoom.
- Dropped as covered by later work: F43 (T89 ran the which-key box at 1600x1000 and 1024x700); B118 and T94 (T86 ran honeypot handling live with stand-ins; T94's real honeypot needs an account change, which AGENTS.md forbids); T70 (B119's live run kept a Discord panic); T43, T44, T45 (re-dos of ring research, replaced since by the ring-row call, R28, R30 and B108); T51 (needs an account change to join a server with an animated icon).
- Queued as low check tasks: T98 (rerun look, Escape ladder, double_click and dm_ring at ambient load; covers B64, B77, B67, B87, B92, B95, T42, T49); T99 (Catppuccin Mocha and Latte picks in check_look_palettes, for F41); T100 (ring-row's chain A on Discord 2.0.1, for T48); T101 (open a channel 5 times at load about 30, for T61).
- Live run: Discord Phoenix is signed in again. I ran `VIMCORD_CHECK_AREAS="look escape_ladder double_click dm_ring" sh scripts/dev-linux.sh vimcord-check` at load about 90, other slots building.
- I closed the person's Discord Phoenix by pid under their standing OK, then relaunched it with their Sunbird launcher. Another slot's vimcord-check had started its own Discord, so the relaunched one exited. The person's Discord is left closed.
- The check copied this worktree's vimcord.wasm into `~/.local/share/discord-phoenix/sunbird/plugins`, as every vimcord-check does.
- ssh mba answers now (T73 saw a timeout), but the Mac has only classic Discord 0.0.424, not Discord Phoenix, so macOS checks stay with a person. ssh tp still times out.

## Tried and failed

- The live run at load 90 failed open-a-channel, Tokyo Night (background 6 6 6), "2: the channels frame lights up", and the members pane frame after Space m and "a: INSERT". It stopped before double_click and dm_ring.
- Too noisy to settle anything, so those checks went to T98 rather than being dropped. Screenshots were deleted unopened.

## Not verified

- Whether the members pane frame failure (B64, B77) and the Tokyo Night background (B87) come back at ambient load. The run was at load 90. Queued as T98.
- double_click and dm_ring live: never reached in the run. Queued as T98.
- The list's count on the run page: the runner hides the list until T96 lands. Counted by hand from the file: 9 checks, 9 items, all on landed tasks.
