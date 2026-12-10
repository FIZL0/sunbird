# F47a: the runtime puts the list's row ring on a row (ui.ring-row)

## What I did

- New `ui.ring-row: func(id: u32) -> result<_, ui-error>` in `wit/ui.wit`. It is wired through `Platform::ring_row` in `crates/runtime/src/platform.rs` (default: not-on-this-platform), the wasm import in `crates/runtime/src/wasm/imports.rs`, and the Linux desktop platform in `crates/runtime-desktop/src/lib.rs`.
- `crates/runtime-desktop/src/ring_slot.rs` walks R28's chain A:
  - the static at base+0x18ae00a8 points to an array (its size is read from its malloc chunk header, at most 0x1000 bytes);
  - each entry goes to +5248, then +6440, which gives page+0x10, so `page` is that value minus 0x10;
  - the page passes when the u64 at page-8 is 0x4071;
  - the slot is page+0x3fdc.
- The walk passes only when every entry that passes names one page. Two pages means refused, since it would not know which one is the list's.
- Reads go through `Os::read_memory` (process_vm_readv, so unmapped memory gives an error, not a fault). The write of the u32 id goes through process_vm_writev on this process, so a page freed since the walk gives an error, not a crash.
- Id 0 is refused as invalid.
- Any miss logs "ring row: chain A missed (<why>)" and returns `failed`, so the caller falls back to Down/Up keys.
- Why the runtime: AGENTS.md keeps native memory access (phoenix.native) out of plugins. Vimcord cannot do this itself.
- The brief listed `crates/runtime-desktop/src/js/ui.rs`. I did not add the call to the JS `phoenix.ui` object. Vimcord (its one user, F47b) is a wasm plugin and reaches the call through `ui.wit`. The wasm import lives in `crates/runtime/src/wasm/imports.rs` and `platform.rs`, which the brief did not list.
- Tests are in `crates/runtime-desktop/src/ring_slot_tests.rs`. They walk a fake memory image:
  - hit through any array entry;
  - wrong page header gives no hit;
  - no entry passes;
  - two pages are refused;
  - the same page from two entries passes;
  - unreadable or odd array: static not a pointer, chunk size too big, size larger than readable.
- Decision: the wit doc says the ring draws within a second, or at the latest at the list's next update (a Down or Up key, a row opening). The live check saw the first; R28 saw a write with no trigger change nothing in 1 s.

## Live check

- `vimcord-check` (headless sway, Linux discord-phoenix, the R28 build) with a temporary area and a temporary vimcord probe, both removed afterwards and not committed: in the DM list (1, Return, 2), G called `ring_row(108)` (Shop), waited 1.5 s, then sent Down and Up.
- The log read `ring_row(108) -> Ok(())`. Ring pixels (0,176,244), by R27's `ring.py`: before G y 134-177; 1 s after G, before the probe's Down and Up, y 254-297 (Shop, as in R28); after Down and Up still y 254-297. So the ring moved on the call alone, and the key steps then started from the written row.
- Screenshots were deleted after reading the ring positions (they showed chats). The probe's vimcord.wasm in `~/.local/share/discord-phoenix/sunbird/plugins` was replaced with a clean dev pack of this branch.

## Not verified

- Windows and macOS: the call is Linux only (others return not-on-this-platform). The offsets are from the Linux discord-phoenix build that R28 measured.
- Another Discord build: the chain's checks should fail and return `failed`. This was not run on another build.
- The server channel list through the call. R27 says it is the same slot word, but this was not run.
- How a caller learns a DM row's id. The ids are Discord's own (Friends 105, Message Requests 106, Nitro 107; DMs have others, such as 0x14094). F47b needs a way to know them. A read of the slot's current id would help; it is not built and was not asked for.

## Next ideas

- A `ring-row` read (the id under the ring now), so vimcord can learn row ids as it walks the list (for F47b).
