# TODO — open tasks, in order

Goal: Fork of Sunbird for vimcord: a slim, upstreamable key-binding API in the desktop runtime, plus vimcord as an ordinary Sunbird plugin (plugins/vimcord).

### Next

- [ ] **F26** vimcord: the original's TUI look from ~/repos/vimcord style.css and look.ts (system24, MIT), on by default with a setting to turn it off: bordered panels for servers, channels, messages and members with lazygit-style numbered labels 1-4 in their borders; the focused pane (the one 1-4, Tab or Ctrl-h/l picked) shows its border and label highlighted; the terminal's font; powerline arrows on the status bar with a Nerd Font. Colors stay in F5. Not the profile or menu popouts. Check: vimcord-check screenshot shows four labelled panels and the highlight follows 1 2 3 4; with the setting off Discord's layout is back; a unit test checks the generated CSS. | files: plugins/vimcord/src/look.rs, plugins/vimcord/src/status.rs, plugins/vimcord/src/lib.rs, plugins/vimcord/README.md
- [ ] **T11** Live recheck of skipped vimcord checks: run scripts/dev-linux.sh vimcord-check with the person's Discord Phoenix closed (allowed) and restarted after; cover F9 mode bar and k/gg, F20 caret in NORMAL, F4/B29 r yy yl yi gd on the message cursor, F13 a DM's name on the bar, F15 the menu entry launching vimcord, F11 no mid-scroll frame after d. Post nothing, change no account settings. Check: each step passes or files a bug.
### Follow-ups

- [~] **F6** (follow-up, normal) Plugins can tell whether the message box has focus (a composer-focused query and event for wasm plugins), found by R1 in docs/research/vimcord-spike.md section c, so vimcord enters INSERT on a mouse click. | files: crates/runtime-desktop/src/composer.rs, wit/ui.wit | after: R1 BLOCKED: shelved: BLOCKED: Allow an agent to restart Discord Phoenix here; finding message-box focus needs a live test build (asked 2026-12-03 17:41) — Goal G1: this is part of the goal (clicking the message box or any text field with the mouse stays NORMAL and swallows typing). Its block asks to restart Discord Phoenix; R2 on 2026-12-06 ran a test build in a headless sway while the person's Discord was not running, as vimcord-check does, so no restart of theirs is needed for that test. Headless sway has no pointer, so clicks could not be tested (swaymsg cursor presses did nothing). F6 stays blocked.
- [ ] **T12** (follow-up, low) vimcord-check's 'd after u' step (check-scroll.sh) is flaky on Linux 2.0.100825: in T10's first run 'u after G' jumped (4 changes) but 'd after u' saw 0 changes and failed; the next run passed. Find what it races (the list still settling after u's jump?) and make the step wait for that, not longer. Check: scripts/dev-linux.sh vimcord-check passes the scroll steps three runs in a row. | files: scripts/dev-linux/check-scroll.sh

### Parked

- [ ] **F5** (follow-up, later) vimcord colors: a .theme.css built from nvim's or Omarchy's current theme, applied through phoenix themes, porting the logic of ~/repos/vimcord look.ts and themes.ts. Check: a unit test turns a sample palette into the expected CSS variables. | files: plugins/vimcord/src/look.rs, plugins/vimcord/src/lib.rs | after: F3
