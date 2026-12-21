# shellcheck shell=sh
# vimcord-check's steps for Discord's own panels and unread channels. Sourced
# by vimcord-check.sh.

# Under load (task B99), Discord and vimcord can show a key's effect later
# than check_step's 1.5 s: Ctrl-l's status bar was seen still naming the
# channels pane then, and drawn by the next step. And Discord drops a channel
# open that comes while it is still opening the last one (task R37), while
# the window title changes before it is done. So the pane steps below wait
# for the effect, up to VIMCORD_CHECK_EFFECT_WAIT seconds (default 10), and
# after a title change for Discord's screen to stop changing, before the next
# key. A step whose key may rightly change nothing (Return on a server
# folder) waits PANELS_MAYBE_WAIT seconds. Both are whole seconds.
PANELS_WAIT="${VIMCORD_CHECK_EFFECT_WAIT:-10}"
PANELS_MAYBE_WAIT=4

# Waits until the window title and check_main both stay the same for 1.5 s
# (six looks 0.3 s apart), up to PANELS_WAIT seconds: Discord has drawn the
# channel it opened. The title alone is not enough: under load the title
# changed while the screen still showed the channel it left. A screen that
# never stops (an animated emoji, a typing indicator) only costs the wait.
panels_settle() {
   settle_end=$(($(date +%s) + PANELS_WAIT))
   settle_last=""
   settle_same=0
   while [ "$(date +%s)" -lt "$settle_end" ]; do
      settle_now="$(check_title) $(check_main)"
      if [ "$settle_now" = "$settle_last" ]; then
         settle_same=$((settle_same + 1))
         [ "$settle_same" -ge 5 ] && return 0
      else
         settle_same=0
      fi
      settle_last="$settle_now"
      sleep 0.3
   done
}

# check_step, then waits up to <seconds> for the window title (title), the
# status bar (bar) or the screen left of the member list (main) to change
# from what it was before the keys: the bar can change before the title
# (Return in the servers pane goes to the messages pane at once), so a step
# waits on what it reads. A changed title or screen waits for panels_settle
# too: a screen read at the first change can be mid-way, and under load
# (task B100) Escape's closed search was drawn only after the next step had
# read its screen from before, so Space s g seemed to change nothing.
# Returns 1 only when the keys could not be sent.
# Usage: panels_step title|bar|main <seconds> <what> <keys>...
panels_step() {
   step_read="check_$1"
   step_secs="$2"
   shift 2
   step_was=$($step_read)
   check_step "$@" || return 1
   step_end=$(($(date +%s) + step_secs))
   while [ "$(date +%s)" -lt "$step_end" ]; do
      if [ "$($step_read)" != "$step_was" ]; then
         [ "$step_read" = check_bar ] || panels_settle
         return 0
      fi
      sleep 0.2
   done
}

# check_title_changes, waiting for the change as panels_step does.
panels_title_changes() {
   title_what="$1"
   title_before=$(check_title)
   panels_step title "$PANELS_WAIT" "$@" || return 1
   if [ "$title_before" = "$(check_title)" ]; then
      check_fail "'$title_what' left the window title as it was"
   else
      echo "   title changed"
   fi
}

# After a key that may have opened another channel (task B110): says when
# it is a honeypot. The panels steps press only moves after such a key (the
# next move, or 1 j Return and the like in the servers pane), and
# check_honeypot_leave runs before their own keys. $1 is the title before
# the key: under load the title changes late (task B118), and read before it
# did, it names the place before, so a honeypot would pass as safe. So it
# first waits up to 5 s for the title to differ from $1 (at once when it
# already does).
panels_moved() {
   check_honeypot_title_moved "$1" || true
   check_honeypot_moved || true
}

# panels_title_changes for a key that opens another channel, then
# panels_moved.
panels_move() {
   panels_title_changes "$@" || return 1
   panels_moved "$title_before"
}

# check_main_changes, waiting for the change as panels_step does.
panels_main_changes() {
   main_what="$1"
   main_before=$(check_main)
   panels_step main "$PANELS_WAIT" "$@" || return 1
   if [ "$main_before" = "$(check_main)" ]; then
      check_fail "'$main_what' changed nothing on screen"
   else
      echo "   screen changed"
   fi
}

