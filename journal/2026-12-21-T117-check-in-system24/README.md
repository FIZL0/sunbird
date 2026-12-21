# T117: vimcord-check puts the person's Colors back after it runs

Result: fixed. vimcord-check now saves system24 as vimcord's Colors before it starts Discord, and puts the person's own value back after its Discord has exited. The false failures on a near-black palette (no search box found, no media viewer) came from its steps looking for system24's greys.

Task: vimcord-check gave false failures on a near-black palette, because its steps look for system24's greys. Before this, the look area left Colors on system24 and nothing put it back.

## Change

1. New scripts/dev-linux/check-colors.sh:
   - check_colors_pin keeps the person's value in vimcord-check-colors.json in Sunbird's data folder, and saves system24 in plugins.json.
   - check_colors_restore is called from vimcord_check_cleanup.
   - check_colors_note: the look area's own picks are noted through check_look_put, so a check killed hard there is still put right by the next check.
2. plugins.json is replaced by rename, with its mode kept. Only Colors is changed; other settings saved meanwhile stay. An absent value is put back as absent.
3. check-panels.sh and check-open.sh needed no change.

## Fixed after the spec review

- A hard kill during look would have lost the person's Colors.
- A second Ctrl+C in the cleanup would have skipped the restore. INT and TERM are ignored there now.
- A check that failed before it knew Discord's pid would have restored while Discord was still up. The restore now comes after sway is ended, and waits up to 10 s.
- plugins.json was written in place. It is now replaced by rename.

## Tests

- Offline: scripts/dev-linux/check-colors-test.sh passes, 17 expectations: a palette, an old on/off switch value, none saved, a pick saved by the check, kill hard, kill hard in look, a newer pick after a hard kill, no settings file, and unreadable settings.
- shellcheck (through `uvx`) is clean on the new files and on vimcord-check.sh.
- Live, Discord 2.0.100825, headless, with Colors saved as omarchy:
  - VIMCORD_CHECK_AREAS='panels open' passed (search box and scope seen, media viewer seen over the window, no link-only message in the last 15, so skipped). Colors was omarchy after.
  - In the same run, a temporary area switched Colors to Omarchy live (the check's sample theme), and the search box read as 'none'. That is the false failure from the report.
  - An area failing on purpose: exit 1, Colors omarchy after.
  - The setting was put back to what it was before the tests.

## Note on the person's Colors

The person's Colors was system24 when this task started, but the 2026-12-20 report shows another palette, so an earlier check run may have overwritten the choice. It was not changed, since the earlier value is not known.

## Live runs of the cleanup

With Colors saved as omarchy before each, and omarchy again after each, with nothing kept beside plugins.json:

- A check that never found Discord's window (a stand-in swaymsg), so it did not know Discord's pid: exit 1.
- A check ended with SIGTERM while it had saved tokyo-night, as the look area does: exit 1.

## Not verified

1. The person's real Omarchy theme. The check always gives Discord a sample Omarchy theme, and this machine has no colors.toml at Omarchy's current-theme path.
2. A hard kill (SIGKILL) live. It was tested offline only.
3. The look and collapse areas live with the new cleanup order.
