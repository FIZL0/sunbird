# B183: stale rows after a click into an unseen channel

## Result

- Fixed. After a click on a server icon opened a channel never opened before, G k k k left no cursor bar on screen.
- The fix is in fresh_rows.rs and cursor.rs, with 5 new host tests in fresh_rows_tests.rs.

## Why B182 missed it

- B182's check and fix compare the rows on screen with the rows vimcord last looked at.
- They look only when a message-cursor key is pressed. A DM opened with the mouse, or by a link, with no j or k in it, was never looked at. So its rows were not known as old.
- When the new channel took longer than the 120 ms hold-still time to draw, the DM's rows passed as the new channel's.
- B182's check pressed k in every channel it opened, and it opened only channels already loaded. So it never saw this.

## How

- `scripts/dev-linux/check-microcord.sh mc_click_open`. It clicks a server icon outside any folder, then G k k k at once, for both servers in turn.
- MICROCORD_LAG_MS was added to check-microcord.sh. It sets a tc netem delay on the guest's own loopback, so a channel opened for the first time draws late.

## Before the fix

Main's cursor.rs and fresh_rows.rs, with MICROCORD_LAG_MS=50, 2026-12-25:

- Run 1 passed. The bar was at rows 504 to 551, three rows above the newest message (634 to 681): the channel had drawn before the keys, so each k moved.
- Runs 2 and 3 failed with "click 1 on Open Server then G k k k: no cursor bar on screen".
- In run 2's log the first k went to the DM's message id. That id is newer than every message of the channel opened.
- Load was 31 to 42.

With no added delay, on main's code, one run passed (load about 30). T143 saw it fail without a delay in 2 of 3 runs; the delay only makes it come more often.

## The cause

- Discord names the new channel open before its message list draws. Until it draws, the rows that vimcord reads are the last channel's rows.
- The DM's rows were never marked as old, so they were taken as the new channel's rows.
- k moved the cursor over a message of the DM. No row of the new channel is that message, so no bar is drawn.

## The fix

- Seen::look in fresh_rows.rs is now told each row's channel, from the drawn message's channel. Rows that are all another channel's do not count as the open channel's. This holds on the first look and when coming back to a channel.
- A thread's starter message belongs to its parent channel, so by itself it tells nothing.
- After 10 s (FOREIGN_MS), such rows count after all. So j and k are never dead where Discord shows another channel than the one it names open.
- cursor.rs passes the lookup.

## After the fix

Same check, with MICROCORD_LAG_MS=50:

- 5 of 5 runs passed. The cursor bar was on screen after all 20 clicks, each time at rows 634 to 681. Load was 13 to 27.

Then the spec review found two things, both fixed:

- A channel that took over 1.5 s to draw still lost its k. The wait (FIRST_DRAW_MS) is now 5 s.
- The 10 s fallback kept its start time when the channel was left and opened again with no key pressed elsewhere. It now starts over after 1 s without a look. One more host test (5 new in all).

On that final code: 3 of 3 runs with no added delay and 2 of 2 with MICROCORD_LAG_MS=100 passed, 20 of 20 clicks. Load was 18 to 27. With no delay the first click's bar was three rows up (all k moved). In the others it was on the newest message, once a row or two above it: a k pressed before the channel has drawn only brings the cursor there, as B182 decided.

## Not verified

- The person's own account and mouse. Microcord's disposable accounts and a virtual pointer were used.
- macOS and Windows.
- The 10 s fallback, live. It is covered by a host test only.
