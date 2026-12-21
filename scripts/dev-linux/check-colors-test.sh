# shellcheck shell=sh
# Offline test of check-colors.sh (task T117), with no Discord: the check
# saves system24 as vimcord's Colors and puts the person's own back, with
# every other setting as it was, also after a check that was killed hard.
# Run: sh scripts/dev-linux/check-colors-test.sh

REPO=$(cd "$(dirname "$0")/../.." && pwd)
DATA=$(mktemp -d "${TMPDIR:-/tmp}/check-colors-test.XXXXXX")
trap 'rm -f "$DATA/plugins.json" "$DATA/vimcord-check-colors.json"; rmdir "$DATA"' EXIT
# shellcheck source=check-colors.sh
. "$REPO/scripts/dev-linux/check-colors.sh"

TEST_FAILED=0

# expect <what> <wanted> <got>
expect() {
   if [ "$2" = "$3" ]; then
      echo "ok: $1"
   else
      echo "FAIL: $1: wanted $2, got $3" >&2
      TEST_FAILED=1
   fi
}

saved() { jq -cS . "$DATA/plugins.json"; }
kept() { [ -e "$CHECK_COLORS_KEPT" ] && echo kept || echo gone; }

# One check on settings $2: pinned to system24, then as before.
round() {
   printf '%s' "$2" >"$DATA/plugins.json"
   before=$(saved)
   check_colors_pin >/dev/null
   expect "$1: system24 for the check" '"system24"' "$(check_colors_saved)"
   check_colors_restore >/dev/null
   expect "$1: the settings as before" "$before" "$(saved)"
   expect "$1: nothing kept" gone "$(kept)"
}

round "a palette" '{"enabled":["vimcord"],"settings":{"vimcord":{"colors":"omarchy","tui":true},"other":{"a":1}},"staff":false}'
round "an older vimcord's switch" '{"settings":{"vimcord":{"colors":false}}}'
round "no Colors saved" '{"settings":{"vimcord":{"tui":true}}}'

# What the check itself saves meanwhile (the look area) does not stay, and
# a setting saved meanwhile does.
printf '%s' '{"settings":{"vimcord":{"colors":"discord"}}}' >"$DATA/plugins.json"
check_colors_pin >/dev/null
printf '%s' '{"enabled":["vimcord"],"settings":{"vimcord":{"colors":"tokyo-night"}}}' >"$DATA/plugins.json"
check_colors_restore >/dev/null
expect "a pick saved by the check" '{"enabled":["vimcord"],"settings":{"vimcord":{"colors":"discord"}}}' "$(saved)"

# Killed hard after the pin: the next check still knows the person's Colors.
check_colors_pin >/dev/null
check_colors_pin >/dev/null
check_colors_restore >/dev/null
expect "after a check killed hard" '"discord"' "$(check_colors_saved)"

# Killed hard while the look area had a pick of its own saved.
check_colors_pin >/dev/null
check_colors_note '"tokyo-night"'
check_colors_write '"tokyo-night"'
check_colors_pin >/dev/null
expect "a kill in look: system24 for the next check" '"system24"' "$(check_colors_saved)"
check_colors_restore >/dev/null
expect "after a kill in look" '"discord"' "$(check_colors_saved)"

# Killed hard, then the person picked another palette: that one counts.
check_colors_pin >/dev/null
check_colors_write '"catppuccin-latte"'
check_colors_pin >/dev/null
check_colors_restore >/dev/null
expect "a pick made after a check killed hard" '"catppuccin-latte"' "$(check_colors_saved)"

# No settings file yet.
rm -f "$DATA/plugins.json"
check_colors_pin >/dev/null
printf '%s' '{"settings":{"vimcord":{"colors":"system24"}}}' >"$DATA/plugins.json"
check_colors_restore >/dev/null
expect "no settings before" null "$(check_colors_saved)"

# Settings that cannot be read are left alone.
printf '%s' 'not json' >"$DATA/plugins.json"
if check_colors_pin >/dev/null 2>&1; then pinned=yes; else pinned=no; fi
expect "unreadable settings: the pin fails" no "$pinned"
check_colors_restore >/dev/null 2>&1
expect "unreadable settings: left alone" 'not json' "$(cat "$DATA/plugins.json")"

[ "$TEST_FAILED" -eq 0 ] && echo "check-colors-test passed"
exit "$TEST_FAILED"
