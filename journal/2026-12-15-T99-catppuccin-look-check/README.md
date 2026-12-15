# T99: Catppuccin picks in vimcord-check's look area

check_look_palettes (scripts/dev-linux/check-look.sh) now saves Catppuccin Mocha and Catppuccin
Latte as vimcord's Colors and checks the messages background on screen, as it does for Tokyo Night
and system24. The wanted colors come from each palette's `--bg-primary` in
plugins/vimcord/src/look.rs: Mocha #1e1e2e (30 30 46), Latte #eff1f5 (239 241 245). They sit right
after Tokyo Night, before Omarchy, so the old-switch-off pick still follows Omarchy as before.

**Check:** `VIMCORD_CHECK_AREAS=look sh scripts/dev-linux.sh vimcord-check` passed at load average
10 to 16 (under 20): "messages background 30 30 46" and "messages background 239 241 245", each on
the first read, with every other look step passing. Its screenshots were deleted after the run.

Nothing tried failed.

**Not verified**: none.
