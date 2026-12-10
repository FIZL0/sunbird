# R21: which key moves Discord's ring over rows, and the heap slot for it

## Question

Which key makes Discord Phoenix's own blue ring move over rows, and can the heap slot behind it be found by a diff and
hand-written?

Result: partial. Down and Up move the ring over the rows above the DM list (Friends to Quests). The slot is one 32-bit
word in the process [heap]. It was found by diff and hand-written, and the screenshot shows the ring on the written row.
Not done: DM rows and server channel rows, the mouse click and Ctrl+K tries, and the retest of R19a1's 58 words (queued
as R24 for the rows). Research only, no product change. Pass 1 has no saved screenshots (they showed private chats);
its results are my reading of them.

## What I did

- The tools are in `tools/`. `launcher.py` is a subreaper launcher that runs `scripts/dev-linux.sh vimcord-check` with a
  temporary area and serves snapshot, peek and poke over a unix socket. It is needed because ptrace_scope is 1 and
  Discord is a grandchild of the shell. `ctl.py` is the client. `diff2.py` is a numpy diff over the memory-address
  intersection of all snapshots, read in 4 MiB chunks. `check-r21probe.sh.txt` is the temporary area (kept as text only, not part of the scripts),
  which runs a command loop reading `next.sh`.
- Keys were sent with `wtype` using the WTYPE_US prefix of `check_keys`. Mouse input used
  `scripts/dev-linux/virtual-pointer.py`.
- Heap snapshots: rw-p anonymous and [heap] regions below a 600 MiB cut, 88 regions, about 621 MB per snapshot.

## Findings

- Pass 1 (keys on the DM list, after `1`, Return, `2`): `2` rings Friends, the first row of the channels pane above the
  DM rows. Down moved the ring Friends, then Message Requests, then Nitro, without opening anything. Up moved it back.
  Tab jumped to the Favorites server page, and Ctrl+Alt+Down went to the next server (a channel list), so neither moves
  the ring over rows. In R19a1 Down did not move the ring, and the ring was on the message composer there (after `j`
  opened a channel). So Down moves the ring only while it is on a row, which fits the R19a1 result.
- Heap diff: three positions (Friends, Message Requests, Nitro), then Message Requests again, with two idle snapshots per
  position and one more after a Down and Up. A word is kept if it is stable per position, differs across the three
  positions, and returns to its first value when the ring returns. Of the 5408 words that pass, filtering to values
  below 4096 leaves 366, and filtering to consecutive steps (+1, +1) leaves 18.
- The first diff matched regions by identical start and length, so it dropped [heap], which grows between snapshots.
  `diff2.py` intersects by address instead, and [heap] is then included. That was the miss.
- The slot is the u32 at the [heap] start plus 0xe5522c. In the run that was diffed, that is address 0x561ae75e122c,
  with [heap] at 0x561ae678c000-0x561ae93f5000. ASLR moves it on each run, so each run needs its own diff. The word holds
  105 for Friends, 106 for Message Requests, 107 for Nitro, 108 for Shop and 109 for Quests, which is the row's index in
  the list plus 105.
- A write of 108 while the ring was on Nitro redrew the ring on Shop, but only after a pointer nudge forced a repaint,
  and Down from there went to Quests. A clean test then wrote 105, 106, 107, 108 and 109 in turn, and the ring drew on
  Friends, Message Requests, Nitro, Shop and Quests each time (`hand-written-ring.png`). The word's neighbours are u32 1
  just before and u32 0x60 just after (raw bytes in `slot-readback.txt`).
- The other words of the consecutive class (17 of them, including nine that hold 105, 106 and 107 at the same positions,
  and the 14, 15, 16 and 15, 16, 17 runs) did not redraw the ring when written. They look like copies or downstream
  values. Writing the slot with Discord idle does not repaint until the next pointer move or key. Down after a write
  continues from the written row, so the write changes the real state, not only the drawn copy.
- In the sweep of 154 small-integer words (written with their first-position value, one at a time), the write of 0x1e1
  into 561ae7ac9f48 was followed by Discord being gone (every later poke failed with no such process). I take it as a
  crash, but did not read the log. The words before it in address order were tested, and only the slot redrew the ring.
- Correction to R19a1: its 58 positional words were not retested by address here, because heap addresses move per run
  and R19a1 did not keep the list. Its test was also weak, since the ring was on the composer and not on a row, so
  R19a1 did not show that those words are not the ring. This run's slot is a different word. Whether the R19a1 words
  are copies or downstream of it is not settled.
- Not found: why `j` in pane [2] opens the next channel and moves the ring to the composer. The slot is the ring on a
  list row. `j` goes through Alt+Down, a channel switch, and that path was not diffed. One possibility for vimcord to
  check is that it could set this slot, which is not a plan.

## Not verified

- The slot in the DM rows. The ring was tested only over the Friends, Message Requests, Nitro, Shop and Quests rows above
  the DM list, not over DM rows. Down past Quests into the DM rows was not run. The same list probably uses the same
  slot, but that is untested.
- Channel rows of a server list.
- Whether the same word exists in another run at the same offset from [heap] start. Offsets were not compared across
  runs. The first run's candidate was found by the same diff in two separate runs, but the addresses differed and were
  not compared.
- Mouse click then Down or Up, and Ctrl+K switcher then Down. Those were not judged, because the state had left the DM
  list before they could be tested.
- The rest of the 154-word sweep after the crash.
- Windows and macOS.

## Cleanup

- Heap snapshots (about 5 GB) and screenshots that showed private chats were deleted. The committed screenshot is cropped
  to the five nav rows.
- The probe area and its `source` line were removed from the scripts, which match main again.
- Headless sway and Discord were ended.
