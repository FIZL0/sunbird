# vimcord feel check

Start with `scripts/dev-linux.sh vimcord` (add `release` for a release build). It closes a running Discord Phoenix, builds and installs vimcord, and starts Discord again with it. It turns vimcord on through the debug shell and checks Sunbird's plugin list that vimcord is really on. When it is, it prints "Turned vimcord on". If it warns instead, run `scripts/dev-linux.sh logs` and turn vimcord on in Discord's User Settings, on Sunbird's plugins page.

## Without a person: vimcord-check

`scripts/dev-linux.sh vimcord-check [profile]` runs the keys of this checklist in live Discord Phoenix with nobody at the keyboard. It starts a headless sway with its own Wayland display. Nothing shows on your desktop and nothing reads your keyboard. It refuses to start while Discord Phoenix is already running, and it never closes yours.

It opens your most recent channel with Ctrl+K and Return. With the message box focused, it types `i` `abc` Escape into it, then sends `gg`, `G`, `k`, `j`, then `i` `x` Escape, so the box should read `abcx`. Then `g` alone (pending) and `j` (clears it), and it empties the box with `i` Ctrl+A Backspace Escape. Nothing is sent: it never presses Return there. After emptying the box again, it sends `k`, then `i` Escape, and fails if the screen changes (the message list must stay where it was), then `j`. Then it sends `j`, `k`, `gg`, then Ctrl-d and Ctrl-u (each must change the screen), and `G`. Next it finds a channel long enough to page, opening the next channel with `J` if needed, sends `G`, then `u` and `d`, fails if either does not move the list or glides instead of jumping. Then it sends `J`, `K`, `gt`, `gT`, Space Space and Escape, then Ctrl+K and the letters `h` `o` `w`, which must change the screen (they go into the quick switcher's search). One Escape must close the quick switcher, text and all, and vimcord is back in NORMAL. The same after Space `f` and `h` `o` `w`. After a click beside the quick switcher closed it, Escape must leave the message box as it was and no search open. Then `k` `k` `k` must scroll. Then Space Space Return, twice (to the most recent channel and back), and after each the status bar's mode block must read NORMAL. It also sends Ctrl+o and Ctrl+i after `gT` and checks that the window title changes for each. Then it sends `]u` and `[u` (it only says whether the title changed, since the account may have no unread channel), `Space i` (inbox) and `Space p` (pins), each followed by Escape, and checks that the screen changes left of the member list for each. Then it sends Space (the bottom right must change: the which-key box shows) and Escape (the bottom right must change again: the box hides). Then `?`: the which-key box with the top-level keys must show at the bottom right and reach about 1000 px from the right edge. With it open, `g` must leave the bottom right as it was (no prefix box), and a second `g` goes to the oldest message. Escape must hide the box. Then `?` shows it again and `?` once more hides it. It fails if vimcord logged that it could not draw the box for `?`. It never sends mute, deafen, disconnect or mark-read. It fails on any `panicked` line in the log, or when Discord exits. Last, on the message under the cursor (the first `j` places it), it sends `y` `i` and `y` `l` (the clipboard must hold a message ID and a message link; it reads them with wl-paste and never prints them), `y` `y`, `r` (the status bar must show INSERT) and Escape (the reply is dropped unsent), and `g` `d`. It never sends x, e, p, f, + or U. After `/`, `Space` `s` `s` and `Space` `s` `g` (each also with a word typed in the box), it presses Escape once and fails if Discord's search still shows its blue ring or its Filters popup.

Where it can, it checks the effect. It reads the window title for `J`, `K`, `gt`, `gT`, Ctrl+o, Ctrl+i, `]u` and `[u`. It compares screenshots for `j`, `k`, `gg`, `G` and Space Space. A screenshot change is a weak sign: an animated avatar also changes the screen. The "box stays empty" check and the new screen checks compare only the area left of the member list (0,0 to 1010x780), because the member list's activity timers tick every second.

The panes steps (`check_pane_steps` in `scripts/dev-linux/check-panels.sh`) come at the end of the panels area: `2` (the status bar must change, to the channels pane), `j` (the ring moves: the screen changes and the window title must stay the same), `k` (same, the ring moves back), `1` (the status bar changes: servers pane), `j` (the ring moves, the title stays), `k` (same, the ring moves back, since the row below may be a server folder), Return (the title must change: the ringed row opened), Space backtick (the title must change: back to the channel before), Tab (the members pane) and Escape (each: the status bar changes). Return is checked in the servers pane, not the channels pane, because Return on a ringed voice channel would join it.

It also saves a screenshot after every step, numbered in order, in a new `/tmp/vimcord-shots.*` folder (set `VIMCORD_CHECK_SHOTS` to choose it), and prints the folder at the end. Look at them: the status bar along the window's bottom edge reads `-- NORMAL --`, `-- INSERT --` after `i`, and `-- NORMAL --` then `g` after a lone `g`; `k` never opens your last message to edit; after `gg`, `G` and `x` the box reads `abcx`, not `xabc`. vimcord-check also fails by itself if the bottom 20 pixels do not change after `i`, after Escape, after a lone `g`, and after the `j` that clears it. The screenshots show your chats, so delete the folder when done.

It needs sway, swaymsg, wtype, grim and jq, and a logged-in Discord Phoenix. Its log is `/tmp/sunbird-vimcord-check.log` (set `SUNBIRD_LOG` to change it). It does not replace the hands-on checklist below. Feel, focus and popups still need a person. vimcord-check reads system24's colors on screen, so it saves system24 as vimcord's "Colors" setting before it starts Discord and puts your own choice back once its Discord has exited, also after a failure. After a check that was killed hard, the next one puts it back.

vimcord starts in NORMAL. `i` means you are about to type (INSERT), and Escape brings you back to NORMAL. vimcord has no focus check yet, so it does not know when the message box has focus.

## Status bar

- [ ] Open a channel. Along the window's bottom edge, the status bar shows a blue `-- NORMAL --` block.
- [ ] Press `i`: green `-- INSERT --`. Escape: blue `-- NORMAL --` again.
- [ ] Press `g` once. The bar reads `-- NORMAL --` then `g`. Press `j`: back to the plain `-- NORMAL --` block. Same for Space (`Space` after the block).
- [ ] The bar covers nothing you need: the account row and the message box stay readable above it.
- [ ] Open Settings. Note whether the bar shows over it; it is back as it was when Settings closes.

## Hint rule

A hint is 1-3 words and says what the key does. It never repeats its group's name: inside `z +align`, the rows read `z middle`, `t top` and `b bottom`. No ellipsis. The rule covers the which-key boxes and the status bar's hints.

The top level of a box lists only single keys and `+groups`. A group's keys show only after its prefix is typed, in that prefix's own box.

A pair shares one row, `keyA/B → wordA/wordB`, with the keys and the words in the same order: `Ctrl-i/o → forward/back`, `j/k → down/up`. Each action has one row, so `Space/f → quick switcher` and `i/n → inbox` each take one row. The keys page (what `?` opens where no box can be drawn) keeps its longer text, but it too has one entry per action: the quick switcher's three keys share one line, as do the inbox's two.

## Which-key box

- [ ] Press Space. The box at the bottom right, just above the status bar, lists `Space/f` (quick switcher), `s` (+search), `i/n` (inbox) and so on. `+search` and `+voice` are in purple. Its first line reads `Space  +leader`.
- [ ] Press `v`. The box changes to `Space v  +voice` and lists m (mute) and d (deafen).
- [ ] Press Escape. The box goes. Nothing else closes: a popup or the quick switcher, if one was open, stays as it was.
- [ ] Press `g`. The box reads `g  +go` and lists g, d, i, x and t/T. Press `j`: the box goes.
- [ ] With the message box empty, press Space, then Enter. The box stays: Enter is not vimcord's, so it goes to Discord and Space keeps waiting. Press Escape to clear it.

## Scrolling and lists (NORMAL)

- [ ] Type some text into the message box (`i`, text, Escape) and leave the cursor at its end. The steps below must leave the text and the cursor as they are.
- [ ] Press `j` a few times in a channel. The message cursor moves one message down (newer) each time: a blue bar on the message's left edge and a faint blue wash behind it, with the text keeping its colours. The first `j` only places the cursor, on the newest message on screen.
- [ ] Press `k` a few times. The cursor moves one message up (older) each time. Your last message never opens to edit.
- [ ] Press `k` until the cursor is on the top row on screen. The list nudges up a fifth of a page so that row shows whole; the next `k` takes the next row up. Keep pressing `k` past a message taller than the screen: it takes a few presses to pass.
- [ ] Scroll the list with the mouse so the cursor's message leaves the screen. Press `j`: the cursor jumps to the on-screen row nearest where it was.
- [ ] Press `d` a few times, then `u`. The message list moves down, then up, a page each time. Each page jumps at once, with no glide; `gg`, `G` and the nudges of `j` and `k` jump too.
- [ ] Press `Ctrl+e` a few times, then `Ctrl+y`. The list moves a line down, then back up, each time. The cursor stays on its message while that message is on screen.
- [ ] Press `Ctrl+d`, then `Ctrl+u`. The list moves half its height down, then up. Press `Ctrl+f`, then `Ctrl+b`: a page down, then a page up.
- [ ] Press `G`. The list scrolls to the bottom, and the cursor lands on the newest message.
- [ ] Press `g` then `g`. The list scrolls to the top of the loaded messages, and the cursor lands on the oldest message on screen. Discord may then load older ones.
- [ ] Press `i`: the message cursor disappears. Press Escape: it shows again on the same message.
- [ ] Press `i` and type `x`. It lands at the end of your text, so `gg` and `G` did not move the cursor. Empty the box and press Escape.

## Channels and servers (NORMAL)

- [ ] Press `J`. Discord opens the next channel in this server.
- [ ] Press `K`. Discord opens the previous channel in this server.
- [ ] Press `g` then `t`. Discord opens the next server in the server list.
- [ ] Press `g` then `T`. Discord opens the previous server in the server list.

## Panes (NORMAL)

- [ ] Press `2`. The status bar reads `-- NORMAL --` then `2 channels`, and Discord rings the open channel. Press `3`: it reads `3 messages`.
- [ ] Press `2`, then `j`. The ring moves down one channel and nothing opens. Press `k`: the ring moves back up.
- [ ] Press `2`, then `j` to the channel you want, then Return. That channel opens, and the status bar shows `3 messages`.
- [ ] Press `1`, then `j`. The ring moves down in the server list and nothing opens. Press Return: the ringed server opens and the status bar reads `3 messages`.
- [ ] With the member list shown (Space `m` if it is not), press `4`, then `j`. The ring moves to the next member. Press `k` to move it back.
- [ ] From messages, press Tab: `4 members`. Tab again: `1 servers`. Shift-Tab goes back the other way.
- [ ] Press `2`, then Escape: the status bar reads `3 messages`, and Discord does not get the Escape. Discord keeps its ring in the channel list until you type a letter or click.
- [ ] Press `2`, then `i`: INSERT, and the pane goes back to messages.
- [ ] Press `2`, then `g` then `1`: the `g` clears, and the pane stays `2 channels`.
- [ ] In the channels pane, press Ctrl+d: the message list scrolls and the pane stays `2 channels`.

## Quick switcher (NORMAL)

- [ ] Press Space twice quickly. The quick switcher opens and vimcord is in INSERT, so you can type a channel name.
- [ ] Press Escape. The quick switcher closes and vimcord is back in NORMAL. Press `j`: the cursor moves, nothing is typed. Also after typing a few letters, one Escape closes it whole. After a click beside it closed it, Escape leaves the message box as it was.
- [ ] Press Space twice, type part of a channel name, press Return. The channel opens and the status bar reads NORMAL: `j` moves the cursor.
- [ ] Press Ctrl+K and type: the letters go into the quick switcher. Press Return: back in NORMAL.

## Typing with `i` (INSERT)

- [ ] Click into the message box, press `i`, then type `jgtGJk`. The letters appear in the message box. No scroll, no channel or server change.
- [ ] Press Escape. vimcord goes back to NORMAL and Discord does not get the Escape: the text stays in the box. Press `j`. The cursor should move, not type.
- [ ] Press `k` a few times to move the cursor up, press `i`, then Escape. The message list and the cursor stay where they were; the list does not jump to the newest message. Press Escape again: now Discord gets it.
- [ ] Delete the text you typed before you go on.

## Escape still closes popups (NORMAL)

- [ ] Click a user's name to open a profile popout. Press Escape. The popout closes.
- [ ] Click an image in chat to open it. Press Escape. The image closes.

## Typing without `i` (known gap)

- [ ] Click into the message box without pressing `i`. Type `jk`. Expect nothing to appear, because vimcord holds `j` and `k`; the message cursor moves instead. Confirm that is what happens and note it.
- [ ] In the same box, type `gt`. Expect nothing to appear and Discord to open the next server, since vimcord still reads the keys. Note how that feels.
- [ ] Known gap: this stays until focus detection lands in a later change.

## Prefix cancel

- [ ] Press `g` then `j`. The cursor does not move. The `j` is dropped and the `g` is cleared. Press `j` on its own: the cursor moves.
- [ ] Press Space then `g`. The quick switcher does not open.

## More keys (NORMAL)

- [ ] Press `]` then `u`. Discord opens the next unread channel. Press `[` then `u` for the previous one.
- [ ] Press `]` then `m`, and `[` then `m`. They open the next and previous unread channel with a mention.
- [ ] After switching channels, press Ctrl+o. Discord goes back. Ctrl+i goes forward.
- [ ] Press `/`. Search opens and vimcord is in INSERT. Escape closes search whole in one press: no blue ring around its box and no Filters popup is left, also after you type a word without Return, in a server and in a DM. Escape goes back to NORMAL. `Space` `s` `s` does the same.
- [ ] Press `Space` `i`. The inbox opens. Escape closes it. Press `Space` `p`. The pins open. Escape closes them.
- [ ] Press `Space` `a`. The file picker opens. Cancel it.
- [ ] Press `Space` `,`. Discord's settings open.
- [ ] Press `Space` then `` ` ``. Discord switches between the last server and your DMs.
- [ ] Press `?`. The which-key box at the bottom right lists the top-level keys and `+groups`, one row each, with `all keys` on the `?` row. Press `g`: no prefix box is added. Press `j` to clear the `g`. Escape closes the box. Press `?` twice: it opens, then closes. (`?` opens the old keys page only where Sunbird cannot draw the box.)
- [ ] Only during a voice call you are fine changing: `Space` `v` `m` mutes, and `Space` `v` `d` deafens. Press each again to undo.
- [ ] Press `Space` `r` only on a server where marking the whole server read is fine. It marks the whole server read.

## Message keys (NORMAL)

Try `x`, `e`, `p`, `f`, `+` and `U` only on your own messages, in a DM with yourself or on a
test server. Never try them on someone else's message. The one exception is `e` on someone
else's message, which only shows a toast and sends nothing.

- [ ] Press `j` until the cursor is on one of your messages. Press `y` then `i`, then `i` to
  type, paste with Ctrl+V and press Escape: the message's ID is pasted. Delete the text.
- [ ] Press `y` then `l`, then paste the same way: a `discord.com/channels/...` link. Opening it
  shows that message.
- [ ] Press `y` then `y`, then paste: the message's text.
- [ ] Press `r` on a message. The reply bar shows the author's name, with the ping on. The status
  bar reads INSERT. Press Escape: the reply bar goes and nothing is sent.
- [ ] Press `R` on a message. The reply bar shows with the ping off. Press Escape to drop it.
- [ ] Press `e` on your newest message on screen, with the box empty. The message opens to
  edit. Press Escape: the edit is cancelled and the message is unchanged.
- [ ] Press `e` on someone else's message, or on an older one of yours. A toast says so, and
  nothing opens.
- [ ] Press `x` on your test message. A "Delete message" dialog quotes its start. Cancel keeps
  it. Press `x` again and Delete: the message is removed.
- [ ] Press `+`. A list of 8 reactions opens (👍 ❤️ 😂 😮 😢 🎉 👀 ✅). Pick one: it is added
  to the message.
- [ ] Press `p`. The message pins, and a "pinned a message" notice shows in the channel. Press
  `p` again: it unpins.
- [ ] Press `f`. A list of your latest DMs opens. Pick one: the message is forwarded there.
- [ ] Press `U` on a message. The channel shows unread from that message on. Note whether the
  unread line shows at once; that is not known yet.
- [ ] Press `g` then `d` on a reply. The cursor goes to the message it replies to. On a message
  that is no reply, a toast says so.
- [ ] In a DM with yourself or a test server, open a channel and press neither `j` nor `k`.
  Press `i`, type a word, press Escape, then Return: the message is sent and no toast shows.
  Then press `j` on a message with an image, and Return: the image opens instead.

## If something feels wrong

Run `scripts/dev-linux.sh logs` and note the key you pressed, the mode you think you were in (NORMAL or INSERT), what happened, and what you expected.
