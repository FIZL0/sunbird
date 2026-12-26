# B185: g g wheels the list from the first press, with no first row's key needed

Fixed on 2026-12-25 in the branch task/B184's code (`git diff main...HEAD`). Found by B115's wheel-based g g, which needs the first row's key, and by a check that ran g g with the key already known.

## Why F25's check missed it

F25's checks covered focus-list's arguments, the pane keys in the keymap, and that `2`, `j` only moves the ring. g g in the channels pane did not walk then: the walk of Ups came later (B75, B85), and the wheel with a learned key later still (B115). B115's check ran g g from Friends first, so the key was already known when the g g after G ran. Nothing ran a first g g in a list with no key learned.

## Before (the check failing on main)

Check on main's plugin code, with only a temporary ring log added: a new area `scripts/dev-linux/check-microcord.sh mc_first_gg` (Microcord, a disposable account, 40 extra group DMs), keys `2`, `j`, `j`, `G`, `g g`.

- log: "the channel list's first row is not known: walking Up", then "walked Up: 6 steps in 3762 ms"
- `FAIL: the first g g after j, j, G did not go by the wheel to the first row`, `RESULT mc_first_gg: FAIL`
- No panic in that run.

## What the probe found

A temporary interactive probe, removed afterwards:

1. The ring's key is Discord's keyboard-focus slot, and Discord gives a row a new key within one start. Friends was 0x26/1 at the first `2`, and 0x28/5 after `j` opened Nitro, which adds a row to the DM list. G and the wheel alone kept the key. So learning the key at the first focus, the task's first idea, would go stale after `j`.
2. B115's learning "when the walk began there" had a race. Right after the focus jump it read the search button's key (0x76/17) as the first row's, then said "the ring is on the first row" with the focus on that button.
3. Tried and failed: writing a key that names no row, then Down and Up. Discord's focus drops off the list and no key moves a ring. A focus jump straight after the wheel fails too, as the focused row is not drawn.
4. What works with no key known: wheel to the top, Shift+Tab off the undrawn row, the focus jump (servers, then channels), Shift+Tab, Tab. The ring is then on the first row. Seen for the DM list from the last DM, for a long server list, for a server list short enough to show whole, and from a focus on the pane divider.

## The fix

Code: plugins/vimcord/src/press.rs (`ring_first`, `ring_known_first`, `enter_first`, `ring_left`) and plugins/vimcord/src/dm_list_walk.rs (`first_row`, `UP_WHEEL_STEPS`, `UP_LEAVE_MS`, `FirstRows`).

- g g always wheels when `scroll-at` works. A known key is rung, then checked with one more Up, which must move nothing.
- If the key is unknown or stale, g g enters the list as in (4) above. It sends Ups with the list at its top (rows in view only), then a Down and two Ups. The first row is proven only if the Down leaves it, the first Up comes back and the second moves nothing, and its key is learned then. The racy learning at the walk's start is gone.
- Ups are walked only when `scroll-at` refuses.

## After

- Host tests for the learning: `only_the_first_row_is_learned`, `a_ring_that_cannot_be_told_is_not_learned`. 212 host tests pass.
- `mc_first_gg` PASS, with three g g steps, each followed by Return opening Friends: key unknown 2655 ms, key known 2000 ms, key stale after `j` onto Nitro 4254 ms.
- The spec review found that the first version proved too little: a Down and an Up come back to any row with one below it. The second Up and a mid-list host test were added for it. The numbers above are from after that; the first real-account run below is from before it.
- On the real account, `VIMCORD_CHECK_AREAS=list_hold sh scripts/dev-linux.sh vimcord-check`, with `j`, `j`, `G`, `g g` now its first keys in the DM list (new step `check_dm_list_first_gg`): "walked Up by the wheel in 2267 ms: the ring is on the first row". The whole area passed, 0 panics, load about 17 to 20.
- The same run again on the final code (load 18 to 25): FAIL at 'G after the held j: the ring is on the last row already', in the servers pane, before any key in the channels pane. This change does not touch that pane, and the step passed in the run before. Filed as T150. Every other step passed: the first g g took 2804 ms, all five g g in the DM list and the server's list ended "the ring is on the first row", 0 panics.
- check-bare-return-test.sh got a stub for the new step.
- The screenshots of the real account were deleted without being looked at. None committed.

## Not verified

- g g at high load (85 and up).
- A physical keyboard (only wtype was used).
- A list of one row: its first row cannot be proven, so g g logs "not known to be the first row" and the key is not learned.
- Whether the B115 panic is gone for good. It did not show on main today either.
- Windows and macOS (`scroll-at` is Linux only).