# check_bar_changes, waiting for the change as panels_step does.
panels_bar_changes() {
   bar_what="$1"
   bar_before=$(check_bar)
   panels_step bar "$PANELS_WAIT" "$@" || return 1
   if [ "$bar_before" = "$(check_bar)" ]; then
      check_fail "'$bar_what' left the status bar as it was"
   else
      echo "   status bar changed"
   fi
}

check_panels_steps() {
   # Discord's own panels. ]u needs an unread channel, which the account may
   # not have, so it only says what it saw. Mute, deafen, disconnect and
   # mark-read change the account and are never sent here.
   # With no unread channel the title stays, and panels_moved waits its 5 s.
   unread_from=$(check_title)
   check_title_note "]u: next unread channel" -k bracketright -k u || exit 1
   panels_moved "$unread_from"
   unread_from=$(check_title)
   check_title_note "[u: back to the previous unread channel" -k bracketleft -k u || exit 1
   # [u can open an unread channel ]u did not: never press the panels' keys
   # in a honeypot (task B110), nor read its title before it changed (B118).
   check_honeypot_title_moved "$unread_from" || true
   check_honeypot_leave
   panels_main_changes "Space i: the inbox opens" -k space -k i || exit 1
   panels_main_changes "Escape closes the inbox" -k Escape || exit 1
   panels_main_changes "Space n: the inbox opens" -k space -k n || exit 1
   panels_main_changes "Escape closes the inbox Space n opened" -k Escape || exit 1
   panels_main_changes "Space p: the pins open" -k space -k p || exit 1
   panels_main_changes "Escape closes the pins" -k Escape || exit 1
   # / opens search in INSERT; Escape goes to Discord too, as vimcord opened it.
   idle_label=$(check_search_label)
   panels_main_changes "/: search opens" -k slash || exit 1
   channel_label=$(check_search_label)
   if [ "$idle_label" = none ] || [ "$channel_label" = none ]; then
      check_fail "'/': no search box found in the window's top right part (check_search_box)"
   elif [ "$channel_label" = "$idle_label" ]; then
      check_fail "'/' showed no 'in: <channel>' scope in the search box (or the box is not where check_search_label looks)"
   else
      echo "   the search box shows a scope (in: this channel)"
   fi
   check_search_escape "Escape leaves search" || exit 1
   # The box takes text as a search, never as a message: Return is not sent.
   panels_main_changes "/ how: text in search" -k slash -s 800 -k h -k o -k w || exit 1
   check_search_escape "Escape leaves search with text in it" || exit 1
   panels_main_changes "Space s s: search opens" -k space -k s -k s || exit 1
   check_search_escape "Escape leaves Space s s's search" || exit 1
   panels_main_changes "Space s g: search everywhere opens" -k space -k s -k g || exit 1
   check_search_everywhere "$idle_label" "$channel_label"
   check_search_escape "Escape leaves search everywhere" || exit 1
   panels_main_changes "Space s g how: text in search everywhere" -k space -k s -k g -s 800 -k h -k o -k w || exit 1
   check_search_escape "Escape leaves search everywhere with text in it" || exit 1
   check_settings_steps
   # Space backtick goes to the last server (or the DMs) and back again.
   panels_move "Space backtick: the last server" -k space -k grave || exit 1
   panels_move "Space backtick: back again" -k space -k grave || exit 1
   check_honeypot_leave
   check_pane_steps
}

