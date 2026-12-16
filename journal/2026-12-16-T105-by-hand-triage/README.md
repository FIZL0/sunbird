# T105: the Try these by hand list, from 12 checks to 10

## What I did

- The brief said 11 checks, but the list file held 12. All 12 were on landed tasks.
- The list is the runner's state file `.runner/outcome/by-hand.json` in the main checkout (gitignored). No repo code changed; the list was rewritten there. A copy of the old file was kept outside the repo during the session.
- Merged F46 (wheel scroll, scroll-at, on Windows and macOS) into F35, the one Windows and macOS check that already listed the wheel scroll. F35's line now says the runtime's wheel scroll hook is built for Linux only.
- Merged B79 (G, g g and Return in the DM list on a window other than 1280x800, or at another zoom) into B74, the DM list keys check. B74 now also asks for G and Return again at another window size or zoom. `g g` stays held back until B115's crash on the pinned DM is fixed.
- Reworded B123. Its line led with an agent's rerun command. It now asks the person only to press Agree on Discord's Terms of Service window, if the window still shows. B123's journal saw it cover the window and make the held k/j cursor steps fail. Accepting changes the account, so the checks leave it to the person. The rerun of the cursor walk is already the check of B114, which is open and waiting on a person's decision, so nothing new was queued.
- Kept unchanged: B71, B86, T20, F38a1b, F39b, F44, T93. Each needs the person's own desktop, an account state (marks read, adds a reaction), or Windows or macOS.
- Counted with the runner's own duplicate test (`outcome._same`): 10 checks, 10 distinct, on 10 items. The file keeps `"triage": "T105"`. The runner drops that itself once T105 lands.

## Tried and failed

- None.

## Not verified

- Whether the Terms of Service window still shows in Discord Phoenix. I did not start Discord live, since other slots run live checks on the same Discord and B114 already holds the rerun.
- The list's count on the run page: the runner hides the list until T105 lands. Counted from the file: 10 checks, 10 items, all on landed tasks.
