# C10: AGENTS.md cut to the rules

## Result

AGENTS.md went from 60.7 KB to 10.2 KB. It now holds only the rules. The reference material moved word for word into the new docs/reference.md: "Layout", "Building", "Fast loop", "Code style", "Review", "Replies", "Testing on a phone" and "Host facts".

Files:

- AGENTS.md: the rules, plus a "Look it up" list that names each section in docs/reference.md and says how to print it.
- docs/reference.md (new): the moved sections, with "Code style" and "Replies" in full.
- runner.toml: `[plan] lookup = ["docs/reference.md"]`, so `agent-runner plan "<section>"` finds the moved sections.
- .gitignore: `!docs/reference.md` added. The file ignores everything by default, so without this the new file would not be tracked.
- README.md (the line about AGENTS.md, near line 406): AGENTS.md has the rules, and docs/reference.md has the map of the crates and the build and debug workflows.
- CONTRIBUTING.md (line 3): the same split, with docs/reference.md linked.

## Layout choices

- The pointers are one "Look it up" list in AGENTS.md, without `##` headings. `agent-runner plan "<section>"` searches the rules file first, so a heading with the same name there would shadow the reference section.
- Rules that were buried in the moved sections are repeated briefly in AGENTS.md.
- "Code style" and "Replies" are condensed in AGENTS.md as "Style rules" and "Reply rules". The full originals stay in docs/reference.md.

## Checks

- `agent-runner context --check` reports 10.2 KB of 12 KB.
- `agent-runner plan "Host facts"` prints the section.
- A line-by-line grep found no old AGENTS.md line missing from both new files. Two lines were edited on the way, so the grep compared against those: in docs/reference.md, the microcord README link was fixed and "details below" became "details in Fast loop", so the section reads standalone. The grep reported nothing after that.

Nothing tried failed.

## Not verified

- Whether the condensed rules change how agents behave in later sessions. This can only be seen over future sessions.