# The panes: 2 picks the channel list (the status bar names it) and puts
# Discord's focus there, ringing the open channel; j opens the next channel
# and k the previous one, back where it was (check_channel_keys; from a
# channel off the channel list it ends in the listed one below). Return
# opens the ringed row, but a ringed voice channel would be joined, so Return
# is checked in the servers pane instead: 1 rings the row Discord remembers
# in the server list (the DMs, or a server rung or opened before), j moves
# the ring and k moves it back. Return opens the remembered row, or the first
# server after it when that row is a folder or the server already open
# (check_server_opens), and Space
# backtick goes back. Before the servers pane, check_folder_setup puts
# Discord in a server just below a server folder, so the walk starts on the
# open server, and check_folder_back goes back to the channel before it, so
# the steps after start in the same channel.
# Return leaves the list for the messages pane, from which Tab steps to the
# members pane and Escape goes back.
check_pane_steps() {
   check_bare_return_learn
   panels_bar_changes "2: the status bar shows the channels pane" -k 2 || exit 1
   # For Ctrl-h (check_side_pane_steps): no tooltip covers the bar yet.
   pane_channels_bar=$(check_bar_hints)
   check_channel_keys || exit 1
   check_folder_setup || exit 1
   panels_bar_changes "1: the servers pane" -k 1 || exit 1
   check_ring_moves "j in the servers pane: the ring moves, the title stays" -k j || exit 1
   check_ring_moves "k in the servers pane: the ring moves back" -k k || exit 1
   check_server_opens "Return in the servers pane: the ringed row opens" || exit 1
   panels_move "Space backtick: back to the channel before" -k space -k grave || exit 1
   check_folder_back || exit 1
   check_honeypot_leave
   panels_bar_changes "Tab: the members pane" -k Tab || exit 1
   panels_bar_changes "Escape: back to the messages pane" -k Escape || exit 1
   check_side_pane_steps
}

# Ctrl-h and Ctrl-l pick the pane to the left and right of the messages
# pane (the status bar names it, as for 1 to 4), and l in the servers pane
# opens the ringed row as Return does (task T13). l is checked in the servers
# pane for the reason Return is: a ringed voice channel would be joined.
check_side_pane_steps() {
   # The bar before Ctrl-h is no fair mark: the server list's name tooltip
   # from the walk above stays over the bar's left end until Discord's
   # focus leaves that list, which Ctrl-h does. So the messages pane's bar
   # is taken after Ctrl-l, and Ctrl-h from the members pane must match it.
   before_bar=$(check_bar_hints)
   panels_bar_changes "Ctrl-h: the channels pane, left of messages" -M ctrl -k h -m ctrl || exit 1
   channels_bar=$(check_bar_hints)
   if [ "$channels_bar" = "$pane_channels_bar" ]; then
      echo "   status bar names the channels pane, as after 2"
   else
      check_fail "'Ctrl-h' from the messages pane left the status bar unlike the channels pane's after 2"
   fi
   panels_bar_changes "Ctrl-l: back to the messages pane" -M ctrl -k l -m ctrl || exit 1
   messages_bar=$(check_bar_hints)
   if [ "$messages_bar" = "$before_bar" ]; then
      echo "   status bar as before Ctrl-h"
   else
      echo "   status bar not as before Ctrl-h (a tooltip over it then?)"
   fi
   panels_bar_changes "Ctrl-l: the members pane, right of messages" -M ctrl -k l -m ctrl || exit 1
   case "$(check_bar_hints)" in
      "$channels_bar") check_fail "'Ctrl-l' from the messages pane showed the channels pane" ;;
      "$messages_bar") check_fail "'Ctrl-l' from the messages pane stayed there" ;;
   esac
   panels_bar_changes "Ctrl-h: back to the messages pane" -M ctrl -k h -m ctrl || exit 1
   check_bar_is "$messages_bar" "Ctrl-h from the members pane" || exit 1
   panels_bar_changes "1: the servers pane, for l" -k 1 || exit 1
   check_l_opens || exit 1
   # The next area presses its keys where panels leaves Discord: never in a
   # honeypot (task B110), should Ctrl-o not have gone back.
   check_honeypot_leave
}

# l in the servers pane: opens the ringed row. As in check_server_opens, the
# ring may be on a server folder or the open server, whose l leaves the
# title, so 1 j moves it on, up to eight rows. Once a server opens, Ctrl-o
# (back) goes to the channel the walk started in, which must bring its title
# back: Space backtick cannot, since from the server the check started in
# it toggled elsewhere (seen in a live run). A folder l opened stays open.
check_l_opens() {
   l_before=$(check_title)
   panels_step title "$PANELS_MAYBE_WAIT" "l in the servers pane: the ringed row opens" -k l || return 1
   l_rows=0
   while [ "$l_before" = "$(check_title)" ] && [ "$l_rows" -lt 8 ]; do
      echo "   title unchanged: the ringed row is a server folder or the open server"
      l_rows=$((l_rows + 1))
      panels_step main "$PANELS_MAYBE_WAIT" "1 j: the ring moves to the next row" -k 1 -k j || return 1
      panels_step title "$PANELS_MAYBE_WAIT" "l: the ringed row opens" -k l || return 1
   done
   if [ "$l_before" = "$(check_title)" ]; then
      check_fail "'l' in the servers pane left the window title as it was, on $((l_rows + 1)) rows"
      return 0
   fi
   echo "   title changed"
   panels_moved "$l_before"
   panels_step title "$PANELS_WAIT" "Ctrl-o: back to the channel before l" -M ctrl -k o -m ctrl || return 1
   if [ "$l_before" = "$(check_title)" ]; then
      echo "   title back to the channel before l"
   else
      check_fail "'Ctrl-o' did not go back to the channel before l"
   fi
}

