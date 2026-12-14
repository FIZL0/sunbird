# T49: R30's two skipped checks: ring-row's own write path, and the refocus order

## Question

R30 (`../2026-12-10-R30-ring-row-miss/README.md`) skipped two checks.

1. The ring-row call's own Linux write path. R30 wrote through `/proc/<pid>/mem`, not through the call.
2. The order of vimcord's refocus (Shift+Tab, then Tab) relative to the write.

R30's own Check asked for a headless-sway vimcord-check probe. It reads the slot before and after a write in the DM list after G, and it reports the ring's position.

## Result

Check 1 is covered by later live runs that went through the real call. T39 (`../2026-12-11-T39-ring-row-channel-list/README.md`) and T31 (`../2026-12-11-T31-ring-row-header-0x4070/README.md`) added a temporary debug shell route. It called the real `ring_slot::ring_row(id)` and read the slot.

- T39: every call returned Ok. The slot then held the written id (channel list).
- T31 runs 1 and 2 (areas t31chan and t31dm): 30 calls over the DM list and the channel list, header 0x4071 at every call.
- T31 run 3: the call's re-check read header 0x4070 and returned Ok. The slot held 106 (DM list).
- F47a's live run also used the call (DM list).

So the Linux write path (walk, header re-check, `process_vm_writev`) has run live and writes the slot. None of these runs did the exact R30 setup. That setup is a write in the DM list right after G, with the list scrolled to the last DM, and the slot read before and after.

Check 2 is answered from the code, not live.

- F47b's commit c5eb892d (later reverted in 01466766) changed `plugins/vimcord/src/press.rs`, `press()`. When the list had no focus, `refocus_list(pane)` ran first. It calls `focus_pane_list`, which calls `focus_list` (waits until Discord's focus reaches the list), then `send_key` for Shift+Tab and Tab.
- `ring_or_walk` then called `ring_row(row)` in the same press.
- In `crates/runtime-desktop/src/shortcuts.rs`, `send_key` and `send_code` only queue the key (WAYLAND_SENT) and wake GPUI's thread. They return before Discord handles the key.
- `ring_row` (`crates/runtime-desktop/src/ring_slot.rs`) writes the slot at once with `process_vm_writev`.

So on a press that refocuses the list, the write most likely lands before Discord handles the queued Shift+Tab and Tab. R30 run B showed that Shift+Tab then Tab puts Discord's last rung row back in the slot. That supports R30's guess for F47b run 3: the Tabs overwrote the write. It is a race. If GPUI drains the queue before `ring_row`'s walk finishes, the write would come last. This is not timed. If `press()` runs on GPUI's own thread (not checked), the queued Tabs cannot be handled before `press` returns, and the write always comes first.

vimcord today has no ring-row caller, because F47b was reverted (see the T38 and T40 commits). So neither check changes the product. No code changed.

## What I did

- Read the journals of R30, T48, T39, T31, T69 and F47b's commits.
- On 2026-12-14 ran `VIMCORD_CHECK_AREAS=dm_ring sh scripts/dev-linux.sh vimcord-check` to try the live check. Discord Phoenix opened on its login page ("Welcome back!", a QR code, and the banner "This build expires in 6 days"). Every step failed and the check exited 1.
- Deleted the screenshots, because the QR code is a login code. Deleted `/tmp/sunbird-vimcord-check.log`.
- The installed build is still the one R28 measured (`~/.local/opt/discord-phoenix/bin/discord-phoenix`, dated 2026-10-15).
- Read the code paths above.

## Not verified

- The live R30 setup: a ring-row call in the DM list after G, with the slot read before and after and the ring's position. Discord Phoenix is logged out on this machine. Only a person can log in (QR code or password). `~/.claude/ACCESS.md` has no Discord login, and T41 already asks for one.
- The live order of the write and the refocus's Tabs, meaning whether GPUI ever handles the queued Tabs before the write. This is read from code only, not timed.
- Whether it matters for the product. vimcord has no ring-row caller now.

## Next

Once Discord Phoenix is logged in (T41), and if vimcord uses ring-row again, do one of two things. Call it only after the refocus's Tabs have been handled, or skip the refocus Tabs when a write follows. Then rerun R30's DM-list-after-G probe through the call.
