# B398: G goes on until the channel's newest message, and mc_touchpad_g checks it

## Result

Fixed on Linux, in plugins/vimcord/src/cursor.rs and cursor_steps.rs (newest_goes_on, with a host test). New check area: mc_touchpad_g, in scripts/microcord/touchpad.sh. mc_touchpad_g fails on main and passes with the fix.

After, with the same command: `scripts/dev-linux/check-microcord.sh mc_touchpad_g` PASS, 0 of 5 missed. With MICROCORD_LAG_MS=200 also PASS, 0 of 5 (before the check also measured the swipes). mc_touchpad (T164) PASS, 0 of 10 hidden, and its `G k k` now starts 2 up every time. vimcord's host tests: 238 pass.

mc_ends PASS, 0 of 10 gg and 0 of 10 G missed. mc_wheel, run beside another check and its build, FAILED 1 of 22 looks ("L after wheel up 8", 0 px). Discord's log puts the L's keyboard about 20 ms after the picture was saved, so the picture likely came too early. Run again alone: mc_wheel PASS, no hidden row in any look.

## Before the fix

main's plugin code plus the new check, Linux, Microcord guest: `scripts/dev-linux/check-microcord.sh mc_touchpad_g` FAILS on main: "FAIL: G, try 1: the k after it is 31 messages up, not 1". Tries 2, 4 and 5 were 51, 41 and 51 up; try 3 was right. 4 of 5 missed. A screenshot of try 1 showed the message cursor on Long 119 of 150, with "You're Viewing Older Messages" and Jump To Present.

The review found that the check did not prove the swipes went far enough, so it now presses `k` after them and wants it at least 120 up. Run again both ways, every try 145 up: on main's plugin code FAIL, `k` after G 33, 53, 1, 43 and 53 up, 4 of 5 missed; with the fix PASS, 1 up 5 times of 5.

## Cause

Discord loads newer messages in batches when the list reaches its loaded end. G (B200) scrolled at most two pages further and stopped once no other rows came in 400 ms.

## Fix

G scrolls to the end again after each look, until 2 looks in a row find no other rows, or 10 looks (about 4 s) pass while the cursor is still short of the newest message seen in the channel. 20 s at most. gg is unchanged.

## Why not Jump To Present

Strings of Discord's binary show no named action for it, so it would need a new hook. Discord's own Escape jumps to the newest message, but the README says it also marks the channel read, and it would drop a pending reply. So from many thousands of messages up, G can hit its 20 s limit; pressing it again goes on.

## Why B101's check missed it

That check (cursor_walk's 'k held' lines) only holds k and j. It never presses G after a long scroll up. B101 is about a held key's speed, other code. B200's mc_ends presses G only in #tall, 30 messages, which Discord holds whole.

## Limits

- G is done once it stops scrolling. A `k` pressed while newer messages still load takes over and ends it where it is.
- Where vimcord never saw the channel's newest message (it opened at older ones, or new ones came while scrolled up), G waits only about 0.8 s for each load, so a slower one can still leave it short.

## Not verified

- Windows and macOS.
- A physical touchpad.
- A real channel with thousands of messages (the fixture has 150).
- A channel where the newest message was deleted (host test only).
- That another key or INSERT ends the wait: read in code, not pressed on the client.
- rustfmt and shellcheck: not run, formatted by hand.
