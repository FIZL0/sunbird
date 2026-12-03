# Vimcord spike (R1)

No product change. Each finding is marked **observed** (read in this repo's code, or seen in the
running client's binary) or **inferred** (a reasoned guess nobody ran).

## How this was checked, and what was not

- Phoenix desktop (`discord-phoenix`, AppImage build `0.1.0-dev.20261123`) was already running on
  this machine **without** the debug shell: `127.0.0.1:4242` did not answer. `scripts/dev-linux.sh`
  would have killed that session (`pkill -x discord-phoenix`) to relaunch with `SUNBIRD_DEVTOOLS=1`,
  and this run was unattended, so it was not restarted. **Nothing below was tried live.** No request
  was sent to any account.
- What was read instead: this repo, and `strings` over the mounted binary. Strings show which actions,
  commands and key names exist; they do not show which key maps to which action.
- The live checks are listed at the end, for F2's manual check.

## (a) Keys Phoenix desktop binds, and whether Sunbird can send them

Observed in the binary: named actions `nav::NextChannel`, `nav::PrevChannel`,
`nav::NextGuildOrTab`, `nav::PrevGuildOrTab`, `nav::JumpToFirstUnread`, `nav::NextUnread`,
`nav::NextMention`, `nav::PrevMention`, `nav::NavigateBack`, `nav::NavigateForward`,
`nav::JumpToGuild`, `nav::TogglePreviousGuild`, `nav::ToggleMembers`, `nav::QuickSwitcher` and
`quickswitcher::OpenQuickSwitcher`, `chat::ComposerEscape`, `chat::EditLastMessage`,
`chat::MessageFirst`/`MessageLast`, `chat::AutocompleteUp`/`Down`. Key name strings present (their pairing with actions is
inferred, e.g. `ctrl-k` with the quick switcher and `ctrl-t` with channel tabs, from names sitting
next to each other): `ctrl-k`/`cmd-k`, `ctrl-t`/`cmd-t`, `alt-up`, `alt-down`,
`ctrl-up`, `ctrl-down`, `ctrl-p`, `ctrl-n`, `secondary-*` (ctrl on Linux and Windows, cmd on macOS).
`nav::NextGuildOrTab` is documented in the binary as cycling tabs when tabs are on, else servers.

Observed in the repo: `crates/sigs/src/locate/dismiss_stack.rs` says Escape closes the top entry of
mana's dismiss stack before any keybinding runs.

Inferred (not verified): the usual Discord map applies: Alt+Up/Down previous/next channel,
Ctrl+Alt+Up/Down previous/next server, Alt+Shift+Up/Down unread channel, Ctrl+K quick switcher.
Scrolling has no named action; it is probably GPUI's scroll view reacting to PageUp/PageDown/arrows
with the list focused, or the mouse wheel (`crates/runtime-desktop/src/wheel.rs` exists).

Can Sunbird send them? **No, there is no way to send a key today** (observed: no function in
`crates/runtime-desktop/src`, `wit/ui.wit` or `phoenix.d.ts` injects a key event). What Sunbird has
is the opposite direction: reading keys. The Linux hook in `shortcuts.rs` sits on libwayland-client
and libxcb *before* GPUI, so a send-key function could feed a synthetic `wl_keyboard.key` (through
the same `KEYBOARD` dispatcher, with `MODIFIERS` set) or an xcb event into that path. Inferred:
that reaches GPUI exactly like a real key, as the hook already swallows real ones. macOS and
Windows would need their own routes (`crates/ui-desktop/src/{macos,windows}.rs`).

## (b) Selecting a channel or guild

Observed: libdiscord's command list includes `select_channel`, `list_guilds`, `list_channels`,
`list_private_channels`, `open_dm`, `ack`, `join_voice`, `send_message` and others (Command enum
names in the binary; `select_channel` takes one field, name not read). They run through
`client_commands::run` (`crates/runtime-desktop/src/client_commands.rs`), reachable as
`phoenix.discord.command(name, args)` (`phoenix.d.ts:1243`), `discord.command` in
`wit/discord.wit:91`, and `POST` on the debug shell (`command_route`, `lib.rs:1680`). Only commands that
finish on their first poll work; others return `CommandPending`.

Not observed, so open: whether `select_channel` changes what the **window shows**, or only the
client store the commands see. `Platform::here` on desktop reads `selected` from the store's
database (`lib.rs:931`), so the store does have a selected channel. There is no guild selection
command in the list: a guild is reached through its channel. Also `here()` returns `guild: None`
on desktop.

Other navigation seen in the repo: none. Nothing in `crates/runtime-desktop` opens a channel in
the UI (`channels.rs` draws rows, `server_list.rs` draws the rail).

Open question: `select_channel` may come back `CommandPending` (it may await the async runtime);
if so only the synthesized-key route works.

Plan note: F2's `files:` list in `plan/TODO.md` lacks `shortcuts.rs`, `platform.rs` and
`imports.rs`, which this report says it touches; F1 owns the first three, so F2 should run after F1.

Recommendation: F2 tries `select_channel` first (it needs no key synthesis and is already plumbed),
checks live that the window follows, and falls back to synthesized keys (a) for next/prev and the
quick switcher. Even if the window follows, `j`/`k` channel stepping needs the channel order, from
`list_channels`.

## (c) Can a plugin tell the message box has focus?

Observed: **no.** `wit/ui.wit` has `current-place` (channel and guild only), `insert-composer`
(text only), and no focus query or focus event. `phoenix.d.ts` has none either. The Linux hook
tracks `wl_keyboard` enter/leave state only as modifiers. `composer.rs` hooks the chat bar's render
for buttons and the gift button, which proves the render path is reachable, but exposes nothing.

Inferred: a clean way is a hook on the chat bar's render (as `composer.rs` does) that records
whether its text field has GPUI focus, or a hook on the focus handle's focus/blur, then offers
`composer-focused: func() -> bool` and an event. Mouse-click-to-INSERT needs the event; a query alone
only helps when a key arrives. Without it, vimcord can only enter INSERT on `i` and leave on Esc,
and would drift when the user clicks into the box.

Related: while the box has focus, plain keys must reach it. The key API (F1) therefore needs a
"typing" rule: pass plain keys through when the box is focused unless the plugin is in NORMAL
mode, which only the plugin knows. Plugin state is read on a worker thread today (see (d)), so the
consume/pass decision for plain keys has to be made synchronously from a table the plugin sets,
not by calling the plugin.

## (d) Plugin form and how shortcuts reach wasm plugins

Observed: wasm is the norm. `git ls-files plugins` shows 51 `src/lib.rs` plugins against one TS
plugin (`show-me-your-name/src/index.ts`). Wasm plugins are cdylib crates on `sunbird-sdk`
(`crates/sdk`, macro in `sdk-macros`), `#[sunbird_sdk::plugin(settings, grants, ...)]`, in the
workspace `plugins/Cargo.toml`, built by `cd plugins && cargo build --release --locked` (the gate).
Interfaces are `wit/*.wit`, one per grant. TS/QuickJS plugins use `phoenix.d.ts` and
`crates/runtime-desktop/src/js/ui.rs`. vimcord (F3) should be wasm.

Shortcut path, observed:
1. Plugin calls `add-shortcut(tag, shortcut)` (`wit/ui.wit:247`, record at `:85`: `key: string`,
   `ctrl`, `shift`, `alt`). Example: `plugins/collapse-channels/src/lib.rs:135`.
2. `imports.rs:2139 add_shortcut` upper-cases one alphanumeric char, **rejects it unless ctrl or alt**
   (`:2149`, error `invalid`), calls `Platform::add_shortcut(id, ShortcutSpec)`
   (`platform.rs:241`, `u8` key), and stores `(session, tag)` in `MOUNTS`.
3. Desktop's `add_shortcut` (`runtime-desktop/src/lib.rs:788`) calls `shortcuts::hold_wasm`.
4. `shortcuts.rs`, on GPUI's thread: the Linux hooks call `filter(evdev code, pressed, mods)`; it
   maps evdev codes to `A-Z`/`0-9` only (US QWERTY rows), and `take()` checks `KEYS`; a match is
   dropped before GPUI and queued to the `sunbird-shortcuts` worker (also on release/repeat via `HELD`).
5. The worker runs TS handlers (`js::ui::run_shortcut`) and calls `wasm_button_pressed(id)` for wasm,
   which sends `ui-handler.on-event(tag, press, place)` to the plugin (`imports.rs:2330`).

Limits that block vimcord, all observed:
- Only letters and digits, and only with ctrl or alt (rejected in two places: `imports.rs:2149`,
  `js/ui.rs:2031`; `wit/ui.wit:79` documents it). No Esc, space, `[`, arrows, punctuation, shift-only.
- The event carries no key and no modifiers: one `tag` per binding.
- Always consumed: no pass-through, and no way to turn a binding off per mode except
  removing/adding it (`Mounted` drop releases it).
- The handler runs asynchronously on a worker, so the decision cannot depend on plugin state.
- macOS and Windows have their own key hooks (`ui-desktop`, `inject/src/shortcuts.rs`); they must
  keep compiling.

## Files tasks should change

**F1, key API** (plain keys, consume or pass):
- `crates/ui-desktop/src/lib.rs`: `Shortcut` and `set_shortcut_handler` (key set beyond letters,
  no modifier requirement; macOS/Windows hooks in `macos.rs`, `windows.rs`).
- `crates/runtime-desktop/src/shortcuts.rs`: extend `filter` (evdev table: Esc, Space, punctuation,
  arrows; modifiers matched exactly); keep a synchronous per-key "consume" table, plugin-settable
  by mode; fix the one-key-per-binding limit; unit tests for matching and the consume decision.
- `crates/runtime/src/platform.rs` (`ShortcutSpec`), `crates/runtime/src/wasm/imports.rs`
  (`add_shortcut` check at `:2145-2151`, `pressed` should pass the key), `wit/ui.wit` (`shortcut`
  record and a key event in `ui-handler`), `crates/runtime-desktop/src/lib.rs:788`,
  `js/ui.rs:2004`, `crates/runtime/phoenix.d.ts:1681`, `crates/sdk/src/lib.rs`.

**F2, send-key and navigation**:
- New `crates/runtime-desktop/src/navigate.rs` (as planned): `select_channel` through
  `client_commands::run`, and a synthetic key injected at the hook in `shortcuts.rs` (`linux`
  module: `KEYBOARD`, `MODIFIERS`). Its small `pub` function there is the only edit to that file
  beyond F1's, so F2 waits on F1 or they share the file carefully.
- `wit/ui.wit` (`navigate`/`send-key` functions), `platform.rs` trait methods,
  `runtime/src/wasm/imports.rs`, `crates/runtime-desktop/src/lib.rs`, `phoenix.d.ts`.
- For (c), a focus query is a third piece: a small `composer-focused` function and event in
  `composer.rs` (render hook), `wit/ui.wit`, `platform.rs`. This is not yet in any task; it is
  filed as a follow-up.

**F3**: `plugins/vimcord/**` as a wasm crate (`plugins/Cargo.toml` and `Cargo.lock`).

## Live checks for F2 (debug shell, no account-mutating requests)

1. Start with `scripts/dev-linux.sh run` (ends the running Phoenix session) and read the token from
   `~/.local/share/discord-phoenix/sunbird/debug-shell-token`.
2. `list_guilds`, `list_channels`: reads only. Then `select_channel` for a channel already in the
   list and watch the window: does it follow?
3. Press Alt+Up/Alt+Down, Ctrl+K, Esc by hand and confirm the inferred map in (a).
4. Check the synthetic key reaches GPUI on Wayland and on X11.
