# shellcheck shell=sh
# R81 probe (never merged into the check): T69's hold, without vimcord-check's channel opening, which stops on
# 2.0.101652 (it does not see the quick switcher). Sourced through a temporary line in vimcord-check.sh just before the
# areas loop; run as R30_AREA=t69 under R30's launcher.py.

# shellcheck source=../../2026-12-14-T69-ring-row-next-build/tools/check-t69.sh
. "$REPO/journal/2026-12-14-T69-ring-row-next-build/tools/check-t69.sh"

check_open_channel() { echo "R81: channel opening skipped"; }