# What of Discord's search shows: 'ring' (the blue focus ring of its box, a
# run of 150 px in that blue) and 'popup' (its Filters popup), both, or
# nothing. It looks at the top 200 px of the window's right 700, which hold
# both in a server and in a DM, whose box sits left of the profile panel.
# The popup is 8 rows or more with a run in its fill as wide as it is, 354
# px give or take 4. The width tells it from the 'Add to Channel List' banner
# (task B156), which has the same fill: a channel outside the account's
# channel list shows it under the header, as wide as the messages pane, and
# with search closed only its text's few rows have shorter runs. The popup's
# fill is 29,29,29 on Discord 2.0.100825 and 2.0.101652 alike (task B177),
# unlike the quick switcher's.
check_search_open() {
   grim -t ppm -g "$((CHECK_W - 700)),20 700x200" - 2>/dev/null | tail -c $((700 * 200 * 3)) \
      | od -An -v -tu1 -w3 | awk '
      function fill_ends() {
         if (fill >= 350 && fill <= 358) rows++
         fill = 0
      }
      (NR - 1) % 700 == 0 { blue = 0; fill_ends() }
      {
         blue = ($1 == 88 && $2 == 101 && $3 == 242) ? blue + 1 : 0
         if ($1 == 29 && $2 == 29 && $3 == 29) fill++; else if (fill) fill_ends()
         if (blue == 150) ring = "ring"
      }
      # A failed or short capture must not read as a closed search.
      END {
         fill_ends()
         if (rows >= 8) popup = "popup"
         if (NR < 700 * 200) print "an unreadable screen"; else print ring (ring && popup ? " " : "") popup
      }'
}

# One Escape with search open: fails when the box still has its focus ring,
# or the popup still shows, once the screen settles (task B129: a changed
# screen alone passed with only the 'in:' chip gone). Fails too when it does
# not see both before the Escape, as it could then not see them stay.
# Usage: check_search_escape <what>
check_search_escape() {
   search_what="$1"
   search_was=$(check_search_open)
   if [ "$search_was" != "ring popup" ]; then
      check_fail "'$search_what': search is not open before it, or check_search_open cannot see it (saw '${search_was:-nothing}')"
   fi
   panels_main_changes "$search_what" -k Escape || return 1
   search_left=$(check_search_open)
   if [ -n "$search_left" ]; then
      check_fail "'$search_what' left search open: $search_left still on screen"
      # Close it, so the next steps' keys do not type into it.
      check_step "Escape again, to close the search left open" -k Escape || return 1
   else
      echo "   search closed: no focus ring, no popup"
   fi
}

# A checksum of the text in Discord's search box, right of where its caret
# blinks (task T13). `/` searches this channel and puts an 'in: <channel>'
# scope chip there; Space s g (Ctrl+Shift+F) opens the search with no chip, so
# the box reads 'Search <server or DM name>' as it does while closed: the
# whole server, which is as far as this Discord build's search reaches.
check_search_label() {
   box_at=$(check_search_box)
   if [ -z "$box_at" ]; then
      echo none
      return 0
   fi
   grim -g "$((${box_at% *} + 12)),$((${box_at#* } + 7)) 200x18" - 2>/dev/null | cksum | cut -d ' ' -f 1
}

