# B127: "Build expired" with build expiry off

Result: fixed. Sunbird now rewrites the function that decides the state. Before, on Linux x86-64 and Intel macOS, it rewrote the neighbour.

The installed Linux build (2.0.100825) and 2.0.1 both showed "Build expired" from 2026-12-20, although Sunbird logged "build expiry: off".

## Cause

- Discord has two neighbouring functions. They open the same way and use the same 14-day and 7-day constants.
- One writes the state through its return slot: 0 valid, 1 expiring soon, 2 expired. The disconnect and the "Build expired" screen use it.
- The other does not decide the state. It returns, in registers, the time at which the state next changes.
- The locator in crates/sigs/src/locate/build_expiry.rs found the second on Linux x86-64 and Intel macOS. It did so through a fallback for "returns the state in registers", added for 0.1.0.2334 (commit 99136c24).
- It missed the first. On Linux the zero tail is shared with another arm and reached by a branch. On Intel macOS the tail pops rbp.
- On the installed build the state function is at 0x17c16190. The neighbour is at 0x17c160d0.
- So the patch never worked on these builds. It "worked" on 2026-12-19 only because that build (stamp 2026-12-06) was not yet 14 days old.
- No earlier check ran with a build past its 14 days. The log line only says the bytes were written, not that they were the right ones.
- arm64 (Linux, Windows, macOS) and Windows x86-64 already had the right function.

## Change

- `crates/sigs/src/locate/build_expiry.rs`: the locator is rewritten around the state function (new rewrite, shared_tail and returns). The register fallback is removed.
- A build where the state function is not found is now a MISS in `sigscan check`. Before, it gave a wrong "off".
- The task named crates/runtime-desktop/src/lib.rs and located.rs. They needed no change.
- Saved locator results are keyed to the locators' sources. The next start reads the binary again by itself.

## Before the fix (main's code)

`VIMCORD_CHECK_AREAS=cursor_walk scripts/dev-linux.sh vimcord-check`, on the unchanged code, 2026-12-20, installed build: FAILED.

- Every screenshot was Discord's "Build expired ... (Built 2026-12-06.)" screen, while the log said "build expiry: off".
- "FAIL: the long channel did not open in 3 tries"
- "the cursor moved 0 messages in 0 moves"

## After the fix

The same command on the installed build.

- Signed in. The channel opened.
- The 20-step walk and the fast bursts ran in order.
- The long channel opened.
- The hold was reached: held k 131 messages in 62 moves.
- The check as a whole still exits 1, on the held-key rate only.
  - held k: 61 of 72 key repeats, longest gap 113 ms.
  - held j: 53 of 72, longest gap 416 ms. No cursor bar after the held j.
- That is B126b, which this task unblocks.
- Load was 11.6 to 12.7 in this run.

The same command on 2.0.1 (the pinned Linux build, run from a scratch folder with a copied data folder):

- Signed in. The channel and the long channel opened, and the hold was reached: held k 68 messages in 34 moves, held j 118 in 52.
- It exits 1. The held keys miss repeats here too (k 34 of 72, j 52 of 72), with no cursor bar after either hold: B126b.
- Two more steps failed, only on 2.0.1: after the single k presses and after the fast burst, j did not walk back over the same messages. Both passed on the installed build. This was seen in one run and the cause was not looked for. It is filed as R67.

## sigscan check on the pinned builds

Six builds from web/discord.json were downloaded and their sha256 checked. Each was run through `sigscan check`, on main and with the fix.

| Build | "build expiry" on main | With the fix |
|---|---|---|
| linux-x86_64 | neighbour | state function |
| macos-x86_64 | neighbour | state function |
| linux-aarch64 | state function | unchanged |
| macos-aarch64 | state function | unchanged |
| windows-x86_64 | state function | unchanged |
| windows-aarch64 | state function | unchanged |

No other locator's line changed on any build.

Misses that were there before and stay:

- linux-aarch64: 6 (caret paint, reaction shortcut, wheel line height, page scroll, focus jump, message media viewer).
- macos-aarch64: 2 (access enforced, scene draw).
- macos-x86_64: 2 (scene draw, favorite poster).

## Tests

- 5 new unit tests in crates/sigs/src/locate/build_expiry.rs: 4 on the machine code at the start of the function on Linux, Intel macOS, Windows and arm64, and 1 that the neighbour is not taken (Linux and Intel macOS).
- `cargo test --locked --workspace` passes.
- clippy is clean on phoenix-sigs.

## Not verified

- Intel macOS live. No Intel Mac build was run. The locator was checked on the pinned binary only.
- Builds older than 2.0.1, such as 0.1.0.2334, which the removed fallback was for. They were not downloaded. If the state function is not found there, the log says so, and the build expires as shipped.
- 2.0.101321 support was not worked on. The task offered it as the alternative to fixing the patch.

## Put back

The live runs replaced vimcord.wasm in the Discord data folder's plugins. The copy from before was put back. The plugin list and launcher.conf were unchanged. The screenshots, the logs, the copied data folder and the downloaded Discord builds were deleted.
