# TODO — open tasks, in order

Goal: Fork of Sunbird for vimcord: a slim, upstreamable key-binding API in the desktop runtime, plus vimcord as an ordinary Sunbird plugin (plugins/vimcord).

### Next

### Follow-ups

- [~] **F6** (follow-up, normal) Plugins can tell whether the message box has focus (a composer-focused query and event for wasm plugins), found by R1 in docs/research/vimcord-spike.md section c, so vimcord enters INSERT on a mouse click. | files: crates/runtime-desktop/src/composer.rs, wit/ui.wit | after: R1 BLOCKED: shelved: BLOCKED: Allow an agent to restart Discord Phoenix here; finding message-box focus needs a live test build (asked 2026-12-03 17:41) — Goal G1: this is part of the goal (clicking the message box or any text field with the mouse stays NORMAL and swallows typing). Its block asks to restart Discord Phoenix; R2 on 2026-12-06 ran a test build in a headless sway while the person's Discord was not running, as vimcord-check does, so no restart of theirs is needed for that test. Headless sway has no pointer, so clicks could not be tested (swaymsg cursor presses did nothing). F6 stays blocked.
- [ ] **B34** (follow-up, normal) vimcord message keys say 'vimcord cannot read that message' on Linux 2.0.100825: rows drawn by the row helper (B29) get no message JSON, because rows::rendering's message::json (Discord's serde to_value on the row's Message) aborts Discord with 'memory allocation of 77309411344 bytes failed' on the second message, though the pointer holds the row's id and to_value's field offsets (id +0x1e8, channel +0x1f0) match. Find why (to_value no longer the row's serializer? a field it reads elsewhere?) or read the message another way, then serialize from the helper detour. Check: scripts/dev-linux.sh vimcord-check copies an ID on y i and runs y l, y y, r and g d. | files: crates/runtime-desktop/src/message.rs, crates/runtime-desktop/src/rows.rs, crates/runtime-desktop/src/accessories.rs, crates/sigs/src/locate/message.rs | after: B29 — your answer (DECIDE B34 landed only part of its work "vimcord message keys say 'vimcord cannot read that message' on Linux…" (what landed: sigs: enter the message serializer through its flag-setting ), and nothing is filed for what it left undone. What now? [File the rest as a task (recommended) / Start it again / Tick it done]): File the rest as a task

### Parked

- [ ] **F5** (follow-up, later) vimcord colors: a .theme.css built from nvim's or Omarchy's current theme, applied through phoenix themes, porting the logic of ~/repos/vimcord look.ts and themes.ts. Check: a unit test turns a sample palette into the expected CSS variables. | files: plugins/vimcord/src/look.rs, plugins/vimcord/src/lib.rs | after: F3
