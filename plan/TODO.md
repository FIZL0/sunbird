# TODO — open tasks, in order

Goal: Fork of Sunbird for vimcord: a slim, upstreamable key-binding API in the desktop runtime, plus vimcord as an ordinary Sunbird plugin (plugins/vimcord).

### Next

- [ ] **F10** (follow-up, high) Bottom status bar for plugins, upstreamable: a new mount slot 'status-bar', a full-width strip along the bottom of the Discord Phoenix window (like nvim's lualine) that a plugin fills with text segments (left and right). Today plugins can only mount buttons in composer-actions, account-actions, header-actions, server-list (crates/runtime/src/wasm/imports.rs mount), so vimcord's mode shows inside the message box row. Then move vimcord's status line there: left the mode (-- NORMAL -- / -- INSERT --, lualine-style mode color block), then any pending prefix (g, Space), right the current server / channel name if current-place gives it. Drop the composer-actions button. Keep Windows/macOS compiling (slot refused there). Check: cargo test in the gate; scripts/dev-linux.sh vimcord-check screenshots show the bar along the window bottom, not by the message box, with the mode changing on i and Escape; update README.md and FEEL.md. | files: wit/ui.wit, crates/sdk/src/lib.rs, crates/runtime/src/wasm/imports.rs, crates/runtime/src/platform.rs, crates/runtime-desktop/src/lib.rs, crates/ui-desktop/src/lib.rs, plugins/vimcord/src/lib.rs, plugins/vimcord/README.md, plugins/vimcord/FEEL.md, scripts/dev-linux.sh
### Follow-ups

- [~] **F6** (follow-up, normal) Plugins can tell whether the message box has focus (a composer-focused query and event for wasm plugins), found by R1 in docs/research/vimcord-spike.md section c, so vimcord enters INSERT on a mouse click. | files: crates/runtime-desktop/src/composer.rs, wit/ui.wit | after: R1 BLOCKED: shelved: BLOCKED: Allow an agent to restart Discord Phoenix here; finding message-box focus needs a live test build (asked 2026-12-03 17:41)

### Parked

- [ ] **F4** (follow-up, later) vimcord message keys via message actions: r reply, e edit, dd delete (with a confirm), yy copy, + react, as far as the plugin API allows; say in plugins/vimcord what it does not. Check: keymap tests for the new sequences pass; never test delete or edit against real messages. | files: plugins/vimcord/src/message.rs, plugins/vimcord/src/lib.rs | after: F3
- [ ] **F5** (follow-up, later) vimcord colors: a .theme.css built from nvim's or Omarchy's current theme, applied through phoenix themes, porting the logic of ~/repos/vimcord look.ts and themes.ts. Check: a unit test turns a sample palette into the expected CSS variables. | files: plugins/vimcord/src/look.rs, plugins/vimcord/src/lib.rs | after: F3
