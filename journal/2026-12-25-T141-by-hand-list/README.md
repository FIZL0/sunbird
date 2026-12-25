# T141 work through the Try these by hand list

The list (`.runner/outcome/by-hand.json` in the main checkout, git-ignored runner state no CLI edits) held 10 checks across 10 tasks. Ran what this machine can run, filed agent tasks for the checks that need tooling, and kept the two that need a person: a real phone and joining voice. A copy of the old file is in the session scratchpad.

## Run here

Headless sway, wtype, the person's own account, nothing sent. `scripts/dev-linux.sh vimcord-check` takes about 22 minutes for the full default run, then `VIMCORD_CHECK_AREAS=big_server_hold`.

- B181 (Page Up and Page Down jump with no-page-glide on): passed, dropped. vimcord's u and d send PageUp and PageDown to Discord (plugins/vimcord/src/keymap.rs, `(None, Key::U)`), and vimcord holds the no-page-glide tweak; the full run's "u after G" and "d after u" each changed the list once in 35 and 38 frames: "jumped".
- B86 (held k and j on the desktop): run with wtype's virtual keyboard in headless sway, which repeats in Discord the same way a real one does (Wayland key repeat is the client's); dropped. Servers pane: held j 12 changes and held k 20 changes while held, none after release (the hold reached the list's ends). DM list: held j and k 19 changes each, 7 draws while held. A big server's channel list (31 rows, 4 voice channels, 6 categories): held j moved the open channel 7 rows for 7 opens, held k 5 rows for 6 opens, one title change at most 245 ms after release (an open sent while held), no voice channel joined; the big_server_hold run passed. Messages of a long channel, at machine load 23: held k FAILED (70 messages in 50 moves for 72 repeats, a 322 ms stall 1.2 s in, no cursor bar on screen after the hold); held j passed (92 messages in 65 moves, longest gap 85 ms). That is the open B111 (held k at heavy load waits at the oldest loaded messages, its question to the person still open), so no new task; the numbers are noted on B111.
- The rest of the full run passed (the double_click area too: reply bar shown, gone after Escape, plugin removed); the open area said SKIP, no link-only message in the last 15. The only FAIL lines were the held k ones above.
- Screenshots and Discord logs of both runs showed private chats and were deleted after reading.

## Filed for agents, dropped from the list

- B71 (double-click your own message, edit opens, Escape): the double_click area only answers reply; filed (T142) for an edit variant with the edit area's request drop.
- F38a1b (+ and Return add a reaction; a mouse click in the picker closes it), B125 (Return and numpad Enter send a draft), B157 (look area in a DM named with ' | '), B182 (click a server icon outside a folder, then G k k k): each writes to an account or needs a layout the person's account lacks, so they go to Microcord's disposable accounts: (T143).
- B127 (Intel Mac, Discord 2.0.1 opens channels, not Build expired): the MacBook Air (ssh mba) is Apple silicon and runs Intel builds under Rosetta: T146 (after T144, which sets up the Mac; filed with --force, since `plan add` first took it for T144).
- F35 desktop parts: macOS on the MacBook Air (T144), Windows in this machine's Windows VM (T145). The wheel scroll on arm64 Linux in an aarch64 QEMU guest: T147 (filed with --force, since `plan add` first took it for T143). All against Microcord, never the person's account.

## Kept for a person

- F35, now only: on an Android phone and an iPhone, Sunbird starts and runs since upstream was merged in. No Android device or emulator is here (no adb); the iPhone 15 Pro rig can be driven remotely, but a patched Discord on it must be signed and signed in to the person's account.
- T119: joining a voice channel with vimcord. Agents may not join voice, and Microcord has no voice.

**Not verified**: B86 with the person's own physical keyboard and Hyprland's repeat settings (the check used wtype in headless sway, repeat 40 per second after 250 ms). B181's Page Up and Page Down pressed as keys, not through vimcord's u and d (the same key events reach Discord). The list's new shape on the run page: the runner hides the list while T141 is open, so it shows only after the merge. The filed tasks' checks themselves (not run; that is their work).
