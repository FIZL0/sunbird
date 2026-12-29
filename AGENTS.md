# AGENTS.md

Phoenix Unlock patches Phoenix, Discord's native Rust client, and runs plugins inside it. The mobile target is build 356.7 Alpha (`versionCode` 356207). "Phoenix" is Discord's client; the runtime, crates, and plugin global are all named `phoenix`.

This file holds the rules; the facts are in `docs/reference.md`. Read the section under "Look it up" before changing what it covers. Every fact there cost someone hours to learn.

## Look it up

Print a section with `agent-runner plan "<section>"`, or open `docs/reference.md`.

- "Layout": what each crate, script and doc is, the plugin manifest and grants, the plugin test harness and live tests.
- "Building": Linux, Windows, iOS, macOS and site builds, release channels, Discord pins and channel switches.
- "Fast loop": dev scripts, hot reload, the debug shell, `sigscan`, trying a circus build.
- "Code style" and "Replies": the rules below in full, with examples and reasons.
- "Review": Gerrit upload and submit, circus checks, the prerelease branch.
- "Testing on a phone": adb, logs, tapping views.
- "Host facts": Phoenix internals (hooks, threads, frames, gateway, UI, stores) on Android, macOS and Windows.

## Hard rules

- Credentials: Phoenix's HTTP requests cross `GuestHost.invoke` carrying the user's `authorization` header. Never log, print, or save invoke frames, dispatch frames, or request headers. Filter before writing anything to disk and delete any capture that holds a token (`discord.rs` keeps session headers in memory only).
- Secrets in logs: plugin settings of `type: "secret"` are scrubbed from every console line by `console.rs`. Any new credential-bearing setting must use that type.
- Privacy: screenshots and logs from owners' phones show private chats, emails, and accounts. Never quote them in commits or replies, never commit them, and delete them after use.
- Real accounts: never send account-mutating requests (friend adds, settings PATCHes, guild joins) to test something. Test `phoenix.discord` writes against paths that return 404, and never inject fake messages into real channels.
- Signing: every APK from the patcher CLI, the site, or the in-app updater is signed with `crates/patcher/keys/` (linked by the runtime through patcher), v2 and v3, with the rotation proof from the old Valenced test key in v3 so builds install over each other without losing login. apksigner rejects the v2 signer for not being the lineage's oldest key, but Android 8 and 14 install it. Never add the old private key; read `keys/README.md` before touching signing.
- Plugin API lives in Rust: UI ops, patch targets, settings pages, stores, and HTTP live in the crates and reach plugins through `phoenix` (JavaScript) or the `sunbird:plugin` WIT interface (WebAssembly). Bundled plugins are Rust compiled to WebAssembly against `sunbird-sdk`, the repository takes only Rust plugins (JavaScript is for plugins people keep or share themselves), and both stay thin, with no JS prelude in the runtime.
- Typed boundaries: plugins get opaque handles (`phoenix.gateway.messageCreate`), not raw strings like `"MESSAGE_CREATE"`. Read event, prop, and handler lists live from the binary instead of hand-maintained list files. The one exception is `enum event` in `wit/gateway.wit`, the events whose payloads the SDK types. The host still checks each against the live registry when a plugin subscribes, and `subscribe-raw` reaches the rest by registry name.
- No committed build output: `web/plugins/lib*.so` and `web/pkg/` are built by `scripts/site.nu`, plugin bundles by `web/tools/bundle-plugins.ts`. The Frida gadgets in `web/plugins/frida-*` are the one exception (kept for x86 WSA debugging).
- Test on a device before pushing: a clean build proves nothing about the bridge.
- Plugin versions: clients update a plugin only when its `version` is newer, so bump it with every change that should ship.
- Live Phoenix tests use Microcord as the only backend (`scripts/microcord/`). Never log or publish its temporary profile. A new step on the real client goes in `plugin-harness live` (`src/live.rs`), not the Nix test script.
- Debug shell: it answers anyone on loopback and `/eval` runs JS with the Discord session, so leave it off outside development. Before `dev.ps1 -Change <n>`, read the change's diff, `build.rs`, `Cargo.lock` and `nix/` included: it runs the contributor's code with your Discord session.
- Phones: install over `com.discord` with `adb install-multiple -r` so login survives. Tap by bounds from `uiautomator dump`, never guessed coordinates. Never enter passwords, remove test plugins and files you add, ask before installing over another owner's build, and never block for minutes on log lines that need live chat traffic.
- Discord pins: pin a build only after `sigscan check` passes on it. A new pin that drops a build out of `previous` adds it to `loaders` in the same change (see "Building").
- Hooks: install from the loader's constructor, and pass Thumb targets with bit 0 set. Never send UI ops from the main thread. After a Discord update, check the files under "Hooks and update risks" and compare each hooked entry's stack reads with its detour (see "Host facts").
- Windows UI: `ShellExecuteW`, message boxes and the file picker always run off Discord's UI thread (they pump window messages, which re-enters GPUI).
- A Discord pin's `version` must be what its executable reports.
- Agent turns: iterate with `dev-fast` and keep `-Release` for final verification; batch reads, edits and shell steps; use compiled `sigscan` or `phoenix.native`, never Python loops or regexes over `Discord.exe`'s `.text`; give high-effort subagents only hard reverse-engineering, with exact paths and build env.
- lldb on macOS: never set `process handle SIGTRAP -p true`, which kills Discord.
- Before decompiling, read `docs/phoenix-356207.md` or `.json`, and the decompiled host before guessing or bisecting.
- Review: changes to `sunbird-tools/sunbird` land through Gerrit, never a direct GitHub push; fixes for the current release go to `main` and next-release features to `prerelease`, neither is reset or cherry-picked, and only sunbird-owners upload merge commits; leave Auto-Submit off changes that must land signed.

