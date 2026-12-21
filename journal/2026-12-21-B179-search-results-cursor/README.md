# B179: with search results open, j and k stay on chat messages

Result: fixed on the installed Linux build. With search results open, j and k visit only chat messages, in order, and no result is highlighted.

## Before the fix (main's code)

The check ran on 2026-12-21 with the app user (scripts/dev-linux.sh app-user) in headless sway, with the installed Discord on the development channel. In a text channel: `/`, a word, Return, then k from the newest message.

- Check FAILED on main. The 3rd k's message was also a search result, and it was highlighted in the results panel as well.
- The 7th k highlighted a result dated 6/18. The cursor jumped there from a chat message of 11/3, past all the chat messages between.
- The 8th k showed the same result still highlighted. Then the cursor was back in the chat.

## Cause, from the trace

A temporary trace of each render showed the cause. The trace lines were removed.

MessageRow::render draws rows for the chat, and also for search results, pins and the inbox. The host noted every one. Chat rows are drawn from one function of Discord's, the one that loads the useMessageConversation text. The other lists reach the render from elsewhere. In the trace, the inbox and pins popups also rendered rows that way, so they had the same fault in principle.

## What changed

- `crates/sigs/src/locate/message.rs`: finds Discord's chat row function, MessageRow::chat_row.
- `crates/runtime-desktop/src/row_callers.rs`: new. Reads the nearest 12 return addresses.
- `crates/runtime-desktop/src/message_cursor.rs`: notes a row, and shows the cursor, only when MessageRow::chat_row is among those addresses. Where that function is not found, all rows count as before, and the log says so.

## After the fix (final code)

Same steps: 9 k and 3 j, with a screenshot each. Every chat message came in order. No result was highlighted, and the message that is in both lists was not either.

Host tests: rows_of_a_second_list_are_not_on_screen, the_calls_above_are_found.

The locator finds the function on the pinned and previous builds (2.0.101652, 2.0.101321) for Linux, Windows and macOS x86-64 (scripts/check-discord.sh). Linux pinned builds fail that script on "page scroll", which this task did not touch. B154 is about that for 2.0.101321. The installed Discord is a development build, not the pinned stable one: the render sits at another address.

cargo check for x86_64-pc-windows-gnu and clippy have no complaint about these files.

## Held j and k, for the cost of the stack walk

`VIMCORD_CHECK_AREAS=cursor_walk scripts/dev-linux.sh vimcord-check` passed on the final code, at load 12 to 14. Held k: 71 moves of 72 repeats, longest gap 51 ms. Held j: 71 of 72, longest gap 31 ms. B126b measured 69 to 71 moves and gaps up to 66 ms.

## Tried and dropped

- Only the render's direct return address, through a small assembly shim. It worked on the installed build, but stable 2.0.101652 calls the render through two adapters, so the direct address says nothing there.
- The text "msg-flash" as the anchor. It is missing from the pinned builds.

## Not verified

- The pinned stable builds, Windows and macOS were checked by the locator only, not run live.
- macOS arm64, and builds that draw rows without the render (Linux 2.0.100825), still note every list's rows. Filed as B180.
- r, e, x and p on a result were not pressed. The cursor no longer lands there, and p changes the account.

## Put back

The trace lines were removed.
