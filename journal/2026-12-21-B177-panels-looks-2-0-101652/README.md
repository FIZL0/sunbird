# B177: vimcord-check's panels area on Discord 2.0.101652

vimcord-check's panels area failed on 2.0.101652 in two places: no search box was found after `/` and `Space s g`, and once Discord settings did not show over the channel list after `Space comma`.

## What I did

- check-panels.sh: new check_search_box finds the search box by its 240 to 250 px border, in the window's right 700 px. It replaces check_search_box_top, and check_search_label now follows the box. New check_settings_open looks for the settings panel's centred frame (x 42 to 1237, y 66) and decides opened. Closed means that frame is gone and the channel list looks as before. check_search_open's code is unchanged.
- New cases in check-search-open-test.sh for the box, its text and the settings panel, with one palette, since both builds draw alike.
- check-shots-cleanup-test.sh has a 'short' channel list case. It and check-honeypot-test.sh got a stand-in for check_settings_open.

## Cause

The task guessed the build's colors. That was wrong: measured on screenshots of both builds at 1280x800, system24, the search box, its Filters popup (fill 29,29,29) and the settings panel look the same on 2.0.100825 and 2.0.101652.

- Search: the box is not at a fixed place. Next to a member list it ends the messages pane's header (x 763 to 1006, y 77). In a DM it is at x 706. The old code looked down one column at x 1180, which only fits a box at the window's right edge (1028 to 1270). Main fails the same way on 2.0.100825.
- Settings: the settings panel has the channel list's own fill (20,20,20), so check_open_differs counted only text pixels and needed over 7560. Settings over real channel lists from the runs differed by 7034, 4501, 9091, 18480 and 16986 pixels, so it depends on the open channel. The channel in this run was one of the high ones, so the failure did not show live in my runs. I reproduced it from the saved pictures and offline.

## Before (main's code)

- Live: `VIMCORD_CHECK_AREAS=panels DISCORD_APP=<2.0.101652>/bin/discord-phoenix LIBDISCORD_DATA_DIR=<copy of the data folder> sh scripts/dev-linux.sh vimcord-check` failed with "FAIL: '/': no search box found at the window's top right (check_search_box_top)", and the same for 'Space s g', exit 1. The same two FAILs on 2.0.100825.
- Offline, with main's check-panels.sh: check-search-open-test failed on the box cases, and check-shots-cleanup-test failed with "settings short: the check goes on: wanted 0 1, got 1 0".

## After (this branch)

- All 17 check-*-test.sh pass.
- Replayed over all saved pictures of both builds' runs (about 58 step pictures each, plus the settings pictures): box, search and settings read right in each. None were found on the Friends page, which has no such box.
- Live, `VIMCORD_CHECK_AREAS=panels`, on 2.0.101652 and on 2.0.100825: "vimcord-check passed: no panic, every key had its effect", exit 0 on both.

## Cleanup

The data folder copy, the logs and the screenshots were deleted. The installed and staged Discord and the real data folder were not changed.

## Not verified

- The box at the window's right edge (1028) and under the "This build expires" banner. Only checked offline, since no such screen came up.
- Settings at window widths other than 1280.
- shellcheck is not installed here, so the scripts were only run.
- The exact screen of B175's failed settings step was not kept. Its cause, the pixel count, comes from measurement, not from that picture.
