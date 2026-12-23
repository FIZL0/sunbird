# B181: page scroll locator on linux-x86_64

`sh scripts/check-discord.sh linux-x86_64 target/release/sigscan <cache>` exited 1
on main, on both pinned builds: 2.0.101652 (pin) and 2.0.101321 (previous). The
only miss was `MISS  page scroll          virtual list page scroll matched 2 times`.
Every other locator passed.

Cause, on 2.0.101652: two candidates matched. 0x10a1b618 (246 bytes, 1 caller)
and 0x13604f90 (471 bytes). 0x13604f90 is the real page scroll, with signature
(&list, &handle, animate: bool in dl, &mut Window, &mut App, direction in xmm0),
and it branches with `test bpl,bpl` on animate. 0x10a1b618 is another small
caller of the page target helper. Its third argument (rdx) is a list handle and
its animate is the fourth (ecx). The filter "moves its third argument in the
first 16 steps" matched its `mov r15,rdx` by accident.

Fix 1, in `crates/sigs/src/locate/page_scroll.rs`: a new `keeps_animate` requires
the register the third argument is moved into to be tested later in the
function, which is the branch on animate. That leaves 0x13604f90 as the only
candidate. Fix 1 alone was not enough: the next check missed on the Reduced
Motion step.

Second miss: "Reduced Motion check before every page scroll matched 0 times".
The chat pane caller (0x138bce90, page scroll call at 0x138bd105) asks Reduced
Motion (0x14115320) at 0x138bcede, 0x227 bytes ahead of the call, which is past
ASK_REACH (0x100). It keeps the answer in r13 for use after the page, as the
module doc describes.

Fix 2: ASK_REACH is raised to 0x300. The other five callers' windows still share
only Reduced Motion, so the intersection stays one.

Results after both fixes:

- The same `check-discord.sh linux-x86_64` command exits 0.
- Page scroll on pin: `PageScroll { func: 13604f90, reduced_motion: 14115320,
  asks: [c02cadd, c03ad13, c91cb54, e6a42a2, f8350b9, 138bcede], bounds:
  Some(141e8410) }`.
- Page scroll on previous: func 12869a00, reduced_motion 13396340, 6 asks.
- `cargo clippy -p phoenix-sigs --all-targets`: clean.
- `cargo test -p phoenix-sigs`: passes.

**Not verified**: the older Linux builds this locator was first written for
(2026-11-23, 2026-12-02 and 2.0.100825) were not rerun. They are no longer
pinned in `web/discord.json` and not cached on this machine, so only pin and
previous were tested. Pressing Page Up or Page Down in Discord on Linux x86-64
with no-page-glide or vimcord was not tried by hand. This check shows only that
the locator finds the function, not how the runtime hook behaves.
