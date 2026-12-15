# T79: run the checks T46 skipped: ring without a list update, other servers, Windows and macOS

## Question

T46 met the ring on a server's channel list, but it did not check three things:

1. The ring drawing with no list update after the write.
2. The same on other servers.
3. Windows and macOS.

## Result

Not done. Blocked.

- In 5 starts, chain A (ring_slot.rs, T39's walk) missed at every read. No row key could be read, so no write was made.
  Checks (1) and (2) need a key, so neither ran.
- Check (3) does not apply as written. ring_slot.rs and the ui.ring-row calls are compiled for Linux only.
  There is no code to check on those systems. It needs a port first.
- Filed as B108: chain A missing on every start. T79 waits on it with --after.

## How it ran

- Discord Phoenix was signed in on this computer, the same Oct 15 build as T46. Its data folder was
  ~/.local/share/discord-phoenix.
- Command: `R30_AREA=t79 python3 journal/2026-12-10-R30-ring-row-miss/tools/launcher.py <scratch work dir> <repo>`.
- Temporary edits, all reverted before the commit:
  - B97's probe thread (journal/2026-12-14-B97-ring-row-id-per-start/tools/probe.rs) pasted into ring_slot.rs and
    started at the top of start() in lib.rs.
  - A source line for tools/check-t79.sh in scripts/dev-linux/vimcord-check.sh.
- Steps are in tools/check-t79.sh, committed beside this README.
  - Runs 1 and 2 used a first version that stopped when server A's keys did not read.
  - Runs 3 to 5 walk six servers and say HIT or MISS for each. On the first hit they run the wait-only tests, then
    T46's pointer test on the other hit servers. With no hit they fall back to the DM list.
- Runs 1 and 2 missed on the first server and stopped. Runs 3 to 5 missed on all six servers and on the DM list.
- I stopped after 5 starts. R47 saw about a 50% miss rate, so 5 misses in a row is about 3% likely. The misses look
  systematic now, not flaky.

## Numbers

- Miss shape, the same in every start:
  - The static points to a 0x90-byte array (header 0x91, 136 bytes, 17 words).
  - Seven entries reach a Z pointer, but none reaches a page with header 0x4070 or 0x4071.
  - Entry 3's page pointer reads 0x480000026024848d. Entry 4's reads 0x78650073722e6575, which looks like ASCII.
    Entry 8 reads 0x1.
  - Entries 0 and 1 are not pointers: 0x1e6bf89468ae7d65 and 0xe52948e29eedf430. Their words were the same in all starts.
  - The other entries are small numbers: 0x11c, 0xc, 0x4, 0x0, 0x2f.
- The runtime's ringed_row() returned Err(Failed): "ring row: chain A missed (NoPage)".
- The launcher's own replay of chain A in /proc found no page (pages=0).
- The ring itself drew normally. ring.py found one ring in the channel list column (x 84-352) at every read.
- vimcord-check printed "passed: no panic, every key had its effect". The launcher logged exit 1, as in T46, T71 and B97.

## Cleanup

- The probe lines were reverted. The three temporary edits are gone.
- The screenshots were deleted without viewing. They show private chats.
- The Discord log /tmp/sunbird-vimcord-check.log was deleted.
- Git status is clean, apart from this journal.
- The installed vimcord.wasm is a dev pack of this branch. Its plugin code is the same as main.

## Not verified

- (1) The ring drawing with no list update after a write. Not run, because no key was read.
- (2) Other servers. Not run, because no key was read on any of the six servers.
- (3) Windows and macOS. No code exists there; the call is Linux only. A Windows VM is on this machine, but Discord
  Phoenix is not signed in there, and there is no ring_slot code for it.
- Whether the misses come from Discord's state (account data, server-sent config) or from this machine. Not looked into.
