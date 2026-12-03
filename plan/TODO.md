# TODO — open tasks, in order

Goal: Fork of Sunbird for vimcord: a slim, upstreamable key-binding API in the desktop runtime, plus vimcord as an ordinary Sunbird plugin (plugins/vimcord).

### Next
- [ ] **R1** Spike for vimcord, no product change. Find out: (a) which keys Phoenix desktop already binds (next/prev channel, quick switcher, scroll, Esc, jump to unread) and whether Sunbird can send them; (b) whether discord.command (libdiscord; 'hello' lists commands) or anything in crates/runtime-desktop can select a channel or guild; (c) whether a plugin can tell the message box has focus (to enter INSERT on a mouse click); (d) the plugin form now: TS/QuickJS vs Rust wasm (wit/, plugins/*/src/lib.rs), and how the existing shortcut API (crates/runtime-desktop/src/shortcuts.rs, wit/ui.wit add-shortcut) reaches wasm plugins. Use scripts/dev-linux.sh and the debug shell on 127.0.0.1:4242 against the installed Phoenix; never send account-mutating requests. End with the files tasks 2 and 3 (key API, send-key/navigation API) should change. Check: docs/research/vimcord-spike.md answers a-d with what was observed vs inferred. | files: docs/research/vimcord-spike.md
