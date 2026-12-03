# TODO — open tasks, in order

Goal: Fork of Sunbird for vimcord: a slim, upstreamable key-binding API in the desktop runtime, plus vimcord as an ordinary Sunbird plugin (plugins/vimcord).

### Next
- [ ] **D1** plugins/vimcord/README.md with the full keymap, and a short docs/vimcord-upstream.md describing the key API change (F1, F2) to offer as a Sunbird PR: what it adds, why, the files. The person submits it; never open it yourself. Check: every key the plugin binds is in the README. | files: plugins/vimcord/README.md, docs/vimcord-upstream.md | after: F3
- [ ] **F3** plugins/vimcord, first version: a wasm plugin like plugins/example, on F1's plain-key add-shortcut and F2's send-key. The plugin keeps the mode itself (no focus check yet). NORMAL holds i, j, k, g, G, J, K, t, T, Space; Esc is not held, so it still closes popups. i drops those and holds only Escape (INSERT). Escape in INSERT goes back to NORMAL, re-holds the keys, and forwards Escape with send-key. j/k send Down/Up, gg/G send Home/End, J/K send Alt+Down/Alt+Up (channel), gt/gT send Ctrl+Alt+Down/Up (server), Space Space sends Ctrl+K and switches to INSERT so the person can type in the quick switcher. A pending prefix (g, Space) clears on any other held key; no timeout, counts, which-key or status line. Put the keymap in a pure step(mode, pending, key) -> actions function. Port the ideas of ~/repos/vimcord keymap.ts and mode.ts, not its DOM code. Check: unit tests of step (gg, gt, gT, Space Space, i then Escape, an unknown key clearing the prefix); the plugin builds in plugins/. | files: plugins/vimcord/**, plugins/Cargo.toml, plugins/Cargo.lock | after: F1, F2

### Follow-ups

- [~] **F6** (follow-up, normal) Plugins can tell whether the message box has focus (a composer-focused query and event for wasm plugins), found by R1 in docs/research/vimcord-spike.md section c, so vimcord enters INSERT on a mouse click. | files: crates/runtime-desktop/src/composer.rs, wit/ui.wit | after: R1 BLOCKED: shelved: BLOCKED: Allow an agent to restart Discord Phoenix here; finding message-box focus needs a live test build (asked 2026-12-03 17:41)

### Parked

- [ ] **F4** (follow-up, later) vimcord message keys via message actions: r reply, e edit, dd delete (with a confirm), yy copy, + react, as far as the plugin API allows; say in plugins/vimcord what it does not. Check: keymap tests for the new sequences pass; never test delete or edit against real messages. | files: plugins/vimcord/src/message.rs, plugins/vimcord/src/lib.rs | after: F3
- [ ] **F5** (follow-up, later) vimcord colors: a .theme.css built from nvim's or Omarchy's current theme, applied through phoenix themes, porting the logic of ~/repos/vimcord look.ts and themes.ts. Check: a unit test turns a sample palette into the expected CSS variables. | files: plugins/vimcord/src/look.rs, plugins/vimcord/src/lib.rs | after: F3
