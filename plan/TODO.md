# TODO — open tasks, in order

Goal: Fork of Sunbird for vimcord: a slim, upstreamable key-binding API in the desktop runtime, plus vimcord as an ordinary Sunbird plugin (plugins/vimcord).

### Next

- [ ] **T4** (follow-up, high) scripts/dev-linux.sh vimcord-check: test vimcord in live Discord Phoenix with no person at the keyboard. Start a headless sway (WLR_BACKENDS=headless, its own WAYLAND_DISPLAY, never the person's desktop: they may be gaming), launch Discord Phoenix in it with the dev loader and vimcord on (reuse launch/enable_plugin), send keys with wtype (j, k, G, gg, J, K, gt, gT, Space Space then Escape, i + text + Escape), and fail on any 'panicked' line in the log. Where it can, also check the effect (e.g. window title changes on J/K/gt). Why: the 2026-12-04 hands-on check crashed on the first j (see the bug task after this), and the F7 tests with fake objects missed it. Check: on today's main it must fail with the scoped thread local panic; say so in the commit. | files: scripts/dev-linux.sh, plugins/vimcord/FEEL.md
### Follow-ups

- [~] **F6** (follow-up, normal) Plugins can tell whether the message box has focus (a composer-focused query and event for wasm plugins), found by R1 in docs/research/vimcord-spike.md section c, so vimcord enters INSERT on a mouse click. | files: crates/runtime-desktop/src/composer.rs, wit/ui.wit | after: R1 BLOCKED: shelved: BLOCKED: Allow an agent to restart Discord Phoenix here; finding message-box focus needs a live test build (asked 2026-12-03 17:41)

### Parked

- [ ] **F4** (follow-up, later) vimcord message keys via message actions: r reply, e edit, dd delete (with a confirm), yy copy, + react, as far as the plugin API allows; say in plugins/vimcord what it does not. Check: keymap tests for the new sequences pass; never test delete or edit against real messages. | files: plugins/vimcord/src/message.rs, plugins/vimcord/src/lib.rs | after: F3
- [ ] **F5** (follow-up, later) vimcord colors: a .theme.css built from nvim's or Omarchy's current theme, applied through phoenix themes, porting the logic of ~/repos/vimcord look.ts and themes.ts. Check: a unit test turns a sample palette into the expected CSS variables. | files: plugins/vimcord/src/look.rs, plugins/vimcord/src/lib.rs | after: F3
