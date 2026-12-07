# TODO — open tasks, in order

Goal: Fork of Sunbird for vimcord: a slim, upstreamable key-binding API in the desktop runtime, plus vimcord as an ordinary Sunbird plugin (plugins/vimcord).

### Next

- [ ] **T11** Live recheck of skipped vimcord checks: run scripts/dev-linux.sh vimcord-check with the person's Discord Phoenix closed (allowed) and restarted after; cover F9 mode bar and k/gg, F20 caret in NORMAL, F4/B29 r yy yl yi gd on the message cursor, F13 a DM's name on the bar, F15 the menu entry launching vimcord, F11 no mid-scroll frame after d. Post nothing, change no account settings. Check: each step passes or files a bug.
### Follow-ups

- [~] **F6** (follow-up, normal) Plugins can tell whether the message box has focus (a composer-focused query and event for wasm plugins), found by R1 in docs/research/vimcord-spike.md section c, so vimcord enters INSERT on a mouse click. | files: crates/runtime-desktop/src/composer.rs, wit/ui.wit | after: R1 BLOCKED: shelved: BLOCKED: Allow an agent to restart Discord Phoenix here; finding message-box focus needs a live test build (asked 2026-12-03 17:41) — Goal G1: this is part of the goal (clicking the message box or any text field with the mouse stays NORMAL and swallows typing). Its block asks to restart Discord Phoenix; R2 on 2026-12-06 ran a test build in a headless sway while the person's Discord was not running, as vimcord-check does, so no restart of theirs is needed for that test. Headless sway has no pointer, so clicks could not be tested (swaymsg cursor presses did nothing). F6 stays blocked.
- [ ] **T10** (follow-up, low) vimcord-check's '1 k Return: a folder Return opened closes again' step (added by T9) fails on Linux 2.0.100825: after '1 j Return' opened the server below a folder, '1 k Return' changed the window title, so k did not land back on the open folder's header (opening a server likely moves the ring to it, or k stops on a server inside the opened folder). Make the step put the ring back on the folder it opened (or check the folder's look, not the title). Seen in B34's check run on 2026-12-07, which started in a server just below a folder. Check: scripts/dev-linux.sh vimcord-check passes the servers-pane steps. | files: scripts/dev-linux/check-panels.sh

### Parked

- [ ] **F5** (follow-up, later) vimcord colors: a .theme.css built from nvim's or Omarchy's current theme, applied through phoenix themes, porting the logic of ~/repos/vimcord look.ts and themes.ts. Check: a unit test turns a sample palette into the expected CSS variables. | files: plugins/vimcord/src/look.rs, plugins/vimcord/src/lib.rs | after: F3
