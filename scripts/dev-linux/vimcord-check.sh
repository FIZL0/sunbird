# shellcheck shell=sh
# '../dev-linux.sh vimcord-check': vimcord in live Discord Phoenix in a
# headless sway. This file sets that up and runs each area's steps in order;
# check-lib.sh holds what the steps are written with. Sourced by dev-linux.sh.

# shellcheck source=check-lib.sh
. "$REPO/scripts/dev-linux/check-lib.sh"
# shellcheck source=check-box.sh
. "$REPO/scripts/dev-linux/check-box.sh"
# shellcheck source=check-scroll.sh
. "$REPO/scripts/dev-linux/check-scroll.sh"
# shellcheck source=check-places.sh
. "$REPO/scripts/dev-linux/check-places.sh"
# shellcheck source=check-switcher.sh
. "$REPO/scripts/dev-linux/check-switcher.sh"
# shellcheck source=check-switcher-guard.sh
. "$REPO/scripts/dev-linux/check-switcher-guard.sh"
# shellcheck source=check-panels.sh
. "$REPO/scripts/dev-linux/check-panels.sh"
# shellcheck source=check-keys-page.sh
. "$REPO/scripts/dev-linux/check-keys-page.sh"
# shellcheck source=check-message.sh
. "$REPO/scripts/dev-linux/check-message.sh"
# shellcheck source=check-react.sh
. "$REPO/scripts/dev-linux/check-react.sh"
# shellcheck source=check-open.sh
. "$REPO/scripts/dev-linux/check-open.sh"
# shellcheck source=check-cursor-walk.sh
. "$REPO/scripts/dev-linux/check-cursor-walk.sh"
# shellcheck source=check-insert-keys.sh
. "$REPO/scripts/dev-linux/check-insert-keys.sh"
# shellcheck source=check-look.sh
. "$REPO/scripts/dev-linux/check-look.sh"
# shellcheck source=check-list-hold.sh
. "$REPO/scripts/dev-linux/check-list-hold.sh"
# shellcheck source=check-double-click.sh
. "$REPO/scripts/dev-linux/check-double-click.sh"
# shellcheck source=check-dm-ring.sh
. "$REPO/scripts/dev-linux/check-dm-ring.sh"
# shellcheck source=check-big-server-hold.sh
. "$REPO/scripts/dev-linux/check-big-server-hold.sh"
# shellcheck source=check-honeypot.sh
. "$REPO/scripts/dev-linux/check-honeypot.sh"
# shellcheck source=check-return.sh
. "$REPO/scripts/dev-linux/check-return.sh"
# shellcheck source=check-bare-return.sh
. "$REPO/scripts/dev-linux/check-bare-return.sh"
# shellcheck source=check-delete-dialog.sh
. "$REPO/scripts/dev-linux/check-delete-dialog.sh"
# shellcheck source=check-edit.sh
. "$REPO/scripts/dev-linux/check-edit.sh"
# shellcheck source=check-collapse.sh
. "$REPO/scripts/dev-linux/check-collapse.sh"
# shellcheck source=check-colors.sh
. "$REPO/scripts/dev-linux/check-colors.sh"

