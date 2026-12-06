# TODO — open tasks, in order

Goal: Fork of Sunbird for vimcord: a slim, upstreamable key-binding API in the desktop runtime, plus vimcord as an ordinary Sunbird plugin (plugins/vimcord).

### Next

- [ ] **R2** Goal G1: plan the tasks toward the goal "use the sunbird app as if you're a user using the vimcord plugin. find issues and make it fully functional. make it clean and work as expected" and file each with plan add, its text starting "Goal G1:" — queued by goal G1; its TODO.md edit was left uncommitted and held F11's merge
- [ ] **F11a** (follow-up, high) vimcord: Page Up/Down jump with no smooth scroll (split into F11a1, F11a2) | files: crates/sigs/src/locate/page_scroll.rs, crates/runtime-desktop/src/page_jump.rs, crates/runtime-desktop/src/holds.rs, crates/runtime-desktop/src/lib.rs, crates/runtime/src/platform.rs, crates/sdk/src/lib.rs, crates/runtime-mobile/src/lib.rs, plugins/vimcord/src/lib.rs, scripts/dev-linux.sh, plugins/vimcord/README.md, plugins/vimcord/FEEL.md | after: F11
- [ ] **F11a2** (follow-up, high) vimcord: take the no-page-glide tweak in init (from F11a1) so j/k/u/d/gg/G pages jump; make scripts/dev-linux.sh check_list_jumps fail on a glide again; README.md and FEEL.md say pages jump. Check: vimcord-check prints 'jumped' for u and d and passes. | files: plugins/vimcord/src/lib.rs, scripts/dev-linux.sh, plugins/vimcord/README.md, plugins/vimcord/FEEL.md | after: F11a1
### Follow-ups

- [~] **F6** (follow-up, normal) Plugins can tell whether the message box has focus (a composer-focused query and event for wasm plugins), found by R1 in docs/research/vimcord-spike.md section c, so vimcord enters INSERT on a mouse click. | files: crates/runtime-desktop/src/composer.rs, wit/ui.wit | after: R1 BLOCKED: shelved: BLOCKED: Allow an agent to restart Discord Phoenix here; finding message-box focus needs a live test build (asked 2026-12-03 17:41)
- [ ] **B13** (follow-up, normal) Desktop current-place ids lag the open channel by up to a minute: Platform::here reads meta 'selected' through the immutable store, which sees only checkpointed writes. Read it through wal_meta (as place_names does) so ids and names agree. Check: unit test in wal_meta plus vimcord-check; a composer button's place matches the window title right after J. | files: crates/runtime-desktop/src/lib.rs, crates/runtime-desktop/src/place_names.rs

### Parked

- [ ] **F4** (follow-up, later) vimcord message keys via message actions: r reply, e edit, dd delete (with a confirm), yy copy, + react, as far as the plugin API allows; say in plugins/vimcord what it does not. Check: keymap tests for the new sequences pass; never test delete or edit against real messages. | files: plugins/vimcord/src/message.rs, plugins/vimcord/src/lib.rs | after: F3
- [ ] **F5** (follow-up, later) vimcord colors: a .theme.css built from nvim's or Omarchy's current theme, applied through phoenix themes, porting the logic of ~/repos/vimcord look.ts and themes.ts. Check: a unit test turns a sample palette into the expected CSS variables. | files: plugins/vimcord/src/look.rs, plugins/vimcord/src/lib.rs | after: F3