# Where the search box's top left corner is on the headless screen, as 'x y';
# nothing when none is found. The box is 243 or 244 px wide and 31 high, with
# a border in grey, or in the blue of the focused box: its top is a run of one
# of them 240 to 250 px wide (a pane's frame beside it can add 2 px), with
# border below the left end for 8 rows and a border row again 26 to 34 px
# below. It is looked for in the window's right 700 px, not at a fixed place:
# - Next to a member list it ends the messages pane's header, 763 to 1006 in
#   a window 1280 wide; otherwise it can end at the window's right edge, 1028
#   to 1270 (task B177: both on Discord 2.0.100825 and 2.0.101652 alike).
# - Discord's 'This build expires' banner, shown in a build's last days,
#   pushes the header down (task B96).
check_search_box() {
   grim -t ppm -g "$((CHECK_W - 700)),20 700x260" - 2>/dev/null | tail -c $((700 * 260 * 3)) \
      | od -An -v -tu1 -w3 | awk -v left="$((CHECK_W - 700))" '
      # A run of one border color ended before column x of row y.
      function run_ends() {
         if (color && run >= 240 && run <= 250) { n++; at_x[n] = x - run; at_y[n] = y }
         run = 0
      }
      BEGIN { x = y = 0 }
      {
         now = ($1 == 38 && $2 == 38 && $3 == 38) ? 1 : ($1 == 88 && $2 == 101 && $3 == 242) ? 2 : 0
         if (now != color) { run_ends(); color = now }
         run++
         if (now) border[x, y] = 1
         if (++x == 700) { run_ends(); color = 0; x = 0; y++ }
      }
      END {
         for (i = 1; i <= n; i++) {
            for (d = 1; d <= 8; d++) if (!((at_x[i], at_y[i] + d) in border) || (at_x[i] + 1, at_y[i] + d) in border) break
            if (d <= 8) continue
            for (d = 26; d <= 34; d++) if ((at_x[i] + 120, at_y[i] + d) in border) {
               print at_x[i] + left, at_y[i] + 20
               exit
            }
         }
      }'
}

# After Space s g: fails unless the search box's text is as while closed
# ($1, no scope chip) and not as after / ($2, 'in: <channel>'). Looks four
# times over 0.6 s, so a blinking caret cannot fail it.
# Usage: check_search_everywhere <label closed> <label after />
check_search_everywhere() {
   if [ "$1" = none ]; then
      check_fail "'Space s g': no search box found in the window's top right part (check_search_box)"
      return 0
   fi
   for _ in 1 2 3 4; do
      label=$(check_search_label)
      if [ "$label" = "$1" ]; then
         echo "   the search box has no 'in: <channel>' scope: the whole server"
         return 0
      fi
      sleep 0.2
   done
   if [ "$label" = "$2" ]; then
      check_fail "'Space s g' searches this channel only: the box shows its 'in:' scope"
   else
      check_fail "'Space s g' left the search box's text unlike the closed box's: not searching everywhere?"
   fi
}

# A checksum of the status bar's left 700 px: the mode block and the pane's
# key hints ('3 messages', '2 channels'), clear of its right end, where the
# channel's name sits and a toast can reach into the bar for a while.
check_bar_hints() {
   grim -g "0,$((CHECK_H - 20)) 700x20" - 2>/dev/null | cksum | cut -d ' ' -f 1
}

# Fails, and returns 1, when check_bar_hints differs from $1, taken in the
# pane the keys named in $2 should have come back to. Looks for up to 2 s,
# so a tooltip or toast fading over the bar cannot fail it.
check_bar_is() {
   for _ in 1 2 3 4 5 6 7 8 9 10; do
      if [ "$(check_bar_hints)" = "$1" ]; then
         echo "   status bar as in the messages pane"
         return 0
      fi
      sleep 0.2
   done
   check_fail "'$2' left the status bar unlike the messages pane's"
   return 1
}

# j and k in the channels pane (task B62): j opens the next channel (the
# window title changes) and the pane stays (the status bar still names it),
# then k opens the previous one, the channel the steps started in. They send
# what J and K send (Alt+Down/Up), which the places steps send already.
# From a channel outside the account's channel list (task B156) k cannot go
# back: j and k go to the listed channels below and above its place in the
# server. There a second j must open what the first one did.
check_channel_keys() {
   channel_start=$(check_title)
   channel_bar=$(check_bar_hints)
   panels_move "j in the channels pane: the next channel opens" -k j || return 1
   channel_next=$(check_title)
   if [ "$(check_bar_hints)" = "$channel_bar" ]; then
      echo "   status bar still names the channels pane"
   else
      echo "   status bar changed after j (a tooltip or toast over it?)"
   fi
   panels_move "k in the channels pane: the previous channel opens" -k k || return 1
   if [ "$(check_title)" = "$channel_start" ]; then
      echo "   title back to the channel before j"
   elif check_channel_off_list "$channel_start"; then
      echo "   the channel before j is not on the channel list: k went to the listed one above it"
      panels_move "j in the channels pane again: the channel below" -k j || return 1
      if [ "$(check_title)" = "$channel_next" ]; then
         echo "   title back to the channel the first j opened"
      else
         check_fail "'j' after 'k' in the channels pane did not go back to the channel the first j opened"
      fi
   else
      check_fail "'k' after 'j' in the channels pane did not go back to the channel before j"
   fi
}

