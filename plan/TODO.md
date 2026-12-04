# TODO — open tasks, in order

Goal: Fork of Sunbird for vimcord: a slim, upstreamable key-binding API in the desktop runtime, plus vimcord as an ordinary Sunbird plugin (plugins/vimcord).

### Next

- [ ] **B7** (follow-up, high) vimcord: keys typed in NORMAL still reach the message box. NORMAL holds only i j k g G J K t T Space, so any other letter, digit, punctuation or Shift+letter types into Discord's message box (focused by default). Fix: in NORMAL hold every printable key (a-z, A-Z, 0-9, punctuation, Shift variants) and drop the unbound ones; Escape, Enter, Tab, arrows and Ctrl/Alt chords stay passed through. INSERT unchanged. Check: keymap unit test that an unbound key in NORMAL is held and does nothing; scripts/dev-linux.sh vimcord-check types 'xyz123;' in NORMAL and the screenshot shows the message box still empty, then i + text still types. | files: plugins/vimcord/src/keymap.rs, plugins/vimcord/src/lib.rs, plugins/vimcord/host-tests/src/lib.rs, scripts/dev-linux.sh, plugins/vimcord/README.md
### Follow-ups

- [~] **F6** (follow-up, normal) Plugins can tell whether the message box has focus (a composer-focused query and event for wasm plugins), found by R1 in docs/research/vimcord-spike.md section c, so vimcord enters INSERT on a mouse click. | files: crates/runtime-desktop/src/composer.rs, wit/ui.wit | after: R1 BLOCKED: shelved: BLOCKED: Allow an agent to restart Discord Phoenix here; finding message-box focus needs a live test build (asked 2026-12-03 17:41)
- [ ] **F13** (follow-up, normal) Let wasm plugins read the open channel's and server's names (current-place gives only ids), then show them on the right of vimcord's status bar | files: wit/types.wit, wit/ui.wit, crates/runtime/src/wasm/imports.rs, crates/runtime/src/platform.rs, crates/runtime-desktop/src/lib.rs, plugins/vimcord/src/lib.rs | after: F10

### Parked

- [ ] **F4** (follow-up, later) vimcord message keys via message actions: r reply, e edit, dd delete (with a confirm), yy copy, + react, as far as the plugin API allows; say in plugins/vimcord what it does not. Check: keymap tests for the new sequences pass; never test delete or edit against real messages. | files: plugins/vimcord/src/message.rs, plugins/vimcord/src/lib.rs | after: F3
- [ ] **F5** (follow-up, later) vimcord colors: a .theme.css built from nvim's or Omarchy's current theme, applied through phoenix themes, porting the logic of ~/repos/vimcord look.ts and themes.ts. Check: a unit test turns a sample palette into the expected CSS variables. | files: plugins/vimcord/src/look.rs, plugins/vimcord/src/lib.rs | after: F3
