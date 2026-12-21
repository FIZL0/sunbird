# R74: privacy audit of the fork's public history

Result: no token, email, readable screenshot or copied chat message in what the fork has published. Two names of
the person's DMs, two server names, a few channel names and two message ids are there, in journals, the plan and one test.
The places are in the full report, kept off the repo: `/home/ryha/.local/share/vimcord-audit/tests.md`, section 1.

## What I did

- Split the task: this part is the public history. R74a: safety of vimcord-check. R74b: steps that pass while the
  feature is broken. R74c: whether the offline tests run in a gate.
- Searched every added line of `git log -p ac449fba..HEAD` (1,380 commits), the merges' diffs, the commit messages, and
  the leftover, task and wip branches on GitHub: long numbers, emails, token shapes, links, home paths, window titles,
  `#names`, quoted strings, rare capitalised words. Read the three run logs that were committed and later removed.
- Looked at all 6 pictures ever added: painted over, no alpha channel, no trailing data.
- Tried to clear each hit (numbers decoded as ids or clocks, names compared with test data); only what stayed is a finding.
- Filed C6 (high): take the names and ids out of the files. T118 (Parked): a gate check for private text.
  C7 (Parked): take them out of the history too, only if the person wants it.

## Tried and failed

- Long patterns with this machine's grep stop with "exceeds complexity limits"; a small Python script did it.

## Not verified

- A name in lower case without quotes could have been missed. I did not compare with the names in Discord's local
  store, as that reads the person's private data in bulk.
- Whether the two claude.ai pages linked in `plan/` open for other people.
- Commits before ac449fba: they are upstream's.