# Whether the server channel window title $1 names ("#name | server -
# Discord") is outside the account's channel list, from Discord's cache.
# False too when that cannot be told.
check_channel_off_list() {
   case "$1" in
      "#"*" | "*" - Discord") ;;
      *) return 1 ;;
   esac
   off_args=$(jq -cn --arg title "$1" '$title')
   off_said=$(check_big_await "$CHECK_STORE_JS"'storeGuilds().then(guilds => {
      const title = '"$off_args"';
      const named = guilds.flatMap(g => g.channels.filter(c => "#" + c.name + " | " + g.name + " - Discord" === title));
      globalThis.__vimcordBig = named.length && named.every(c => !c.listed) ? "off" : "on";
   }, e => { globalThis.__vimcordBig = "error " + e; }); 1' 30)
   [ "$off_said" = off ]
}

# For a key that moves Discord's ring in a list: fails when the window title
# changes (something opened) or when nothing changes on screen (no ring
# moved). The member list is outside check_main's strip, so its timers count
# for nothing.
check_ring_moves() {
   what="$1"
   shift
   before=$(check_title)
   before_main=$(check_main)
   check_step "$what" "$@" || return 1
   if [ "$before" != "$(check_title)" ]; then
      check_fail "'$what' changed the window title: it opened something"
   elif [ "$before_main" = "$(check_main)" ]; then
      check_fail "'$what' changed nothing on screen: no ring moved"
   else
      echo "   title unchanged, screen changed"
   fi
}

# Return in the servers pane, which opens the ringed row. The ring may be on
# a server folder (in a list of folders) or on the server already open (when
# the check starts in a server just below a folder), and Return there leaves
# the title as it was: it opens the folder, or seemingly does nothing (both
# were seen). So while the title stays, 1 rings that row again, j moves the
# ring to the row after it (the folder's first server when it opened) and
# Return opens that, for up to eight rows. Once a server opens,
# check_row_back presses Return on the row before it again, so Discord's list
# and the open channel end as before. Fails when no row changes the title.
check_server_opens() {
   # check_step sets what, so the step's own name is kept apart.
   server_what="$1"
   before=$(check_title)
   check_bare_return_pane servers
   panels_step title "$PANELS_MAYBE_WAIT" "$server_what" -k Return || return 1
   rows=0
   while [ "$before" = "$(check_title)" ] && [ "$rows" -lt 8 ]; do
      echo "   title unchanged: the ringed row is a server folder or the open server"
      rows=$((rows + 1))
      panels_step main "$PANELS_MAYBE_WAIT" "1 j: the ring moves to the next row" -k 1 -k j || return 1
      check_bare_return_pane servers
      panels_step title "$PANELS_MAYBE_WAIT" "Return: the ringed row opens" -k Return || return 1
   done
   if [ "$before" = "$(check_title)" ]; then
      check_fail "'$server_what' left the window title as it was, on $((rows + 1)) rows"
      return 0
   fi
   echo "   title changed"
   panels_moved "$before"
   if [ "$rows" -gt 0 ]; then
      check_row_back "$before" || return 1
   fi
}