vimcord_check_usage() {
   cat <<HELP
Usage: $0 vimcord-check [profile]

Tests vimcord in live Discord Phoenix with nobody at the keyboard. Starts a
headless sway with its own WAYLAND_DISPLAY (never your desktop), runs
'$0 vimcord [profile]' inside it, sends the keys from
plugins/vimcord/FEEL.md with wtype, and fails on any 'panicked' line in the
log or when Discord exits. It opens the most recent channel with Ctrl+K and
Return first, and types INSERT text only into the quick switcher, so nothing
is ever sent. When that channel is a honeypot (named like do-not-type or
honeypot, or its topic says not to send or that senders are banned), it says
why and opens another one, or stops there when it finds none. The box's
walk to a place with a message box and the places area check each place
they move to the same way, and press none of their own keys in one.
With VIMCORD_CHECK_LONG_FIRST=1 it then opens a server channel with more than
$CHECK_WALK_LONG_ABOVE messages, whatever Ctrl+K and Return opened, and the areas start there: for
cursor_walk, whose slow walk and fast bursts are skipped in a channel of one
message. It stops when it finds or opens none. Where it
can, it checks the effect: the window title for J, K, gt and gT, a screenshot for j, k, G, gg and Space Space. Titles are never
printed. It types abc into the message box (never sent, emptied after) to
show NORMAL's keys leave the box alone, and saves a screenshot after each
step in VIMCORD_CHECK_SHOTS (default: a new /tmp/vimcord-shots.* folder) to
look at: the status bar's mode along the window's bottom, the box reading
abcx, no message opened to edit. They show your chats, so delete them after.
When that channel has no message box (an announcements channel), it goes to
your DMs (Space \`) and on with J until a place has one. It also types qwz567;
X ! in NORMAL into the empty message box and fails if the box changes, then
checks that i and text still type (the box is emptied after).
It also checks that the status bar changes on i, Escape, a lone g and the key
after it, and that u and d page the messages (opening the next channel with J
until one is long enough), and fails when either page glides instead of jumping.
Then Ctrl-o and Ctrl-i (the title changes), ]u and [u (says whether the title
changed), and Space i, Space p and ? (the screen left of the member list
changes), each closed with Escape; then / (search) and Space comma (Discord
settings), also checked by the screen left of the member list and each closed
with Escape, and Space backtick sent twice (to the last server and back; the
title changes each time). Discord settings show the account's email and phone,
so their screenshots are deleted as soon as their step ends, and the check
ends there when Escape leaves them open. Last, on the
message under the cursor: y i and y l (the clipboard must hold an ID and a
message link; read with wl-paste, never printed), y y, r (the status bar shows
INSERT) and Escape (the reply is dropped unsent), and g d. Then + opens
Discord's own reaction picker on that message (the log says so, the screen and
status bar change), t h u search it, Escape switches to moving (NORMAL), l moves
the selection, i types again, Escape moves again and a second Escape closes it;
nothing is picked unless VIMCORD_CHECK_REACT_ENTER=1, where Return reacts and
the same keys then take the reaction back.
Then Return, walking up from the newest message with k, until one opens
Phoenix's own media viewer on an image or video (the log says so, and the
viewer covers the channel list), and Escape closes it (the channel list shows
again); with none in the last 15 it skips. Discord
gets a stand-in xdg-open that only counts calls, so a Return on a link opens
no browser.
It also checks H, M and L (the cursor's ring moves, the title stays), z b,
z z and z t (the screen changes), Space n (the inbox), Space s g (search
everywhere), Ctrl-h and Ctrl-l (the status bar names the pane beside),
l in the servers pane (the ringed row opens), a (INSERT) and the Escape
ladder: a waiting key, then a list pane, then a reply, each backed out by
one Escape. Before the
servers-pane steps it opens servers with 1 j Return until one just below a
server folder is open, so Return's walk starts on the open server, and goes
back with Ctrl-o after; with no folder in the first twelve rows it says so
and skips that setup. It never sends
mute, deafen, disconnect or mark-read, which change the account, nor the
message keys x and e (but in the delete_dialog and edit areas, when named), p, f and U,
which delete, edit, pin, forward and mark unread, nor Return while the
reaction picker is open (but with VIMCORD_CHECK_REACT_ENTER=1).
Then the double_click area installs a
small plugin through the debug shell whose double-click handler answers
reply, double-clicks the newest message with a virtual pointer
(virtual-pointer.py, needs python3) at the place Phoenix logs for its row
on z b, so at any VIMCORD_CHECK_W and VIMCORD_CHECK_H (default 800; the
other areas assume 800 high), checks the reply bar shows above the
message box and that Escape drops it, and removes the plugin; Return is
never pressed.
Only when named (VIMCORD_CHECK_AREAS=dm_ring): with the last DM restored,
j and k after 2 each open a DM, move the open row in the DM list and stay
in the channels pane.
Only when named (VIMCORD_CHECK_AREAS=big_server_hold): in the server with the
most channels that has voice channels and categories, one j from the text
channel above voice channels, then j and k held 2 s each: says how often the
chat draws and where the channel went, and fails on no open or a voice
channel joined.
Only when named (VIMCORD_CHECK_AREAS=look_zoom): Ctrl+= zooms Discord to
110%, the pane frames must follow the DM profile and the member list at
their zoomed widths, the Friends page is shot inside its frame, and Ctrl+-
puts the zoom back to 100%. Run it on its own: after another area that
leaves a DM's message box focused, its Space m does nothing.
Only when named (VIMCORD_CHECK_AREAS=unread_box): ]u opens the next unread
channel (Discord marks it read) and ? the which-key box there, for a
screenshot to look at: the box's title shows below Discord's 'new messages /
Mark As Read' bar, which shows when the first unread message is above view.
Only when named (VIMCORD_CHECK_AREAS=unread_box_zoom): the same at Discord's
110% zoom, Ctrl+= first and Ctrl+- after, even after a failed step.
Only when named (VIMCORD_CHECK_AREAS=which_key_resize): a 300 px gap at the
top makes Discord's window short and ? opens the which-key box; sway's
fullscreen then makes the window the whole output in one jump, Ctrl-u is
pressed, and the box must show more lines than before. The fullscreen and
the gap are undone after, even after a failed step.
Only when named (VIMCORD_CHECK_AREAS=return_key): Return with no message
cursor and the message box empty (read back first, so nothing is sent) shows
no toast, and y i still shows it.
Only when named (VIMCORD_CHECK_AREAS=delete_dialog): x opens the delete
dialog on the message under the cursor and Escape closes it in 1.5 s, three
times, and the message is still there after. Only Escape is pressed while
the dialog can be open, so nothing is deleted; when it does not open or close
in time the check ends there.
Only when named (VIMCORD_CHECK_AREAS=edit): e on an older message of yours
opens it to edit in its row and Escape cancels it. Nothing is typed, Return is
never pressed, and Discord's requests that change the account are dropped
first; the message must read the same after. It checks that the open editor
holds that message's text (copied, never printed), that the row shows as being
edited, and that no row does after Escape; and, where the place has a
forwarded message of yours, that e there leaves vimcord in NORMAL. It walks on with J, up to ten
places, for one with two of your messages among its latest.
Only when named (VIMCORD_CHECK_AREAS=double_click_edit): with Discord's
requests that change the account dropped first, it installs a small plugin
through the debug shell whose double-click handler answers edit, walks on
with J, up to ten places, for one whose newest message is a plain one of
yours, double-clicks that row (at the place Phoenix logs for it on z z), and
checks the row shows as being edited, that Escape leaves no row edited and
that the message reads the same; the plugin is removed after. Nothing is
typed and Return is never pressed.
Only when named (VIMCORD_CHECK_AREAS=collapse): installs the bundled
collapse-channels plugin, and Ctrl+Shift+B collapses the channel list and
brings it back three times, with Discord still up; the plugin is removed after.
Only when named (VIMCORD_CHECK_AREAS=cursor_open): opens the long channel and
the one before it in turn with Ctrl+K Return and presses k k at once, 10 times,
then G k k k 4 times; the cursor's bar must be on screen after each. With
VIMCORD_CHECK_OPEN_ACCESSORY=1 it does it all again with a small plugin, put in
through the debug shell and removed after, drawing a line under every message.

The steps look for system24's colors on screen, so the check saves system24
as vimcord's Colors setting before it starts Discord, and puts yours back once
its Discord has exited, also after a failure. After a check that was killed
hard, the next one puts yours back.

With VIMCORD_CHECK_KEYBOARD=kernel the keys come from a kernel keyboard
(uinput) in place of wtype's virtual one, and go the way a physical
keyboard's do. The check's sway holds it grabbed, so no key reaches your
desktop, and opens no other input device; it prints what sway opened, and
ends when that is anything else. Each key is down 70 ms, as by a finger, so
bursts are slower than wtype's, and cursor_walk's fast ones do not try
presses 40 ms apart. Needs python3, a C compiler (cc), and leave to
use /dev/uinput and to read /dev/input (often the input group).
VIMCORD_CHECK_TOUCHPAD=1 adds a kernel touchpad beside it, for steps that
scroll with two fingers (check_swipe).

Needs sway, swaymsg, wtype, grim and jq, and Discord Phoenix logged in (it
fails at once on Discord's login screen, naming an OS keychain that did not
answer). Discord gets LIBDISCORD_DATA_DIR, by default the folder your own
launches use (\${XDG_DATA_HOME:-~/.local/share}/discord-phoenix); set it to pick
another data folder. It prints the folder Discord used and whether it is
signed in. Refuses
to run while Discord Phoenix or another debug shell is already running. A
second vimcord-check started meanwhile waits for the first to end, up to
VIMCORD_CHECK_WAIT seconds (default 1800; 0 refuses at once), then for the
first one's Discord to exit, up to VIMCORD_CHECK_PREV_WAIT seconds (default
60). A check keeps its lock until its own Discord has exited, up to
VIMCORD_CHECK_QUIT_WAIT seconds (default 30; then it kills it hard).
Discord's debug shell gets VIMCORD_SHELL_WAIT seconds (default 300) to answer:
a first start on a busy machine takes over a minute.
Log: SUNBIRD_LOG (default: /tmp/sunbird-vimcord-check.log). Discord runs with
RUST_BACKTRACE=full (every frame with its address); on a panic the log and
Discord's module bases (the lines of /proc/<pid>/maps for discord-phoenix,
its libraries and libphoenix, to read the backtrace's bare addresses) are
copied to two kept files in VIMCORD_CHECK_PANICS (default: ~/.local/state/sunbird/vimcord-check-panics), whose names it prints.
HELP
}

vimcord_check_cleanup() {
   # dev-linux.sh runs with set -e: without this, the first step that fails
   # here (a kill of a Discord that already panicked) ended the cleanup, and
   # left its crash screen, sway and wtype running (task B120).
   set +e
   # A second Ctrl+C must not end the cleanup before the person's Colors
   # are back.
   trap '' INT TERM
   # First, before the wait for Discord to quit: the pictures of settings.
   [ -n "${CHECK_DIR:-}" ] && check_private_drop
   # An area stopped between installing its plugin and removing it.
   [ "${CHECK_DOUBLE_CLICK_INSTALLED:-0}" = 1 ] && check_double_click_uninstall
   if [ "${VIMCORD_CHECK_LAUNCHED:-0}" = 1 ]; then
      [ -n "${DISCORD_PID:-}" ] && kill "$DISCORD_PID" 2>/dev/null
      vimcord_check_await_quit "${DISCORD_PID:-}"
   fi
   [ "${CHECK_COLLAPSE_INSTALLED:-0}" = 1 ] && check_collapse_restore
   [ -n "${HOLD_PID:-}" ] && kill "$HOLD_PID" 2>/dev/null
   [ -n "${TOUCHPAD_PID:-}" ] && kill "$TOUCHPAD_PID" 2>/dev/null
   [ -n "${SWAY_PID:-}" ] && kill "$SWAY_PID" 2>/dev/null
   # After collapse put back the plugins.json it copied, which has the check's
   # Colors, and once Discord has exited: a check that failed before it knew
   # Discord's pid ends Discord only now, with sway.
   if [ "${CHECK_COLORS_PINNED:-0}" = 1 ]; then
      for _ in 1 2 3 4 5 6 7 8 9 10; do
         vimcord_check_discord_up || break
         sleep 1
      done
      check_colors_restore
   fi
   [ -n "${CHECK_DIR:-}" ] && vimcord_check_drop_dir
   if [ "${SHOT_N:-0}" -gt 0 ]; then
      echo "Screenshots: $SHOT_DIR (they show your chats: delete them once you have looked)"
   fi
   return 0
}

# Takes CHECK_DIR away with all the check put there: a step that exits, or a
# Ctrl+C, leaves the area's pictures of the DM list and the channels in it
# (task B160). Only a plugins.json that check_collapse_restore could not put
# back is kept, as it is the person's. Says so when the folder stays.
vimcord_check_drop_dir() {
   check_look_omarchy_home_cleanup
   find "$CHECK_DIR" -maxdepth 1 -type f ! -name plugins.json -delete
   rm -f "$CHECK_DIR/bin/xdg-open" "$CHECK_DIR/collapse/"*.wasm
   for keyboard_file in seat.so sway wtype sock ready touchpad-sock touchpad-ready; do
      rm -f "$CHECK_DIR/keyboard/$keyboard_file"
   done
   rmdir "$CHECK_DIR/bin" "$CHECK_DIR/collapse" "$CHECK_DIR/keyboard" 2>/dev/null
   rmdir "$CHECK_DIR" 2>/dev/null \
      || echo "The check's own folder $CHECK_DIR is not empty; look at what is left and delete it by hand"
}

# One check at a time on this machine: every check shares debug shell port
# 4242, the data folder and the log, so two at once would send one's keys and
# api calls to the other's Discord. The lock is taken before the 'Discord
# Phoenix is running' refusal, which two checks starting in the same second
# both pass. It sits in XDG_RUNTIME_DIR, not the data folder, because the port
# is shared even by checks with different LIBDISCORD_DATA_DIR. It is held on
# fd 9 by this shell only (the processes the check starts get fd 9 closed),
# so it ends when the check does. A second check waits for it up to
# VIMCORD_CHECK_WAIT seconds (default 1800; 0 refuses at once).
vimcord_check_lock() {
   if ! command -v flock >/dev/null 2>&1; then
      echo "vimcord-check needs flock" >&2
      return 1
   fi
   lock="${VIMCORD_CHECK_LOCK:-${XDG_RUNTIME_DIR:-/tmp}/sunbird-vimcord-check.lock}"
   wait_s="${VIMCORD_CHECK_WAIT:-1800}"
   exec 9>>"$lock"
   flock -n 9 && return 0
   if [ "$wait_s" -le 0 ]; then
      echo "Another vimcord-check is running (lock: $lock); refusing (VIMCORD_CHECK_WAIT=0)" >&2
      return 1
   fi
   echo "Another vimcord-check is running (lock: $lock); waiting up to $wait_s s for it to end" >&2
   if ! flock -w "$wait_s" 9; then
      echo "The other vimcord-check still runs after $wait_s s; giving up" >&2
      return 1
   fi
   echo "The other vimcord-check ended; starting" >&2
   VIMCORD_CHECK_WAITED=1
}

# Waits for the check's own Discord to exit after its kill, up to
# VIMCORD_CHECK_QUIT_WAIT seconds (default 30): its pid $1 (empty when the
# check ended before it found Discord's window) and anything that
# vimcord_check_discord_up sees, which past the 'Discord Phoenix is running'
# refusal is this check's. Kills pid $1 hard when it is still there then. Run
# from the cleanup, so the lock is held until Discord has gone: under load
# Discord took longer than the 2 s once waited, and the next check, given the
# lock, refused at once on 'Discord Phoenix is running' (task T75).
vimcord_check_await_quit() {
   quit_s=${VIMCORD_CHECK_QUIT_WAIT:-30}
   quit_end=$(($(date +%s) + quit_s))
   vimcord_check_close_crash_screens
   while { [ -n "$1" ] && kill -0 "$1" 2>/dev/null; } || vimcord_check_discord_up; do
      if [ "$(date +%s)" -ge "$quit_end" ]; then
         echo "Discord still runs $quit_s s after it was told to quit" >&2
         if [ -n "$1" ]; then
            echo "   killing pid $1" >&2
            kill -KILL "$1" 2>/dev/null || true
         fi
         vimcord_check_close_crash_screens -KILL
         sleep 1
         return 0
      fi
      sleep 0.5
      vimcord_check_close_crash_screens
   done
   # A crash screen that started just as the loop saw no Discord.
   sleep 1
   vimcord_check_close_crash_screens
   return 0
}

# Closes, by pid, each crash screen this check's Discord left: after a panic
# Discord relaunches itself as 'discord-phoenix --ui-crashed' with a new pid,
# which the kill of DISCORD_PID misses and the next check then refused on
# as 'Discord Phoenix is running' (task B120). Only a crash screen whose
# environment carries this check's SUNBIRD_LOG is closed, so the person's
# own Discord and another checkout's are left alone. $1: the signal
# (default TERM; -KILL once the wait for Discord to quit has run out).
vimcord_check_close_crash_screens() {
   crash_sig=${1:--TERM}
   for crash_pid in $(pgrep -x discord-phoenix 2>/dev/null); do
      tr '\0' '\n' 2>/dev/null <"/proc/$crash_pid/cmdline" | grep -qx -- '--ui-crashed' || continue
      tr '\0' '\n' 2>/dev/null <"/proc/$crash_pid/environ" | grep -qxF "SUNBIRD_LOG=$LOG" || continue
      echo "Closing the crash screen Discord left after its panic (pid $crash_pid)" >&2
      kill "$crash_sig" "$crash_pid" 2>/dev/null || true
   done
   return 0
}

# True while a Discord Phoenix or a debug shell on port 4242 runs.
vimcord_check_discord_up() {
   pgrep -x discord-phoenix >/dev/null 2>&1 || api /health >/dev/null 2>&1
}

# After waiting on the lock, the check before may still be closing its
# Discord (one from an older vimcord-check.sh did not wait for that): wait
# up to VIMCORD_CHECK_PREV_WAIT seconds (default 60) for it to go before
# refusing. A check that got the lock at once refuses at once, as a running
# Discord is then the person's own.
vimcord_check_await_previous() {
   [ "${VIMCORD_CHECK_WAITED:-0}" = 1 ] || return 0
   vimcord_check_discord_up || return 0
   prev_s=${VIMCORD_CHECK_PREV_WAIT:-60}
   echo "The other vimcord-check's Discord is still closing; waiting up to $prev_s s for it to exit" >&2
   prev_end=$(($(date +%s) + prev_s))
   while [ "$(date +%s)" -lt "$prev_end" ]; do
      sleep 1
      vimcord_check_discord_up || return 0
   done
   return 0
}

# Opens the most recent channel: Ctrl+K, then Return once the quick switcher
# shows, not after a fixed wait (under load the switcher opened after Return
# came, task T61), and not at all when none shows: it would send a draft, so
# the check ends (task B159b). When the title stays as it was, closes what is
# open with Escape and tries once more. When the second try leaves the title
# too, it marks the check failed and, as before, the areas still run.
check_open_channel() {
   open_what="open a channel (Ctrl+K Return)"
   open_before=$(check_title)
   for open_try in 1 2; do
      # check_step's wait lets the switcher draw its rows.
      check_step "Ctrl+K" -M ctrl -k k -m ctrl || return 1
      check_switcher_return "$open_what" || return 1
      if [ "$open_before" != "$(check_title)" ]; then
         echo "   title changed"
         return 0
      fi
      if [ "$open_try" -eq 1 ]; then
         # A slow first try may open the channel late: a second Ctrl+K
         # Return would then leave it.
         sleep 1
         if [ "$open_before" != "$(check_title)" ]; then
            echo "   title changed (late)"
            return 0
         fi
         echo "   title unchanged; Escape and Ctrl+K Return once more"
         check_keys -k Escape || true
         sleep 1
         # Escape can leave it open (task T95): the next Ctrl+K would close it.
         if [ "$(check_switcher_open)" = open ]; then
            echo "   Escape left the quick switcher open: Ctrl+K closes it"
            check_keys -M ctrl -k k -m ctrl -s 800 -k Escape || true
            sleep 1
         fi
      fi
   done
   check_fail "'$open_what' left the window title as it was"
}

# Says which data folder Discord used (its log names its own log file in it)
# and whether it is signed in. Waits up to VIMCORD_CHECK_LOGIN_WAIT seconds
# (default 60) for Discord's 'fully loaded' line or its login screen. Fails
# at once when Discord came up signed out: no area can run on the login
# screen, and each would fail on its own effect instead (tasks T72, T74).
# Under heavy load the OS keychain may not answer, and Discord then shows
# the login screen although the account is signed in: that reason is named.
check_signed_in() {
   login_end=$(($(date +%s) + ${VIMCORD_CHECK_LOGIN_WAIT:-60}))
   login_state=""
   while [ -z "$login_state" ]; do
      # Discord's summary may name only the first screen, '(friends)', and
      # log 'signed in: READY' after it (task B98): both mean signed in.
      if grep -q 'fully loaded at .*(signed in\|session: signed in: READY' "$LOG" 2>/dev/null; then
         login_state="in"
      elif grep -q 'first screen (login)\|fully loaded at .*(login\|OS keychain is unavailable' "$LOG" 2>/dev/null; then
         login_state="out"
      elif [ "$(date +%s)" -ge "$login_end" ]; then
         login_state="unknown"
      else
         sleep 1
      fi
   done
   used=$(grep -o 'session start .* file=[^ ]*' "$LOG" 2>/dev/null | head -n 1 | sed 's/.* file=//; s,/logs/discord-desktop\.log$,,')
   echo "Discord's data folder: ${used:-not in its log} (LIBDISCORD_DATA_DIR=$LIBDISCORD_DATA_DIR)"
   case "$login_state" in
      in)
         echo "Discord is signed in"
         return 0
         ;;
      unknown)
         echo "   no 'fully loaded' line nor login screen in Discord's log after ${VIMCORD_CHECK_LOGIN_WAIT:-60} s; going on"
         return 0
         ;;
   esac
   if grep -q 'OS keychain is unavailable' "$LOG" 2>/dev/null; then
      echo "FAIL: Discord Phoenix came up signed out: the OS keychain did not answer, so it could not read the account's secrets (log: $LOG)." >&2
      echo "   Run the check again when the machine is less busy, or check that the keyring service runs." >&2
      return 1
   fi
   echo "FAIL: Discord Phoenix is signed out (its login screen came up; log: $LOG)." >&2
   echo "   Sign Discord Phoenix in on that data folder, or set LIBDISCORD_DATA_DIR to the folder that holds the signed-in account" >&2
   return 1
}

vimcord_check() {
   case "${1:-}" in
      -h|--help|help)
         vimcord_check_usage
         return
         ;;
   esac
   for tool in sway swaymsg wtype grim jq; do
      if ! command -v "$tool" >/dev/null 2>&1; then
         echo "vimcord-check needs $tool" >&2
         exit 1
      fi
   done
   case "${VIMCORD_CHECK_KEYBOARD:=wtype}" in
      wtype) ;;
      kernel)
         for tool in python3 cc; do
            if ! command -v "$tool" >/dev/null 2>&1; then
               echo "vimcord-check needs $tool for VIMCORD_CHECK_KEYBOARD=kernel" >&2
               exit 1
            fi
         done
         ;;
      *)
         echo "VIMCORD_CHECK_KEYBOARD is wtype or kernel, not '$VIMCORD_CHECK_KEYBOARD'" >&2
         exit 1
         ;;
   esac
   vimcord_check_lock || exit 1
   vimcord_check_await_previous
   if vimcord_check_discord_up; then
      echo "Discord Phoenix is running; close it first (vimcord-check never closes yours)" >&2
      exit 1
   fi
   # From here on any Discord Phoenix is this check's: the cleanup waits for
   # it to exit before the lock frees.
   VIMCORD_CHECK_LAUNCHED=1
   LOG="${SUNBIRD_LOG:-/tmp/sunbird-vimcord-check.log}"
   # In Discord's environment, and so in its crash screen's, for
   # vimcord_check_close_crash_screens to know them by.
   SUNBIRD_LOG="$LOG"
   export SUNBIRD_LOG
   CHECK_FAILED=0
   CHECK_DIR=$(mktemp -d "${TMPDIR:-/tmp}/vimcord-check.XXXXXX")
   SHOT_DIR="${VIMCORD_CHECK_SHOTS:-}"
   if [ -z "$SHOT_DIR" ]; then
      SHOT_DIR=$(mktemp -d "${TMPDIR:-/tmp}/vimcord-shots.XXXXXX")
   fi
   mkdir -p "$SHOT_DIR"
   SHOT_N=0
   trap vimcord_check_cleanup EXIT
   trap 'exit 1' INT TERM
   # Under check_look_omarchy_home's stand-in home Discord picked
   # ~/.config/discord-phoenix, which holds no account, while the person's
   # own launches use DATA's parent (task T74): name that folder.
   LIBDISCORD_DATA_DIR="${LIBDISCORD_DATA_DIR:-${DATA%/sunbird}}"
   export LIBDISCORD_DATA_DIR
   check_look_omarchy_home
   cat >"$CHECK_DIR/config" <<EOF
output HEADLESS-1 resolution ${CHECK_W}x${CHECK_H}
exec sh -c 'printf "%s %s\\n" "\$WAYLAND_DISPLAY" "\$SWAYSOCK" >"$CHECK_DIR/env.part" && mv "$CHECK_DIR/env.part" "$CHECK_DIR/env"'
EOF
   if [ "$VIMCORD_CHECK_KEYBOARD" = kernel ]; then
      if ! check_keyboard_start; then
         echo "FAIL: no kernel keyboard (VIMCORD_CHECK_KEYBOARD=kernel)" >&2
         exit 1
      fi
      # LIBSEAT_BACKEND=none is no backend: only the preload names a real one.
      # Without the XKB_DEFAULT_* the keyboard has the US layout.
      env -u WAYLAND_DISPLAY -u DISPLAY -u SWAYSOCK -u WLR_LIBINPUT_NO_DEVICES \
         -u XKB_DEFAULT_RULES -u XKB_DEFAULT_MODEL -u XKB_DEFAULT_LAYOUT \
         -u XKB_DEFAULT_VARIANT -u XKB_DEFAULT_OPTIONS \
         WLR_BACKENDS=headless,libinput LIBSEAT_BACKEND=none \
         KERNEL_KEYBOARD_NODE="$KEYBOARD_NODE" KERNEL_KEYBOARD_PHYS="$KEYBOARD_PHYS" \
         LD_PRELOAD="$CHECK_DIR/keyboard/seat.so" \
         "$CHECK_DIR/keyboard/sway" -c "$CHECK_DIR/config" >"$CHECK_DIR/sway.log" 2>&1 9>&- &
   else
      # Headless and with no input devices: nothing here reaches the desktop.
      env -u WAYLAND_DISPLAY -u DISPLAY -u SWAYSOCK WLR_BACKENDS=headless WLR_LIBINPUT_NO_DEVICES=1 \
         sway -c "$CHECK_DIR/config" >"$CHECK_DIR/sway.log" 2>&1 9>&- &
   fi
   SWAY_PID=$!
   deadline=$(($(date +%s) + 20))
   while [ ! -s "$CHECK_DIR/env" ]; do
      if [ "$(date +%s)" -ge "$deadline" ] || ! kill -0 "$SWAY_PID" 2>/dev/null; then
         echo "Headless sway did not start:" >&2
         cat "$CHECK_DIR/sway.log" >&2
         exit 1
      fi
      sleep 0.2
   done
   read -r WAYLAND_DISPLAY SWAYSOCK <"$CHECK_DIR/env"
   export WAYLAND_DISPLAY SWAYSOCK
   echo "Headless sway on $WAYLAND_DISPLAY"
   if [ "$VIMCORD_CHECK_KEYBOARD" = kernel ]; then
      if ! check_keyboard_opened; then
         echo "FAIL: the check's sway did not open the kernel keyboard and only that" >&2
         exit 1
      fi
   else
      # A virtual keyboard held for the whole check, so the seat keeps one and
      # Discord's wl_keyboard lives between the wtype runs.
      # shellcheck disable=SC2086 # WTYPE_US is a word list on purpose.
      timeout 3600 wtype $WTYPE_US -s 3600000 9>&- &
      HOLD_PID=$!
   fi

   # Return on a message with only a link opens it with xdg-open: this one
   # only counts the call, so no browser opens and no link is kept.
   mkdir -p "$CHECK_DIR/bin"
   printf '#!/bin/sh\necho opened >>"%s/xdg-open.count"\n' "$CHECK_DIR" >"$CHECK_DIR/bin/xdg-open"
   chmod +x "$CHECK_DIR/bin/xdg-open"
   # The steps read system24's colors, whatever the person picked (T117).
   CHECK_COLORS_PINNED=1
   if ! check_colors_pin; then
      echo "FAIL: could not save system24 as vimcord's Colors in $DATA/plugins.json" >&2
      exit 1
   fi
   # RUST_BACKTRACE=full: a panic's log line comes with its backtrace, every
   # frame with its address. With 1, Discord's unnamed frames are left out
   # and no frame has an address to read against the kept maps (task T58),
   # so a RUST_BACKTRACE=1 from the shell is not taken.
   PATH="$CHECK_DIR/bin:$PATH" SUNBIRD_NO_X11=1 RUST_BACKTRACE=full vimcord "${1:-}" 9>&-
   if ! api /plugins 2>/dev/null | tr -d ' \n' | grep -q '"name":"vimcord","enabled":true'; then
      echo "FAIL: vimcord is not on (log: $LOG)" >&2
      exit 1
   fi
   # Discord's pid from its window: the AppImage hands Discord to init, so
   # the launched pid is not Discord's.
   deadline=$(($(date +%s) + 60))
   DISCORD_PID=""
   while [ -z "$DISCORD_PID" ]; do
      if [ "$(date +%s)" -ge "$deadline" ]; then
         echo "FAIL: no Discord window in the headless sway in 60 s (log: $LOG)" >&2
         exit 1
      fi
      sleep 1
      DISCORD_PID=$(swaymsg -t get_tree 2>/dev/null \
         | jq -r '[.. | objects | select(.app_id? // "" | length > 0) | .pid][0] // ""')
   done
   check_keep_maps
   # Let Discord load before the keys.
   sleep "${VIMCORD_CHECK_SETTLE:-10}"
   check_alive "start" || exit 1
   check_signed_in || exit 1

   # VIMCORD_CHECK_STEPS names one more file of areas (check-microcord.sh's),
   # which may also redefine the steps here, as the first channel's open.
   # shellcheck disable=SC1090
   [ -z "${VIMCORD_CHECK_STEPS:-}" ] || . "$VIMCORD_CHECK_STEPS"
   # Ctrl+K and Return are not vimcord's: they open the most recent channel
   # from the quick switcher, so J/K and j/k have a channel to act on.
   check_open_channel || exit 1
   # Never press keys in a server's honeypot channel (task B106).
   check_honeypot_leave
   [ "${VIMCORD_CHECK_LONG_FIRST:-0}" = 0 ] || check_walk_long_first
   # The areas' steps, in this order: each starts where the one before left
   # Discord. VIMCORD_CHECK_AREAS runs only the areas it names (e.g. look).
   # escape_ladder goes last: its final Escape is the ladder's last rung that is sent.
   for area in ${VIMCORD_CHECK_AREAS:-box insert_keys scroll cursor_walk cursor_keys places switcher panels keys_page message react open look list_hold double_click escape_ladder}; do
      "check_${area}_steps"
   done

   if [ "$CHECK_FAILED" -ne 0 ]; then
      echo "vimcord-check failed (log: $LOG)" >&2
      exit 1
   fi
   echo "vimcord-check passed: no panic, every key had its effect"
}
