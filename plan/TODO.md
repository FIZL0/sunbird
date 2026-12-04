# TODO — open tasks, in order

Goal: Fork of Sunbird for vimcord: a slim, upstreamable key-binding API in the desktop runtime, plus vimcord as an ordinary Sunbird plugin (plugins/vimcord).

### Next

- [ ] **F9** vimcord: show the mode, and stop k and gg editing the message box. In live Discord Phoenix on Wayland, NORMAL k sends Up, so with the message box focused (Discord's default) it opens the last message for editing. gg sends Home, so it jumps to the start of the typed text. Nothing shows the mode either. Fix: (1) a minimal LazyVim-style status line: a button in the composer-actions slot (or a user panel if that reads better) showing -- NORMAL -- or -- INSERT -- and any pending prefix (g, Space), redrawn on every mode or prefix change. Pressing it toggles the mode. (2) In NORMAL, send keys that act on the message list even when the message box has focus, not on the text: e.g. j/k as PageDown/PageUp or whatever really scrolls in Phoenix. gg/G must not move the text cursor. Check what each key really does in Phoenix. Check: cargo test -p vimcord-host-tests; extend scripts/dev-linux.sh vimcord-check to grim a screenshot after each step and look at them: the mode shows and changes, k never opens an edit, gg never moves the cursor. Update README.md and FEEL.md. | files: plugins/vimcord/src/lib.rs, plugins/vimcord/src/keymap.rs, plugins/vimcord/README.md, plugins/vimcord/FEEL.md, plugins/vimcord/host-tests/src/lib.rs, scripts/dev-linux.sh
### Follow-ups

- [~] **F6** (follow-up, normal) Plugins can tell whether the message box has focus (a composer-focused query and event for wasm plugins), found by R1 in docs/research/vimcord-spike.md section c, so vimcord enters INSERT on a mouse click. | files: crates/runtime-desktop/src/composer.rs, wit/ui.wit | after: R1 BLOCKED: shelved: BLOCKED: Allow an agent to restart Discord Phoenix here; finding message-box focus needs a live test build (asked 2026-12-03 17:41)

### Parked

- [ ] **F4** (follow-up, later) vimcord message keys via message actions: r reply, e edit, dd delete (with a confirm), yy copy, + react, as far as the plugin API allows; say in plugins/vimcord what it does not. Check: keymap tests for the new sequences pass; never test delete or edit against real messages. | files: plugins/vimcord/src/message.rs, plugins/vimcord/src/lib.rs | after: F3
- [ ] **F5** (follow-up, later) vimcord colors: a .theme.css built from nvim's or Omarchy's current theme, applied through phoenix themes, porting the logic of ~/repos/vimcord look.ts and themes.ts. Check: a unit test turns a sample palette into the expected CSS variables. | files: plugins/vimcord/src/look.rs, plugins/vimcord/src/lib.rs | after: F3
