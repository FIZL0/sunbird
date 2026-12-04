# TODO — open tasks, in order

Goal: Fork of Sunbird for vimcord: a slim, upstreamable key-binding API in the desktop runtime, plus vimcord as an ordinary Sunbird plugin (plugins/vimcord).

### Next

- [ ] **T3** Next try at scripts/dev-linux.sh vimcord: build plugins/vimcord, install it into the dev data dir and relaunch Discord Phoenix with it, so a person can try the keys in one command (T1): another way, after it ended check skipped | files: scripts/dev-linux.sh, plugins/vimcord/FEEL.md
- [ ] **F8** Next try at plugins/vimcord, first version: a wasm plugin like plugins/example, on F1's plain-key add-shortcut and F2's send-key (F3): another way, after it ended check skipped | files: plugins/vimcord/**, plugins/Cargo.toml, plugins/Cargo.lock
- [ ] **F7** Next try at Send-key for plugins, wasm only: wit/ui.wit send-key: func(key: shortcut) -> result<_, ui-error> (F2): another way, after it ended check skipped | files: crates/runtime-desktop/src/shortcuts.rs, crates/runtime-desktop/src/lib.rs, crates/runtime/src/platform.rs, crates/runtime/src/wasm/imports.rs, wit/ui.wit, crates/sdk/src/lib.rs
### Follow-ups

- [~] **F6** (follow-up, normal) Plugins can tell whether the message box has focus (a composer-focused query and event for wasm plugins), found by R1 in docs/research/vimcord-spike.md section c, so vimcord enters INSERT on a mouse click. | files: crates/runtime-desktop/src/composer.rs, wit/ui.wit | after: R1 BLOCKED: shelved: BLOCKED: Allow an agent to restart Discord Phoenix here; finding message-box focus needs a live test build (asked 2026-12-03 17:41)

### Parked

- [ ] **F4** (follow-up, later) vimcord message keys via message actions: r reply, e edit, dd delete (with a confirm), yy copy, + react, as far as the plugin API allows; say in plugins/vimcord what it does not. Check: keymap tests for the new sequences pass; never test delete or edit against real messages. | files: plugins/vimcord/src/message.rs, plugins/vimcord/src/lib.rs | after: F3
- [ ] **F5** (follow-up, later) vimcord colors: a .theme.css built from nvim's or Omarchy's current theme, applied through phoenix themes, porting the logic of ~/repos/vimcord look.ts and themes.ts. Check: a unit test turns a sample palette into the expected CSS variables. | files: plugins/vimcord/src/look.rs, plugins/vimcord/src/lib.rs | after: F3
