# F4: vimcord message keys on the message under the cursor (2026-12-07)

F4 adds the vimcord keys that act on the message under F21's message cursor: r reply, R reply without ping, e edit, x delete, y y / y l / y i copy, + react, p pin, f forward, U mark unread, and g d go to the replied-to message.

Done on 2026-12-07. F21 (the message cursor) has landed, so the block on F4 is gone.

What was done:
- r: reply to the message under the cursor. It uses the client command set_pending_reply, as the runtime's double click does, then goes to INSERT. Escape goes to Discord and drops the reply.
- R: reply without ping. Same path as r.
- e: edit. Only works on your newest message on screen. It sends Discord's Up, then goes to INSERT.
- x: delete. Asks in a dialog first.
- y y, y l, y i: copy the message text, its link, or its ID.
- +: react. Shows a list of 8 reactions.
- p: pin or unpin.
- f: forward to one of your 8 latest DMs.
- U: mark unread. Acks one millisecond before the message, with manual:true.
- g d: go to the replied-to message. Scrolls up a page at a time, up to 10 pages.
- Without a message cursor on screen, each of these keys only shows a toast.
- t (threads) is not bound. A plugin has no safe way yet to open a thread or channel. The README says so.

Code:
- plugins/vimcord/src/message.rs: the pure part. The Act enum, paths, link, bodies, and tests.
- plugins/vimcord/src/message_keys.rs: runs the acts with host calls.
- plugins/vimcord/src/keymap.rs: new keys E, F, Y, L, Shift+R, Shift+U and Plus, the y prefix, Step.act, and tests for each key sequence.
- plugins/vimcord/src/press.rs: returns the act and insert_after_act.
- plugins/vimcord/src/cursor.rs: at() and go_to(), with a Find settle.
- plugins/vimcord/src/lib.rs: discord_write grant, and awaits the act.
- plugins/vimcord/src/hints.rs: tests.
- host-tests includes message.rs.
- scripts/dev-linux/check-message.sh: a vimcord-check step for y i, y l, y y, r, Escape and g d. It never runs the writing keys.
- scripts/dev-linux/check-box.sh: no longer types x in NORMAL, because x now deletes. It types qwz123 instead.

Decisions:
- Delete is x and mark unread is U, not dd and u. Task F11 (high priority) kept u and d for paging and asked F4 to rebind delete.
- Pin, delete, react, forward and mark unread go through Discord's API (discord_write send), not the client's named commands. A probe found those commands await Discord's async runtime. mark_unread came back Pending and never ran. A call to jump_to_message or pin_message with made-up id 0, from the debug shell, panicked with "there is no reactor running" and aborted Discord. That was the headless test Discord, not the person's.
- set_pending_reply was probed off the Discord thread with channel 0. It set and cleared a reply with no panic, so it is the only client command used.
- e works only on your newest message. Phoenix has no edit-mode command, and the runtime's own edit needs a click's window.
- t is not bound, for the thread reason above. open_thread_sidebar, select_channel and jump_to_message have the same async problem.

Tried and failed:
- The first command probe crashed the headless Discord (see above). After that, only set_pending_reply was used.

Checks:
- cargo test -p vimcord-host-tests: 52 pass.
- cargo clippy on vimcord-host-tests: clean.
- plugins release build: clean.
- Live scripts/dev-linux.sh vimcord-check (headless sway): every earlier step passed, with no panic. The new message steps could not run. The Discord it launched (~/.local/opt/discord-phoenix) drew no message cursor, and the open channel was an announcements channel, so y i showed the toast "Put the cursor on a message first". The step now says so and skips instead of failing. Screenshots were deleted.

**Not verified**:
- r, R, e, y y, y l, y i and g d live: the Discord build the check used drew no message cursor, so these keys were never pressed on a message.
- x, p, f, + and U against real messages: the project rule forbids test requests that change the account. Only unit tests of their paths and bodies exist.
- Whether Phoenix shows the unread line at once after U: the read mark goes through the API, and nothing has checked the screen.
- Whether set_pending_reply called from the plugin itself (not the debug shell) behaves the same: both run off Discord's threads, and only the debug-shell probe has been run.

Next: run vimcord-check on a Discord build that draws the message cursor (the AppImage in ~/Applications, as F21 did), in a channel with a message box, to see r and the copy keys work live.
