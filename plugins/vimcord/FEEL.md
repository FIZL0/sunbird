# vimcord feel check

Start with `scripts/dev-linux.sh vimcord` (add `release` for a release build). It closes a running Discord Phoenix, builds and installs vimcord, and starts Discord again with it. It turns vimcord on through the debug shell and checks Sunbird's plugin list that vimcord is really on. When it is, it prints "Turned vimcord on". If it warns instead, run `scripts/dev-linux.sh logs` and turn vimcord on in Discord's User Settings, on Sunbird's plugins page.

## Without a person: vimcord-check

`scripts/dev-linux.sh vimcord-check [profile]` runs the keys of this checklist in live Discord Phoenix with nobody at the keyboard. It starts a headless sway with its own Wayland display. Nothing shows on your desktop and nothing reads your keyboard. It refuses to start while Discord Phoenix is already running, and it never closes yours.

It opens your most recent channel with Ctrl+K and Return. With the message box focused, it types `i` `abc` Escape into it, then sends `gg`, `G`, `k`, `j`, then `i` `x` Escape, so the box should read `abcx`. Then `g` alone (pending) and `j` (clears it), and it empties the box with `i` Ctrl+A Backspace Escape. Nothing is sent: it never presses Return there. Then it sends `j`, `k`, `gg` and `G`. Next it finds a channel long enough to page, opening the next channel with `J` if needed, sends `u` and `d`, and says for each whether the page jumped or glided; a `u` or `d` that does not move the list only warns for now (after `G`, Discord's Page Down can stop working: task B8). Then it sends `J`, `K`, `gt`, `gT`, Space Space and Escape, types `i` + text + Escape into the quick switcher, and sends `j` after Escape. It fails on any `panicked` line in the log, or when Discord exits.

Where it can, it checks the effect. It reads the window title for `J`, `K`, `gt` and `gT`. It compares screenshots for `j`, `k`, `gg`, `G` and Space Space. A screenshot change is a weak sign: an animated avatar also changes the screen.

It also saves a screenshot after every step, numbered in order, in a new `/tmp/vimcord-shots.*` folder (set `VIMCORD_CHECK_SHOTS` to choose it), and prints the folder at the end. Look at them: the status bar along the window's bottom edge reads `-- NORMAL --`, `-- INSERT --` after `i`, and `-- NORMAL --` then `g` after a lone `g`; `k` never opens your last message to edit; after `gg`, `G` and `x` the box reads `abcx`, not `xabc`. vimcord-check also fails by itself if the bottom 20 pixels do not change after `i`, after Escape, after a lone `g`, and after the `j` that clears it. The screenshots show your chats, so delete the folder when done.

It needs sway, swaymsg, wtype, grim and jq, and a logged-in Discord Phoenix. Its log is `/tmp/sunbird-vimcord-check.log` (set `SUNBIRD_LOG` to change it). It does not replace the hands-on checklist below. Feel, focus and popups still need a person.

vimcord starts in NORMAL. `i` means you are about to type (INSERT), and Escape brings you back to NORMAL. vimcord has no focus check yet, so it does not know when the message box has focus.

## Status bar

- [ ] Open a channel. Along the window's bottom edge, the status bar shows a blue `-- NORMAL --` block.
- [ ] Press `i`: green `-- INSERT --`. Escape: blue `-- NORMAL --` again.
- [ ] Press `g` once. The bar reads `-- NORMAL --` then `g`. Press `j`: back to the plain `-- NORMAL --` block. Same for Space (`Space` after the block).
- [ ] The bar covers nothing you need: the account row and the message box stay readable above it.
- [ ] Open Settings. Note whether the bar shows over it; it is back as it was when Settings closes.

## Scrolling and lists (NORMAL)

- [ ] Type some text into the message box (`i`, text, Escape) and leave the cursor at its end. The steps below must leave the text and the cursor as they are.
- [ ] Press `j` a few times in a channel. The message list scrolls down a page each time.
- [ ] Press `k` a few times. The message list scrolls up a page each time. Your last message never opens to edit.
- [ ] Press `d` a few times, then `u`. The message list moves down, then up, a page each time, like `j` and `k`. Note how the glide feels: pages still glide for about half a second.
- [ ] Press `G`. The message list scrolls 10 pages down, toward the newest message.
- [ ] Press `g` then `g`. The message list scrolls 10 pages up, toward the oldest loaded messages.
- [ ] Press `i` and type `x`. It lands at the end of your text, so `gg` and `G` did not move the cursor. Empty the box and press Escape.

## Channels and servers (NORMAL)

- [ ] Press `J`. Discord opens the next channel in this server.
- [ ] Press `K`. Discord opens the previous channel in this server.
- [ ] Press `g` then `t`. Discord opens the next server in the server list.
- [ ] Press `g` then `T`. Discord opens the previous server in the server list.

## Quick switcher (NORMAL)

- [ ] Press Space twice quickly. The quick switcher opens and vimcord is in INSERT, so you can type a channel name.
- [ ] Press Escape. The quick switcher closes and vimcord is back in NORMAL. Press `j`: the list scrolls, nothing is typed.

## Typing with `i` (INSERT)

- [ ] Click into the message box, press `i`, then type `jgtGJk`. The letters appear in the message box. No scroll, no channel or server change.
- [ ] Press Escape. vimcord goes back to NORMAL and Discord gets the Escape too. Press `j`. It should scroll, not type.
- [ ] Delete the text you typed before you go on.

## Escape still closes popups (NORMAL)

- [ ] Click a user's name to open a profile popout. Press Escape. The popout closes.
- [ ] Click an image in chat to open it. Press Escape. The image closes.

## Typing without `i` (known gap)

- [ ] Click into the message box without pressing `i`. Type `jk`. Expect nothing to appear, because vimcord holds `j` and `k`. Confirm that is what happens and note it.
- [ ] In the same box, type `gt`. Expect nothing to appear and Discord to open the next server, since vimcord still reads the keys. Note how that feels.
- [ ] Known gap: this stays until focus detection lands in a later change.

## Prefix cancel

- [ ] Press `g` then `j`. Nothing scrolls. The `j` is dropped and the `g` is cleared. Press `j` on its own: it scrolls.
- [ ] Press Space then `g`. The quick switcher does not open.

## If something feels wrong

Run `scripts/dev-linux.sh logs` and note the key you pressed, the mode you think you were in (NORMAL or INSERT), what happened, and what you expected.
