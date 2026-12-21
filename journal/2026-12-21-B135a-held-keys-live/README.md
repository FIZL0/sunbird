# B135a: held j and k repeat in live Discord

Task: the live check B135 could not run. Held j and k still repeat in live Discord now that key repeats come under
a tag of their own (ui.add-shortcut-with-repeats) and vimcord lets only motions repeat.

Result: both areas passed on the first run. No code changed for this task. Nothing was broken, so there was no
failing "before": the bug itself (a held p pinning by turns) was shown and fixed in B135; this is only its missing
check. The repeats do get from shortcuts.rs through imports.rs and lib.rs to key_repeat.rs.

Passed to `done` as `--reproduced obvious`: not because a fix was obvious, but because there is no bug here to
reproduce. The task is a check of B135's fix, it passed, and no code was changed.

## Run

Command: `VIMCORD_CHECK_LONG_FIRST=1 VIMCORD_CHECK_AREAS='cursor_walk list_hold' scripts/dev-linux.sh vimcord-check`

On the installed Discord (g66c2368), headless, load 2 to 3 on 16 cores. The build was this branch with B134's
locator change in it, before B134's last review touch-up to scroll_tag (sigscan gives the same address and tag
since). Last line: "vimcord-check passed: no panic, every key had its effect".

| Check | Held | Length | Result | After release |
|---|---|---|---|---|
| cursor_walk, k | k | 2005 ms | 72 key repeats due (press included), 69 moves, 102 messages, longest gap 58 ms | 0 moves |
| cursor_walk, j | j | 2005 ms | 72 key repeats due, 71 moves, 95 messages, longest gap 52 ms | 0 moves |
| Server list, j | j | 2005 ms | 19 ring changes in 19 polls, reached the last row | 0 changes |
| Server list, k | k | 2006 ms | 18 ring changes in 18 polls, reached the first row | 0 changes |
| Channel list, j | j | 2004 ms | 8 draws of the chat | 1 title change, 175 ms after |
| Channel list, k | k | 2006 ms | 8 draws of the chat | 1 title change, 231 ms after |

The two channel list rows are a measure the check never fails on.

Also in cursor_walk: 20 k then 20 j, one per press, in order both ways; 10 k then 10 j fast: 10 up and 10 back.

## Seen in passing

On Discord 2.0.101321 with main's locator during B134's runs, the server list gave 19 ring changes for a held j and
18 for a held k, so repeats work there too. In the channel list there, though, the chat header did not change at all
while j or k was held (0 changes; the window title changed 1 or 2 times after release), in both B134 runs, with and
without its fix. Not looked into, filed as B149. That build is not supported by Sunbird yet.

## Cleanup

Logs and screenshots deleted, not opened.

## Not verified

1. A held p, Space p or Return in live Discord. Never held live: a press pins in a real channel or opens a browser.
2. The other motions held live (J, K, u, d, the Ctrl scroll keys, and h j k l in the reaction picker): host tests only.
3. Runs under load: this one ran at load 2 to 3 on 16 cores.
4. X11, Windows and macOS.
