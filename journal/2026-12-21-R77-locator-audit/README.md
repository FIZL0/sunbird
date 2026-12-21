# R77: audit of the fork's locators

Result: two locators in use today report "ok" on the wrong code, as B127's did. One can crash Discord when
the channel list is collapsed (B150, high). The other keeps plugins from drawing under chat messages (B151, parked).
The full report is outside the repo, as the task says: `~/.local/share/vimcord-audit/sigs.md`.

## What I did

- Read the fork's whole diff of crates/sigs against the split point ac449fba, and how the runtime uses the results.
- Ran `sigscan check` from the fork and from upstream/main (built in a scratch folder) on two Discord builds on
  disk: the installed 2.0.100825 and 2.0.101321, downloaded beside it. On 2.0.101321 the fork misses 21
  locators and upstream none.
- Disassembled the places where the two disagree, to see which side is right. Explained all 30 that differ.
- Compared the saved `locators.json` with a fresh read of the installed binary, with a small scratch tool for the 7
  results that sigscan prints only in part. All 95 are equal, so it is not stale.
- Listed which fork locators the merge should drop and which it should keep, and noted that on C5.

## Findings

- B150 (high): `channel sidebar` hooks the call after the real gate. Collapsing then skips a call that fills a
  value Discord reads next. Upstream fixed it in f65a57f2.
- B151 (parked): `message row` hooks another renderer, not `MessageRow::render`. B29 and B35 took this for "the render
  never runs on 2.0.100825" and built the row helper hook around it. Upstream fixed it in bd709195.
- B152 (parked): `pane update` does not check two of its three functions.
- B153 (parked): the saved file's key leaves out located.rs and the decoder's version.
- T123 (parked): tests for the three fork-only locators that have none.
- B154 (parked): `page scroll` matches twice on 2.0.101321 and turns itself off. Upstream has no such locator.
- On C5 only: the favorite poster's star is added before the play overlay. Upstream has the later place.

## Decisions

- No subagents for the report, the task texts or this journal: R74's rules, which this task takes over, say so. The one
  exception is the spec review `done` asks for, as in R75 and R76.
- No findings page: the task names the report's place, and the Parked list is where the person picks.
- Only B150 is `high`. Its fault is on today's build and a bundled plugin reaches it. B151's crash needs a view that I
  could not name, so it is `later`.
- T123 was first refused as a duplicate of T121 (same files); added with `--force` and `--after`, as it is different work.

## Tried and dropped

- Reading `MessageRow::render`'s callers to see which view uses the wrongly hooked renderer: it is reached only
  through a vtable built by a registered factory, and the static search ends there.

## Not verified

- Nothing was run live: no Discord start, no vimcord-check (the task's rule). B150's crash and B151's missing hook
  are read from the disassembly and upstream's commit messages.
- What the star looks like on a video poster.
- Upstream's own hard-coded offsets: only the fork's are listed.
- macOS, Windows and arm64 builds: only the two Linux x86-64 builds were read.
- The 57 locators that are identical in both: both sides could be wrong in the same way.