## Agent notes

- This fork exists to build vimcord (Vim keys for Discord) on Phoenix desktop: a slim, upstreamable key API in the runtime, and vimcord as an ordinary plugin in `plugins/vimcord`. Keep runtime changes small and in Sunbird's style so they can go upstream as one PR.
- Never open issues or PRs on `sunbird-tools/sunbird` (upstream); the person submits upstream PRs. Commits carry no Co-authored-by trailer.
- Gate (agent-runner `[run] test`): `cargo test --locked --workspace`, then `cargo build --release --locked` inside `plugins/` (its own wasm workspace, nightly via `plugins/rust-toolchain.toml`). Quick subset: `cargo test -p phoenix-ui-desktop -p phoenix-runtime -p phoenix-runtime-desktop`.
- Desktop runtime: `crates/runtime-desktop/src` (`shortcuts.rs`, `js/ui.rs`); plugin API types `crates/runtime/phoenix.d.ts`; wasm plugin interface `wit/*.wit`; Linux dev loop `scripts/dev-linux.sh`; its vimcord and vimcord-check commands are in `scripts/dev-linux/`, with vimcord-check's steps in `check-<area>.sh` files there.
- Windows-only code compiles only in CI's Windows job; keep `cfg` arms for Windows and macOS compiling.

## Style rules

- Rust: edition 2024, 3-space indent, width 100. Run nightly rustfmt on touched files only or match by hand; never stable rustfmt or `cargo fmt`; no formatting churn outside touched hunks.
- Lints: clippy pedantic and nursery, `unsafe_op_in_unsafe_fn` denied. Keep clippy clean on the host, `aarch64-linux-android`, `armv7-linux-androideabi`, and affected desktop or iOS targets (`x86_64-pc-windows-gnu`, `x86_64-unknown-linux-gnu`, `aarch64-apple-ios`) when touching shared crates. Never widen the workspace lint list; scope `#[expect(lint, reason = "...")]` to the one function.
- Platform cfgs: gate desktop code on `x86_desktop`, `arm64_desktop` and `desktop_locators` (set by `crates/platform.rs`; Cargo.toml target tables can't see them).
- Every `unsafe` block has a `// SAFETY:` comment stating the actual invariant rather than restating the call.
- Errors: flub in libraries, misstep in binaries. Untrusted input, anything read from Phoenix included, returns an error and never panics.
- Binary locators live in `crates/sigs` and return `Found` (a plugin's native library locates only what it patches itself, through `Api::index`, caches the result and keeps its own check against a Discord executable). Never fall back to a hardcoded offset; when it doesn't decode, leave the feature off.
- Debloat before uploading: no single-use helpers, repeated literals, one-value enums or options, unreachable or already-ruled-out checks, overlapping tests, restating comments or parallel versions of existing code; the smallest diff that does the job. Never remove an added API or feature (WIT function, `phoenix` member, manifest field, settings behavior) to simplify, even when nothing in this repo calls it, since plugins outside the repo may; do remove superseded implementations, duplicate paths and unneeded fallbacks.
- Types: named enums over nested `Option`s, serde structs over raw `serde_json::Value`.
- Comments say why, only when not obvious; no history, and no em dashes in comments, docstrings or commit messages.
- Commits: `area: lowercase imperative`, optional body saying why, no AI co-author trailers. One commit per change carrying everything it needs; squash fixups before uploading; unrelated changes apart.

## Reply rules

- Verdict first (answer, outcome, blocker or side-effect boundary); no greetings, validation or process narration.
- Separate verified facts from inferences; never imply a check passed if it didn't run.
- Push back when the honest answer is no; own mistakes in one line; no flattery or groveling.
- Keep engineering facts apart from product calls: recommend, then hand the decision back.
- Match length to the ask: a yes/no gets one line, a lookup one or two sentences without headings or lists, multi-part work or audits a dense, evidence-backed brief with file:line and concrete numbers instead of vague adjectives.
- Progress updates: one short line, only for real milestones, new constraints or the next build/test stage.
- Sentence case, contractions, 1-3 short paragraphs over bullets; flat bullets only for parallel items, no bold-prefix bullets; bold labels over nested headings; numbered lists only when order matters; tables only for compact comparisons; backticks only for commands, flags, literals, hashes or ambiguous symbols; fenced blocks only for copyable commands or requested snippets; explain how and why in prose; caveats and verification status in parentheses.
- No em dashes, emojis, checkmarks, horizontal rules, exclamation marks, AI boilerplate (`certainly`, `absolutely`, `of course`, `great question`, `happy to help`, `in summary`, `overall`, `delve`, `comprehensive`, `robust`, `seamlessly`, `leverage`) or pushy closing questions. Stop cleanly on the final state, proof or declarative next step.

Tasks: this repo is worked by agent-runner. Use the agent-runner skill (or run `agent-runner guide`): queue work with `agent-runner plan add`, never edit the plan's TODO.md by hand, never merge task/* or wip/* branches. Asked to do something now? Use `agent-runner take "what" --kind K` (a worktree of your own; `--here` brings edits already made along); never edit the main checkout.