# After check_server_opens walked past rows whose Return left the title: 1
# rings the server it opened, k the row before it, and Return there again.
# That row was a server folder, whose Return closes it again and leaves the
# title, or the server the check started in (a check that starts in a server
# just below a folder: 1 rings the open server, whose Return changes nothing),
# whose Return opens it again and brings back the title the walk started
# from. Then Ctrl-o goes back to the server the walk opened, so the next
# step's Space backtick changes the title either way, and check_folder_back
# goes on back to the starting channel. Fails when the title becomes any
# other.
# Usage: check_row_back <the title before the walk>
check_row_back() {
   start_title="$1"
   opened_title=$(check_title)
   check_step "1 k: the ring on the row before the opened server" -k 1 -k k || return 1
   check_bare_return_pane servers
   panels_step title "$PANELS_MAYBE_WAIT" "Return: the row before the opened server, again" -k Return || return 1
   now_title=$(check_title)
   if [ "$now_title" = "$opened_title" ]; then
      echo "   title unchanged: a server folder closed again"
   elif [ "$now_title" = "$start_title" ]; then
      echo "   title back to the start: the row was the server the check started in"
      # Space backtick (Discord's previous-server toggle) did not land on
      # the server the walk opened in T13's live run; Ctrl-o (back) does.
      panels_step title "$PANELS_WAIT" "Ctrl-o: back to the server the walk opened" -M ctrl -k o -m ctrl || return 1
      panels_moved "$now_title"
      if [ "$(check_title)" = "$opened_title" ]; then
         echo "   title back to the server the walk opened"
      else
         check_fail "'Ctrl-o' did not go back to the server the walk opened"
      fi
   else
      check_fail "'1 k Return' opened a row that is neither a folder nor the starting server"
   fi
}

# Puts Discord in a server just below a server folder, so the servers-pane
# steps start there and check_server_opens's walk reaches check_row_back's
# 'back to the start' path (task T14). From the row Discord remembers, 1 j
# rings the next row and Return opens it. A row whose Return leaves the title
# is a folder (Return opened it), so 1 Return closes it again, and when the
# next row's Return changes the title, that server is the one wanted. Up to
# twelve rows. Each server opened is one step back for check_folder_back's
# Ctrl-o. An account with no folder there is no failure: it says so, goes
# back to the starting channel and the steps run from there as before.
check_folder_setup() {
   folder_start=$(check_title)
   folder_after=0
   folder_rows=0
   while [ "$folder_rows" -lt 12 ]; do
      folder_rows=$((folder_rows + 1))
      folder_before=$(check_title)
      check_step "setup, 1 j: the ring on the next row in the servers pane" -k 1 -k j || return 1
      check_bare_return_pane servers
      panels_step title "$PANELS_MAYBE_WAIT" "setup, Return: that row opens" -k Return || return 1
      if [ "$folder_before" = "$(check_title)" ]; then
         echo "   title unchanged: a server folder (now open), or the list's end"
         check_step "setup, 1: the ring on that row again" -k 1 || return 1
         check_bare_return_pane servers
         check_step "setup, Return: the folder closes again" -k Return || return 1
         folder_after=1
      elif [ "$folder_after" -eq 1 ]; then
         echo "   title changed: Discord is in a server just below a server folder"
         panels_moved "$folder_before"
         return 0
      else
         echo "   title changed: a server, not below a folder"
         panels_moved "$folder_before"
      fi
   done
   echo "   no server folder in the first $folder_rows rows of the server list: the folder setup is skipped"
   check_folder_back
}

# Ctrl-o (back) until the window title is the one check_folder_setup started
# from, up to twenty times: the setup's servers, and the walk's after it, are
# each one step back. Fails when the title never comes back.
check_folder_back() {
   folder_backs=0
   while [ "$folder_start" != "$(check_title)" ] && [ "$folder_backs" -lt 20 ]; do
      folder_backs=$((folder_backs + 1))
      panels_step title "$PANELS_WAIT" "Ctrl-o: back toward the channel before the folder setup" -M ctrl -k o -m ctrl || return 1
   done
   if [ "$folder_start" = "$(check_title)" ]; then
      echo "   title back to the channel before the folder setup, after $folder_backs Ctrl-o"
   else
      check_fail "twenty Ctrl-o did not go back to the channel before the folder setup"
      return 1
   fi
}

