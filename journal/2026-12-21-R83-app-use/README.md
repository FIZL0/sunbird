# R83: vimcord used as a person would

## Result

- One new bug, filed as B179: with Discord's search results open, j and k move the message cursor onto the results panel and skip chat messages.

## How

- `scripts/dev-linux.sh app-user` in headless sway. Screenshots deleted at stop. Nothing sent or changed.
- The task brief said the project had no app_user block; runner.toml has one and it works.

## Tried and seen

- `?` all-keys box and scrolling: worked.
- Space leader box with s/v submenus and Backspace: worked.
- Quick switcher (Space Space, Ctrl+K): one Escape closes; a typed channel and Return opens it: worked.
- Reading back with k, gg, G: worked.
- Return on a picture opens Discord's viewer; Escape closes: worked.
- `/` search: results shown. The new bug.
- Pins and inbox popups open; Escape closes.
- r opens a reply; Escape drops it. e opens an older own message for edit; Escape cancels. A typed draft survived J then K (then cleared).
- Panes 1 and 2: ring shows; gg and G in the channel list worked.
- Space ` switches to DMs.

## Seen and not filed

- Once, `k k r` sent at once right after a channel change said "Put the cursor on a message first", with the cursor visibly on a message. Two more tries worked.
- Closing search results from NORMAL takes two Escapes (Discord's own).
- The [1] pane label is hidden under Discord's "NEW" pill when the server rail is scrolled.
- The `?` box's title and bottom hints sit over text behind the box.
- With search results open, the [3] messages frame surrounds the results too.

## Not verified

- `+` reaction picker, p, x, f, U, Space r and voice keys (the app user refuses them, they change the account).
- Return on a forwarded picture (none opened).
- Reading a DM conversation (only the Friends page seen).
- The changed check-*.sh scripts were not run (test scripts, nothing a person uses).
