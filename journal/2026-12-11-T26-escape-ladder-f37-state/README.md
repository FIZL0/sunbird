# T26 journal: the escape ladder in F37's exact state (K up to Friends, Ctrl-o back to the DM)

B67 skipped this check. Its run found no Friends page after 12 K, so the
ladder's "z in the channels pane: z waits" step never ran from F37's state.
This session ran the check in that state.

## What I did

1. Read `scripts/dev-linux/check-look.sh`. Its last step,
   `check_look_friends`, already makes F37's state: from a DM it sends K up
   the DMs' places until the title is Friends, screenshots it, then Ctrl-o
   back to the start DM. The cap is now 80 K, not 12. So no code changed.
2. Ran `VIMCORD_CHECK_AREAS='dm look escape_ladder' sh scripts/dev-linux.sh vimcord-check release`
   on 2026-12-11. It waited for another slot's check lock first.
   - The dm area opened a DM after Space ` and 5 J.
   - The look area reached Friends after 5 K. Ctrl-o came back to the same
     DM; the run printed no "not back" line.
   - The escape ladder passed every step: a into INSERT, Escape to NORMAL,
     2 to the channels pane, "z in the channels pane: z waits" (the status
     bar changed), Escape dropped the waiting z and the bar read as in the
     channels pane, Escape back to the messages pane, then the reply rung:
     r showed the "Replying to" bar and Escape dropped it.
3. Screenshots were checked only through the check's checksums, then
   deleted, because they show chats.

## Result

B67's failure does not reproduce in F37's exact state. From a DM, after K
up to Friends and Ctrl-o back, z waits in the channels pane, and the
ladder backs out one thing at a time as the glossary's Escape ladder says.

The run as a whole exited 1 for one unrelated FAIL in the look area's
Colors palettes step. The first pick, Tokyo Night, read system24's messages
background as 20 20 20, not 26 27 38, for the step's whole wait. Omarchy,
the old switch and system24 after it passed. No panicked line appeared.
Filed as B87 (`check-look.sh`, normal). I did not check B87 again here.

## Not verified

- None for this task's check.
- The Colors first-pick failure is B87's. It was not checked again here.
