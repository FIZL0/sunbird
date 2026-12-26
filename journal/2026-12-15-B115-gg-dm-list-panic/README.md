# B115: g g in the DM list makes Discord panic at any load

Fixed on 2026-12-25 by the wheel-based g g the person picked (DECIDE taken after 48 h).

The sections from here to "Result" are the 2026-12-15 record, from before the fix.

## Reproduction on main (before)

Check: `VIMCORD_CHECK_AREAS=list_hold sh scripts/dev-linux.sh vimcord-check`, with
LIBDISCORD_DATA_DIR=~/.local/share/discord-phoenix and SUNBIRD_LOG set to a file in my
session scratchpad. Ambient load, no busy loops of mine.

- main1 (main's code, 9963559a, load about 14): FAIL 'g g in the DM list: the ring goes to Friends
  (unchecked)': vimcord logged no end of the walk in 15 s. Discord panicked about 2.7 s into the
  walk: 'attempted to dereference an ArenaRef after its Arena was cleared' (gpui-pre
  arena.rs:257). The backtrace is unsymbolized ('<unknown>' frames).
- b98a (the whole tree as it was at B98's merge, b4950b1e, built in a scratch worktree): the
  same panic on the same step. B98 saw 0 panics in 6 runs on that code on 2026-12-14.
  So no commit since B98 caused it. Discord's binary is unchanged since 2026-10-15, so what
  changed is outside the code: this account's data or the date.

## Where the ring is when it panics

Temporary probes, never committed: a log line of the ring's key (`ringed-row`, kind and id) at each
read of g g's walk and at each key vimcord takes, and a picture of the DM list every ~120 ms during
each walk step.

- probe2 (load about 14): the first g g began on Friends (key kind 3, id 1) and ended (no move). G,
  then g g from the last DM: the ring moved about 15 rows a batch, its key read kinds 3 to 13 and
  ids 54 to 308, then read (kind 1, id 100) at 2466 ms. Discord panicked 92 ms later. The frame
  after that last batch was never drawn: the pictures show the ring at the list's bottom edge,
  mid-list, the list scrolling up.
- wheel1 (load about 14): G, then the virtual mouse wheel scrolled the DM list 120 lines up, to
  its top: no panic. The top reads Friends, Message Requests, Nitro, Shop, Quests, the 'Direct
  Messages' header, then a DM with a pin mark (a pinned DM). Then G again and g g: the ring's
  key read (kind 1, id 100) at 2562 ms, and Discord panicked 84 ms later.
- So both panics came right after the ring's key became (1, 100), in two Discord starts. B97 read
  Friends (3, 0x1) and Message Requests to Quests as (1, 0x60) to (1, 0x63), so (1, 0x64) is
  likely a row of the list's top section, after Quests. Drawing it is not the panic: the wheel
  drew it.
- keys2 (load about 14): G, wheel to the top, Home, then j eight times (one row each, with the
  top rows in view): no panic. Ringing the top rows while they are in view is safe.

## F46's input-dispatch hook ruled out

T87 caught the panic's backtrace, and frame 103 is Sunbird's `dispatch::detour` (F46's hook on
GPUI's window input dispatch). Every input dispatch passes through it, and B98 and T78 ran with it
and saw no panic. To rule it out, nod1 ran list_hold with a temporary runtime that did not install
the hook (no 'window dispatch' line in the log). Load about 14. The first g g passed (it began on
Friends), G passed, and the g g from the last DM panicked the same way, 85 ms after the ring's key
read (1, 100). So F46's hook is not the cause. The change was reverted.

## The cause

The pictures of nod1's g g, up to the panic: the ring sits at the bottom edge of the view and each
batch scrolls the list about 15 rows up. In the last frame before the panic the top row in view is
a DM. Above it, as the wheel showed, come only another DM, then the pinned DM, the 'Direct
Messages' header and the top section (Quests, Shop, Nitro, Message Requests, Friends). The last
batch's Ups go as far as the rows Discord has drawn above the view (B85), and that batch stopped on
the row with key (1, 0x64), right after Quests' 0x63: the pinned DM, drawn but still above the
view. Discord panicked drawing the frame that should have scrolled it into view.

Why it began on 2026-12-15, at any load, about 2.5 s into a walk from the list's bottom:

- Where a batch ends depends on the list's length and on where the walk began. Since the list
  changed, the walk from the bottom has ended a batch on the pinned DM every time (3 of 3 here, 9 of
  9 in B107).
- Under load each batch moves fewer rows. B107 saw the panic 8 to 11 s in, as the ring neared the top.
- B85's single paced Ups stopped on every row, and they panicked 2.7 s into the walk too. Batches of
  40 got past then, because no batch ended on that row.
- j steps over the pinned DM with it in view did not panic (keys2).

So any walk of Ups that lets the ring stop on the pinned DM while it is above the view crashes
Discord. Discord's own Up key, held by a person, would too (not tried).

The key ids shift between starts. rr1's panic came 92 ms after (1, 103), so the pinned DM's id
cannot be known ahead of time. Kinds do not tell the top rows from DMs: DM rows read kind 1 too.

## Fixes tried (all temporary, in probes.diff, none kept)

- home1: g g sends Home, Down, Up, 300 ms apart, instead of walking. From the last DM, Home and Down
  changed nothing (same key, the ring still on the last row in the pictures), and Up moved it one
  row. Return did not open Friends. Home does not ring Friends from there on this build.
- rr1/rr2: g g writes Friends' key with `ring-row`, then sends one Up. Friends' key is the one the
  ring read when a g g walk ended on the first row (3, 1 in rr2, the same as in probe2 and B97).
  rr1 never got there: its first g g began at the list's bottom with no key known yet, walked and
  panicked. rr2 (probe: wheel to the top, a click on Friends, g g to record the key, G, Return, 2,
  g g by ring-row): no panic, ring-row returned Ok, but 300 ms later the slot read the ringed row's
  key again (Discord wrote it back). The Up then moved the ring one row, and Return opened that
  DM, not Friends.
- What stays: only a scroll that does not move the ring keeps the pinned DM from being ringed above
  the view, and wheel1 showed the wheel scrolls the whole list safely. `ui.scroll-at` (F46) is that
  wheel, but:
  - it fails until a real wheel has scrolled the message list or the DM list once since Discord
    started (it copies a real wheel input), so a first g g would still have to walk;
  - vimcord does not know where the DM list is in the window, in pixels, to aim it.
  Both are runtime work, outside this task's files. So this needs a person's choice (see the ask).

## Result

The earlier session (2026-12-15) ended blocked on a DECIDE. The fix is in "2026-12-25: wheel-based g g" below.

## 2026-12-25: wheel-based g g

g g now wheels the list to its top instead of walking Ups. This is the fix the person picked
(DECIDE taken after 48 h).

Code: plugins/vimcord/src/press.rs `wheeled_to_top`, plugins/vimcord/src/dm_list_walk.rs
`UP_WHEEL_STEPS`, `FirstRows`.

### What g g does now

- It asks the runtime's `scroll-at` to wheel the channel list 5000 lines up at (180, 300), the
  same place B79 scrolls for its ring. F52 made `scroll-at` work from Discord's start, so the old
  journal's two objections (it needs a real wheel first; vimcord does not know where the list is)
  no longer hold.
- Home at 0 ms runs the wheel. It runs on Discord's next input. At 1000 ms `ring-row` puts the ring
  on the list's first row, by its key. Down at 1200 ms and Up at 1400 ms draw it there. 400 ms
  later it reads the ring. On the first row, it logs "walked Up by the wheel: ... the ring is on
  the first row". Otherwise it forgets the key.
- vimcord learns each list's first row key when a walk begins with the ring known to be on the
  first row (as B79's ring place says), and when g g's walk of Ups ends. Lists are told apart by
  the open channel's server name; the DM list has none. Until then g g walks Ups as before. Filed
  B185 for that gap.
- G is unchanged.

### Tried and failed today

- fix3: wheel, then Home three times (0, 400, 1200 ms). Both g g steps passed, no panic, and the
  list was at its top. But Home rang the "Find or start a conversation" button above Friends.
  Ctrl-d after it moved nothing, and Return opened the quick switcher.
- fix4, probe1, probe3: wheel, Homes, then Down and Up. A ring-key log at each step showed Home,
  Down and Up all went to the row Discord keeps the ring on (the last DM, out of view after the
  wheel). The key never changed and no ring showed. probe1's first g g failed for another reason:
  the open DM, left by fix3, was far down the list, so Discord's Tab after the focus jump entered
  no row (the check's precondition, T21). Probe2 and probe3 used a temporary pointer click in
  check-list-hold.sh to restore that state. Never committed.
- probe2: the temporary click landed on a group DM and put Discord's focus in its message box. The
  probe's Up then opened the person's last message there for editing, and the check's next Return
  saved it unchanged (same text, no "edited" mark seen in the next picture). No text changed. Noted
  under the Real accounts rule. The click was moved to click the pinned DM after wheeling the list
  to its top (probe3 on), which did not touch the message box.
- probe5 (wheel, ring-row, Down, Up): the whole list_hold area passed.

### Before (main)

- The 2026-12-15 main1 run in the section above is the before capture: main's code panicked on
  'g g in the DM list'.
- Today main's code did not panic. main1 (2026-12-25, load ~37) failed earlier ('g g and Return in
  the DM list did not open Friends', Discord's main thread stalled 2 s). main2 failed earlier ('2:
  the channels pane (a server's list)' left the status bar). main3 and main4 (main at 6d48da05, run
  from a scratch worktree with the same temporary click) passed the whole area with no panic: main's
  walk of Ups from the last DM reached Friends in 10 batches. So on 2026-12-25 the panic did not
  show on main in 2 runs that reached the step. R79 (2026-12-21) saw Discord alone panic on batched
  Ups in 2 of 10 walks.
- Other failures today were load flakes at loads 40 to 70: fix1 and fix2 stopped at the start
  ('open a channel (Ctrl+K Return)'), probe4 at the keychain.

### After (this branch)

- fixA, fixB, fixC: VIMCORD_CHECK_AREAS=list_hold, LIBDISCORD_DATA_DIR=~/.local/share/discord-phoenix,
  SUNBIRD_LOG in the session scratchpad, ambient load (about 16 to 35). fixA and fixB passed the
  whole area, "vimcord-check passed: no panic, every key had its effect", with 0 "panicked" lines.
  Both g g in the DM list and a server's list logged "walked Up by the wheel ... the ring is on the
  first row". fixA ran before the review fix (a key that cuts g g short keeps the first row's key),
  which does not touch the check's path.
- fixC: FAIL at 'g g in the DM list': "the wheel still scrolled the DM list (8476 pixels moved)".
  Its pictures a, b and c all showed the list at its top with Friends rung, and the log read "the
  ring is on the first row". Only c had a hover highlight (an animated nameplate and a close
  button) on the DM row under the check's own pointer. A check flake in check_dm_list_at_end, not
  g g: filed T149. No panic.
- fixD, fixE, fixF, in a row (load 14 to 41): all passed the whole area, "vimcord-check passed: no
  panic, every key had its effect", 0 "panicked" lines, both 'g g in the DM list: the ring goes to
  Friends' steps passed, and every g g in the DM list went by the wheel and ended on the first row.
- In fixD, the server list's last g g (from its first row, after Ctrl-u) read another key after
  its steps ("the ring is on Some(1438814044179), not the first row 1039382085659"), though the
  check's pictures showed the ring staying on the first row. vimcord forgot the key, as meant. Why
  the key changed is not known.

## Not verified

- The first g g in a list before vimcord learned its first row still walks Ups (B185).
- That the panic is gone on this account: it did not show on main today either, so the after runs
  prove the wheel path works, not that it removed a panic seen today.
- Why fixD's server-list g g read a different key after its steps while its pictures showed the
  ring on the first row (see After). A server list's next g g then walks Ups until the key is
  learned again.
- A learned key that is not the first row (if Discord started with the ring elsewhere) would be
  rung as if it were. Not seen.
- A physical keyboard; only wtype.
- That the row with key (1, 0x64) is the pinned DM. Shown by the key's place after Quests and by
  the rows in the pictures, not by reading the row itself. Unpinning it to test would change the
  account, which AGENTS.md forbids for a test, so a person has to do that.
- Whether Discord's own Up key, held without vimcord, crashes the same way (not tried).
- Whether a pin on another account's DM list crashes the same way (one account here).
- g g by the wheel in a server's channel list on a server whose name another server shares: vimcord
  tells lists apart by the server's name, so two such servers would share one learned key (it is
  forgotten when the ring does not stay on it). Not tried.

## Privacy

Pictures were looked at locally, in the session scratchpad, and are deleted. None committed.
Discord's logs stay in the scratchpad.
Today's (2026-12-25) pictures were looked at locally and will be deleted. None committed.