# Whether Discord's settings show: 'open' when the top of their panel is on
# screen, else nothing: a border row in 38,38,38 centred in the window and
# over 700 px wide (the quick switcher's is 680), then 8 rows on end with that
# border at both its ends. In a window 1280 wide it goes from 42 to 1237, at
# y 66, on Discord 2.0.100825 and 2.0.101652 alike (task B177).
check_settings_open() {
   grim -t ppm -g "0,20 ${CHECK_W}x120" - 2>/dev/null | tail -c $((CHECK_W * 120 * 3)) \
      | od -An -v -tu1 -w3 | awk -v w="$CHECK_W" '
      function run_ends(  off) {
         off = x - run + x - w
         if (run > 700 && off >= -2 && off <= 2) { edge = 1; new_l = x - run; new_r = x - 1 }
         run = 0
      }
      function row_ends() {
         run_ends()
         if (edge) { top = 1; rows = 0; l = new_l; r = new_r }
         else if (top && at_l && at_r) { if (++rows == 8) open = "open" }
         else top = 0
         edge = at_l = at_r = x = 0
      }
      BEGIN { x = 0 }
      {
         if ($1 == 38 && $2 == 38 && $3 == 38) {
            run++
            if (top && x == l) at_l = 1
            if (top && x == r) at_r = 1
         } else if (run) run_ends()
         if (++x == w) row_ends()
      }
      # A failed or short capture must not read as closed settings.
      END { if (NR < w * 120) print "an unreadable screen"; else print open }'
}

# Space comma opens Discord's settings and Escape closes them. They show the
# account's email and phone, so their screenshots are deleted as soon as each
# step ends, and the check ends here when they stay open: the later steps
# would picture them too (task B160). Open is told by their panel's frame, not
# by how much of the channel list changed: both have the same fill, so only
# their text differs, and over a short channel list that was too little (task
# B177). Closed means no frame, and the channel list as it was before.
# Settings that did not open end the check too, as they may open late.
check_settings_steps() {
   check_open_side "$CHECK_DIR/settings-before.png" || true
   check_private_step "Space comma: Discord settings open" -k space -k comma
   settings_opened=$(check_settings_open)
   check_private_step "Escape closes Discord settings" -k Escape
   if [ "$settings_opened" != open ]; then
      check_fail "Discord settings did not show after Space comma (saw '${settings_opened:-nothing}')"
      check_settings_end
   fi
   settings_left=$(check_settings_open)
   if [ -n "$settings_left" ]; then
      check_fail "Discord settings are still open after Escape, or that cannot be told: $settings_left"
      check_settings_end
   fi
   check_open_side "$CHECK_DIR/settings-after.png" || true
   settings_covered=$(check_open_differs "$CHECK_DIR/settings-before.png" "$CHECK_DIR/settings-after.png")
   case "$settings_covered" in
      no) echo "   settings closed: the channel list shows again" ;;
      yes) check_fail "Discord settings are still open after Escape (the channel list does not show as before)" ;;
      *) check_fail "cannot tell whether Discord settings closed: no pictures of the channel list to compare (grim, magick)" ;;
   esac
   [ "$settings_covered" = no ] || check_settings_end
   check_private_drop
}

# Ends the check where settings may be open or still open.
check_settings_end() {
   echo "   the check ends here, so no later screenshot shows the account's email and phone" >&2
   exit 1
}

# The screenshots in SHOT_DIR that may show private account details, by name
# without .png, a space between them (a name has none).
CHECK_PRIVATE_SHOTS=""

# Deletes them, and the settings steps' pictures of the channel list's place.
# vimcord_check_cleanup calls it too, for a check that ended in between.
check_private_drop() {
   for private_name in $CHECK_PRIVATE_SHOTS; do
      rm -f "$SHOT_DIR/$private_name.png"
   done
   CHECK_PRIVATE_SHOTS=""
   rm -f "$CHECK_DIR/settings-before.png" "$CHECK_DIR/settings-after.png"
}

# panels_main_changes for a step whose screen shows private account details:
# deletes the step's screenshot whether it passed or not, then exits when the
# keys could not be sent or Discord is gone, as the other steps do. The
# screenshot is noted before it is taken, for check_private_drop.
check_private_step() {
   private_name=$(printf '%02d-%s' "$((SHOT_N + 1))" "$1" | tr -c 'A-Za-z0-9-' '_')
   CHECK_PRIVATE_SHOTS="$CHECK_PRIVATE_SHOTS $private_name"
   panels_main_changes "$@"
   private_status=$?
   rm -f "$SHOT_DIR/$private_name.png"
   [ "$private_status" -eq 0 ] || exit 1
}
