# TODO — open tasks, in order

Goal: Fork of Sunbird for vimcord: a slim, upstreamable key-binding API in the desktop runtime, plus vimcord as an ordinary Sunbird plugin (plugins/vimcord).

### Next
- [ ] **T1** scripts/dev-linux.sh vimcord: build plugins/vimcord, install it into the dev data dir and relaunch Discord Phoenix with it, so a person can try the keys in one command. Add plugins/vimcord/FEEL.md: a hand checklist (j/k scroll and move, gg/G, J/K channel, gt/gT server, Space Space quick switcher, i to type then Escape, Escape still closes popups, typing in the composer while in NORMAL). Check: sh -n scripts/dev-linux.sh; the vimcord subcommand prints usage without Discord installed. | files: scripts/dev-linux.sh, plugins/vimcord/FEEL.md | after: F3
- [ ] **D1** plugins/vimcord/README.md with the full keymap, and a short docs/vimcord-upstream.md describing the key API change (F1, F2) to offer as a Sunbird PR: what it adds, why, the files. The person submits it; never open it yourself. Check: every key the plugin binds is in the README. | files: plugins/vimcord/README.md, docs/vimcord-upstream.md | after: F3

### Follow-ups

- [~] **F6** (follow-up, normal) Plugins can tell whether the message box has focus (a composer-focused query and event for wasm plugins), found by R1 in docs/research/vimcord-spike.md section c, so vimcord enters INSERT on a mouse click. | files: crates/runtime-desktop/src/composer.rs, wit/ui.wit | after: R1 BLOCKED: shelved: BLOCKED: Allow an agent to restart Discord Phoenix here; finding message-box focus needs a live test build (asked 2026-12-03 17:41)
- [ ] **T2** (follow-up, low) Run vimcord keymap unit tests in the test gate: plugins/ builds std for wasm, so cargo test there fails on the host (duplicate lang item); run them via rustc --test plugins/vimcord/src/keymap.rs or a host-only crate | files: plugins/vimcord/**, scripts/**

### Parked

- [ ] **F4** (follow-up, later) vimcord message keys via message actions: r reply, e edit, dd delete (with a confirm), yy copy, + react, as far as the plugin API allows; say in plugins/vimcord what it does not. Check: keymap tests for the new sequences pass; never test delete or edit against real messages. | files: plugins/vimcord/src/message.rs, plugins/vimcord/src/lib.rs | after: F3
- [ ] **F5** (follow-up, later) vimcord colors: a .theme.css built from nvim's or Omarchy's current theme, applied through phoenix themes, porting the logic of ~/repos/vimcord look.ts and themes.ts. Check: a unit test turns a sample palette into the expected CSS variables. | files: plugins/vimcord/src/look.rs, plugins/vimcord/src/lib.rs | after: F3
