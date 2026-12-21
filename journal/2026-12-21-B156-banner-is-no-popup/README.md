# B156: the panels check read the Add to Channel List banner as search's popup

Result: reproduced and fixed. VIMCORD_CHECK_AREAS=panels failed in a channel outside the account's channel list,
because the 'search left open' step took the banner for search's Filters popup. A second failure in the same
channel was Discord's own behaviour, and check_channel_keys now allows for it. Live, panels passed in a listed
channel and in an unlisted one.

Task: vimcord-check's 'search left open' step (scripts/dev-linux/check-panels.sh, check_search_open) failed in a
channel outside the channel list.

## Cause

The detector accepted any 300 px run of the fill 29,29,29. The banner has the same fill. In a 1280 px window the
banner's rows 108-155 have runs of 692 and 472 px, with a few rows of 307-451 px where its text breaks them. The
popup's runs are 354 px on 61 or more of the rows looked at, whether the box is empty or has text, `/`,
Space s s or Space s g.

## Fixes

1. check_search_open: the popup is 8 rows or more with a run of 350-358 px.
2. check_channel_keys: when k after j did not return to the start channel, and Discord's cache (storeGuilds, the
   new check_channel_off_list) says the start channel is not listed, the check presses j again and wants the
   channel the first j opened. A listed start still fails as before. The cause is Discord's: an unlisted open
   channel is drawn under 'Suggested', but Alt+Down and Alt+Up step from its real place in the server, so k lands
   on the listed channel above it.

## Before and after

1. Reproduced live first: in an unlisted channel with search closed, check_search_open said 'popup'. In a listed
   channel it said nothing.
2. New offline test scripts/dev-linux/check-search-open-test.sh, with a stand-in grim drawing a ring, a popup and
   the banner in combinations: passes. check-honeypot-test.sh and check-long-first-test.sh pass.
3. Live, Discord 2.0.100825, headless:
   - panels in a listed channel: every step passed, with fix 1.
   - panels in an unlisted channel: vimcord-check passed, with both fixes.
   - In a DM, search open and closed read right: 'ring popup' and nothing.
4. shellcheck (through `uvx --from shellcheck-py`) is clean on both scripts.

## Probe

A temporary probe area, not committed, opened the unlisted channel through the quick switcher after the honeypot
guard's checks. It skipped ]u and [u there, because they leave the channel for an unread one before the search
steps.

## Seen in passing

In the first run, before the fixes, Space i once changed nothing on screen. A Discord '1 Event' dialog had opened
over the window during the [u step. It did not come up in the two later runs, and it was not looked into.

## Cleanup

Screenshots deleted. Nothing was sent.

## Not verified

1. ]u and [u starting in an unlisted channel, with the search steps after them staying in that channel. They were
   skipped, for the reason above.
2. What opened the '1 Event' dialog.
3. The popup's width on other Discord builds or at other zoom levels.
