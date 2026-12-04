# TODO — open tasks, in order

Goal: Fork of Sunbird for vimcord: a slim, upstreamable key-binding API in the desktop runtime, plus vimcord as an ordinary Sunbird plugin (plugins/vimcord).

### Next

- [ ] **B2** (follow-up, high) Send-key crashes Discord Phoenix on Wayland: pressing j with vimcord on panics the UI thread: 'cannot access a scoped thread local variable without calling set first' (scoped-tls), in phoenix_runtime_desktop::shortcuts dispatch_sent <- dispatch_queue_detour. Cause: dispatch_sent calls the wl_keyboard dispatcher before the original wl_display_dispatch_queue runs, so wayland-client's dispatch state (a scoped TLS it sets only inside its own dispatch) is not set. Fix: hand the sent keys to the dispatcher only from inside a real dispatch on that queue (e.g. hook the dispatcher and inject after a real event, woken by a wl_display.sync round trip), or another way that runs inside it; check dispatch_pending_detour and the X11 path for the same mistake. Check: scripts/dev-linux.sh vimcord-check (T4) passes with no panic and j scrolls; keep the F7 tests passing. Log of the crash: /tmp/sunbird-dev.log 2026-12-04T16:19:27. | files: crates/runtime-desktop/src/shortcuts.rs | after: T4 — T4's `scripts/dev-linux.sh vimcord-check` reproduces this crash with no person: on main 34430a6 it fails on the first j with the scoped thread local panic (k, sending Up, passed just before it; Space Space, sending Ctrl+K, also worked earlier). Headless tests must give Discord a keymap that has the sent key's code: with wtype's keymap ending at Space (57), vimcord's Up/Down (103/108) were silently dropped and nothing panicked; the check now fills wtype's keymap up to Down (108). Do not edit any file, do not commit.
### Follow-ups

- [~] **F6** (follow-up, normal) Plugins can tell whether the message box has focus (a composer-focused query and event for wasm plugins), found by R1 in docs/research/vimcord-spike.md section c, so vimcord enters INSERT on a mouse click. | files: crates/runtime-desktop/src/composer.rs, wit/ui.wit | after: R1 BLOCKED: shelved: BLOCKED: Allow an agent to restart Discord Phoenix here; finding message-box focus needs a live test build (asked 2026-12-03 17:41)

### Parked

- [ ] **F4** (follow-up, later) vimcord message keys via message actions: r reply, e edit, dd delete (with a confirm), yy copy, + react, as far as the plugin API allows; say in plugins/vimcord what it does not. Check: keymap tests for the new sequences pass; never test delete or edit against real messages. | files: plugins/vimcord/src/message.rs, plugins/vimcord/src/lib.rs | after: F3
- [ ] **F5** (follow-up, later) vimcord colors: a .theme.css built from nvim's or Omarchy's current theme, applied through phoenix themes, porting the logic of ~/repos/vimcord look.ts and themes.ts. Check: a unit test turns a sample palette into the expected CSS variables. | files: plugins/vimcord/src/look.rs, plugins/vimcord/src/lib.rs | after: F3
