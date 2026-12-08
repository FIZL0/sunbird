# TODO — open tasks, in order

Goal: Fork of Sunbird for vimcord: a slim, upstreamable key-binding API in the desktop runtime, plus vimcord as an ordinary Sunbird plugin (plugins/vimcord).

### Next

- [ ] **B62** vimcord: j/k do nothing in the channels pane (press 2, then j or k: the next/previous channel does not open, though ? says 'j / k open the next / previous'). Find why on the live Discord build and fix it. Check: in the channels pane j and k open the next and previous channel; a host test pins the keys sent. | files: plugins/vimcord/src/keymap.rs, plugins/vimcord/src/press.rs
- [ ] **R5** Watcher W1: New 'Check skipped' outcomes in sunbird: run agent-runner plan waiting --all; for each OUTCOME item whose text says 'Check skipped' and that no open task already names (grep agent-runner plan for its outcome id), queue one T task that adds a live step to scripts/dev-linux.sh vimcord-check (or the matching headless check) so that check runs unattended, ending its brief with 'then plan confirm <outcome id> with the run's result'. Queue nothing when there is none; never confirm an outcome yourself.. Look now, act on what needs it (queue tasks, notify), and say what you saw
### Follow-ups

- [~] **F6** (follow-up, normal) Plugins can tell whether the message box has focus (a composer-focused query and event for wasm plugins), found by R1 in docs/research/vimcord-spike.md section c, so vimcord enters INSERT on a mouse click. | files: crates/runtime-desktop/src/composer.rs, wit/ui.wit | after: R1 BLOCKED: shelved: BLOCKED: Allow an agent to restart Discord Phoenix here; finding message-box focus needs a live test build (asked 2026-12-03 17:41) — Goal G1: this is part of the goal (clicking the message box or any text field with the mouse stays NORMAL and swallows typing). Its block asks to restart Discord Phoenix; R2 on 2026-12-06 ran a test build in a headless sway while the person's Discord was not running, as vimcord-check does, so no restart of theirs is needed for that test. Headless sway has no pointer, so clicks could not be tested (swaymsg cursor presses did nothing). F6 stays blocked.
- [ ] **F28** (follow-up, low) runtime and vimcord: a Phoenix call that scrolls the chat list so message X's row sits at the top, middle or bottom (or tells where its row is drawn), so vimcord's zt/zz/zb are exact instead of F27's estimate from the row count. Check: unit test of the scroll amount from a row's place, and vimcord's cursor uses it; a vimcord-check step that zz leaves the cursor row near the list's middle | files: wit/ui.wit, crates/runtime/src/wasm/imports.rs, crates/runtime/src/platform.rs, crates/runtime-desktop/src/list_scroll.rs, crates/runtime-desktop/src/lib.rs, plugins/vimcord/src/cursor.rs | after: F27

### Parked

- [ ] **F5** (follow-up, later) vimcord colors: a .theme.css built from nvim's or Omarchy's current theme, applied through phoenix themes, porting the logic of ~/repos/vimcord look.ts and themes.ts. Check: a unit test turns a sample palette into the expected CSS variables. | files: plugins/vimcord/src/look.rs, plugins/vimcord/src/lib.rs | after: F3
