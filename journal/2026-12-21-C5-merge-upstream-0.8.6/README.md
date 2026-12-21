# C5: merge upstream 0.8.6

Upstream 0.8.6 is merged as a real merge commit with both parents: 58c6abed has main (f29727f3) and upstream (9db86e4d) as parents. vimcord loads and works on Discord 2.0.100825: every area of vimcord-check passed live, `look` in parts over two runs, whose failures were the check's own mistakes (below). Discord 2.0.101321 was checked by its locators only, not live.

## Merge

Started from the trial merge's resolutions, each reviewed. The 21 files the trial left unresolved were settled by hand. Upstream's side was taken in crates/sigs, as R77 said, except for what the fork keeps: caret paint, reaction picker, pane update, page scroll, focus jump, message media viewer, member list and DM profile renders, MessageRow::helper and the highlighted look. reaction_picker, message_viewer and the fork's build_expiry tests carried over. One test's expected site is now 0x2, since upstream's locator stops right after the entry zeroing. Dropped: emoji_inlined.rs, commands, the notification gate, window dispatch, the scroll input tag and the others R77 named.

dispatch.rs no longer hooks GPUI's window dispatch. Upstream's gpui_shortcuts hook runs its queue, and mouse_input gives the offsets.

## Shortcuts and commands

ui.add-shortcut is upstream's (ba57d635). vimcord's plain keys stay on add-shortcut-with-repeats.

Upstream removed Discord's named commands, which vimcord's r and R used (set_pending_reply). ui.reply-to now runs the message menu's own Reply on the chat pane. Both were pressed live, and `escape_ladder` now presses R too. ui.drawn-message is kept, because upstream's version needs a gateway permission vimcord does not have.

## Review fixes

A key a plugin holds now goes to the settings' shortcut recorder while it records. A sent key passes add-shortcut's keys on Wayland (on X11 it does not). Stale texts in ui.wit and vimcord's README are fixed, and two host tests were added.

vimcord-check read channels with the removed commands. It now reads Discord's cache (storeGuilds in check-lib.sh).

The honeypot guard had a hole. In one run the check sat in a channel that softbans whoever posts: its name was harmless, it had no topic, and only a bot's message warned. The new cache lookup had picked it, since it also returned channels outside the account's channel list. The run was stopped when a screenshot showed it. Nothing was sent there and no draft was left (checked in the cache). The guard now also reads the newest 20 messages for a bot's warning, the pickers use only channels on the channel list, and check-long-first-test.sh covers both. In the next full run the guard left two channels by itself.

## Live runs on Discord 2.0.100825

The first two live runs stopped at once: the check used the removed commands, then phoenix.discord.stores, which is really phoenix.stores.

The third run was stopped by hand. Five "search left open" failures were false: the check took the Add to Channel List banner for a popup (filed as B156). k after j in the channels pane failed in the same channel off the list. One held k moved 42 of 72 repeats, with one gap of 565 ms. The next full run had 71 of 72.

The fourth run covered all areas. Only look's five colours failed, falsely: the cursor sat on a message taller than the window, so its highlight covered the sampled points. The screenshot shows the right palette. The areas box, insert_keys, scroll, cursor_walk, cursor_keys, places, switcher, panels, keys_page, message, react, open, list_hold, double_click and escape_ladder passed, with no panics.

The fifth run was look and cursor_walk again. The five colours and the cursor walk passed (71 and 70 of 72 repeats). One look step failed falsely, "the members frame did not follow the member list", which the fourth run passed: it looks for a server by " | " in the title, and the open DM's name holds one (filed as B157).

The sixth run, escape_ladder with r and R, passed whole. F6 is only helped, not answered (see the note on F6 in plan/TODO.md).

## Checks

- sigscan: all 181 locators found on 2.0.100825. On 2.0.101321, 180 are found; the miss is page scroll (B154).
- cargo test --workspace after the merge: 834 passed. Desktop runtime after the later fixes: 281 passed.
- plugins release build passes. Offline tests in scripts/dev-linux pass.
- Type check of the desktop runtime for Windows x86_64 and of the mobile runtime for Android arm64 (NDK 29) passed with the final code. For macOS arm64 it passed before the review's fixes, with a stand-in C compiler.

## Not verified

- Live on Discord 2.0.101321: only the locators were checked. Starting it could move the account's local data to the newer build. On it, the highlighted look of the message cursor is not found (B151) and page scroll misses (B154).
- Android, iOS, macOS and Windows were not run live, only type-checked as above (iOS not at all: it needs Apple's SDK).
- Main's own loader was not run through vimcord-check for comparison. Each failure was traced to the check itself from its screenshot instead.
- clippy was not run on every target AGENTS.md lists.
- Recording a shortcut that vimcord holds, in the settings, was tested in a host test only.
