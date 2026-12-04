# vimcord feel check

Start with `scripts/dev-linux.sh vimcord` (add `release` for a release build). It closes a running Discord Phoenix, builds and installs vimcord, and starts Discord again with it. It turns vimcord on through the debug shell and checks Sunbird's plugin list that vimcord is really on. When it is, it prints "Turned vimcord on". If it warns instead, run `scripts/dev-linux.sh logs` and turn vimcord on in Discord's User Settings, on Sunbird's plugins page.

## Without a person: vimcord-check

`scripts/dev-linux.sh vimcord-check [profile]` runs the keys of this checklist in live Discord Phoenix with nobody at the keyboard. It starts a headless sway with its own Wayland display. Nothing shows on your desktop and nothing reads your keyboard. It refuses to start while Discord Phoenix is already running, and it never closes yours.

It opens your most recent channel with Ctrl+K and Return. Then it sends `j`, `k`, `gg`, `G`, `J`, `K`, `gt`, `gT`, Space Space and Escape. It also types `i` + text + Escape into the quick switcher, so nothing is typed into a message box or sent. It fails on any `panicked` line in the log, or when Discord exits.

Where it can, it checks the effect. It reads the window title for `J`, `K`, `gt` and `gT`. It compares screenshots for `j`, `k`, `gg`, `G` and Space Space. A screenshot change is a weak sign: an animated avatar also changes the screen.

It needs sway, swaymsg, wtype, grim and jq, and a logged-in Discord Phoenix. Its log is `/tmp/sunbird-vimcord-check.log` (set `SUNBIRD_LOG` to change it). It does not replace the hands-on checklist below. Feel, focus and popups still need a person.

vimcord starts in NORMAL. It shows no mode, so keep count yourself. `i` means you are about to type (INSERT), and Escape brings you back to NORMAL. vimcord has no focus check yet, so it does not know when the message box has focus.

## Scrolling and lists (NORMAL)

- [ ] Press `j` a few times in a channel. The message list scrolls down. In a list, the highlight moves down.
- [ ] Press `k` a few times. The message list scrolls up. In a list, the highlight moves up.
- [ ] Press `G`. The message list jumps to the newest message at the bottom.
- [ ] Press `g` then `g`. The message list jumps to the top, toward the oldest loaded messages.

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
