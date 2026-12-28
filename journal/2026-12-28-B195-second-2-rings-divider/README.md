# B195: every second 2 rang the pane divider

Result: fixed, as `mc_voice` shows on Microcord in 3 of 3 runs. In a server's channel list, 2 now rings the row that G or Ctrl-d left the ring on. Before the fix, once G or Ctrl-d had left the ring on a row, every second 2 rang the pane divider instead. There G, Ctrl-d and Return do nothing.

This is Microcord's own test setup with vimcord for Discord Phoenix desktop, not the person's account on Discord's real servers.

## Bug

Vimcord (Vim keys for Discord Phoenix desktop), channels pane in a server. Once G or Ctrl-d had left the ring on a row, every second `2` rang the pane divider. G, Ctrl-d and Return do nothing there.

## Before (the check failing on main)

Unchanged code. `scripts/dev-linux/check-microcord.sh`, `mc_voice`, printed `NOTE: 2 rang no row (ring: divider), try 1` twice. The stricter `mc_voice` on main's `plugins/vimcord` printed `FAIL: 2 rang no row of the channel list (ring: divider)` and `RESULT mc_voice: FAIL`.

## Cause

Measured with temporary logging of the ringed row's key. Key 2 moves Discord's focus to the servers list, then to the channel list. Then vimcord sends Shift+Tab, Tab (B75). That is needed in the DM list, where the jump lands on the list itself. In a server the jump already lands on a row.

- When the row is the open channel's (key 0x31/1), the two keys come back to it.
- When the row is the one G left (0x7b/1), they end about 5 ms later on the divider (0x8/1).

Likely, not proven: the open channel is the list's tab stop. So Shift+Tab goes to it, and Tab goes on past the list. The guess in the task was nearly right. Discord's remembered row matters, but it is the Tabs, not the jump, that land on the divider.

## Fix

New `plugins/vimcord/src/left_row.rs` (`LeftRows`). It keeps the key of the row the ring was left on, once per visit to a channel list, up to 64 visits. It reads the ring before each key vimcord takes there, and once more just before the jump.

When the jump lands on such a row, `press.rs` `focus_pane_list` sends no Shift+Tab, Tab. So 2 now rings the row left there. g g's own re-entry of a wheeled list (`enter_first`, B185) still sends them. Where the focus cannot be read, the open server's name decides.

## Tried and dropped

1. `current_place().guild`: always none on desktop.
2. The server's name (`current_place_names`) alone. It still named the server 0.8 s after a click on Home, so 2 then rang nothing in the DM list.
3. Keeping only one row. A visit to the DM list replaced the server's, and the divider came back. So one row per visit.
4. Reading the row only before each key. The spec review pointed out that Escape right after Ctrl-d could be read too early. The read before the jump was added. That failure was not itself seen.

## Live cases on the fix

Temporary, on Microcord, not committed. Each one rang a row.

- 2, G or Ctrl-d or g g, Escape, 2, six rounds.
- Ctrl-u, Ctrl-d and G, each followed at once by Escape, then 2, three rounds.
- Clicks between Home and the server, and onto Friends, with 2 pressed 0.8 s and 0.1 s after. An earlier version also used 3 s and 0.3 s.

## The check

`mc_voice`'s NOTE and its retry are gone. It is a check_fail now.

## Host tests

`left_row_tests.rs`, 6 tests. 232 host tests pass.

## After

`scripts/dev-linux/check-microcord.sh mc_voice` on the final code, 3 runs at load 7 to 9: `RESULT mc_voice: PASS` each time, and all 9 presses of 2 printed `2 rang: row`.

`mc_first_gg` and `mc_dm_send` on the same code: PASS, with no panic.

## Not verified

- The real Discord account.
- A start where `ringed-row` cannot read the focus. The fallback has only a host test. There, 2 within about a second of a click on Home may ring nothing in the DM list.
- A row the ring got to by a mouse click.
- A server's channel list longer than the screen, or with categories.
- High load.
- Windows and macOS. The focus jump is Linux only.
- Clippy: not installed for the pinned toolchain.
