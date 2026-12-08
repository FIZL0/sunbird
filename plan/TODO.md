# TODO — open tasks, in order

Goal: Fork of Sunbird for vimcord: a slim, upstreamable key-binding API in the desktop runtime, plus vimcord as an ordinary Sunbird plugin (plugins/vimcord).

### Next

- [ ] **F31** vimcord: the members pane (4, and Space m) should toggle the member list and, in a DM, the user info / profile panel too; today it only shows/hides members and j/k there do nothing. Check: in a server Space m shows/hides the member list; in a DM it shows/hides the user profile panel; ? and the README say so; a host test pins it. | files: plugins/vimcord/src/keymap.rs, plugins/vimcord/src/press.rs, plugins/vimcord/README.md
### Follow-ups

- [~] **F6** (follow-up, normal) Plugins can tell whether the message box has focus (a composer-focused query and event for wasm plugins), found by R1 in docs/research/vimcord-spike.md section c, so vimcord enters INSERT on a mouse click. | files: crates/runtime-desktop/src/composer.rs, wit/ui.wit | after: R1 BLOCKED: shelved: BLOCKED: Allow an agent to restart Discord Phoenix here; finding message-box focus needs a live test build (asked 2026-12-03 17:41) — Goal G1: this is part of the goal (clicking the message box or any text field with the mouse stays NORMAL and swallows typing). Its block asks to restart Discord Phoenix; R2 on 2026-12-06 ran a test build in a headless sway while the person's Discord was not running, as vimcord-check does, so no restart of theirs is needed for that test. Headless sway has no pointer, so clicks could not be tested (swaymsg cursor presses did nothing). F6 stays blocked.
- [ ] **B63** (follow-up, low) vimcord: in the servers pane j/k only move Discord's ring, yet ? says '1 servers pane (j / k open the next / previous)'. Either make the keys page say what they do (j / k move, Return / l opens) or make j/k open the next/previous server (Ctrl+Alt+Down/Up) and update check-panels.sh's servers walk, which relies on 1 j Return. Check: a host test pins the servers pane's j/k sends and the BINDINGS row matches them. | files: plugins/vimcord/src/keymap.rs, scripts/dev-linux/check-panels.sh | after: B62

### Parked

- [ ] **F5** (follow-up, later) vimcord colors: a .theme.css built from nvim's or Omarchy's current theme, applied through phoenix themes, porting the logic of ~/repos/vimcord look.ts and themes.ts. Check: a unit test turns a sample palette into the expected CSS variables. | files: plugins/vimcord/src/look.rs, plugins/vimcord/src/lib.rs | after: F3
