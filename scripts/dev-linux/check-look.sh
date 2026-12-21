# shellcheck shell=sh
# vimcord-check's steps for the TUI look: a frame around each of Discord's
# four panels with its number 1-4 in its border, the focused one lit. Sourced
# by vimcord-check.sh.

# A checksum of the strip the frames' labels lie in: under sway's 26 px title
# and Discord's 32 px one, 14 px tall, right of the server rail. Discord's
# ring and the status bar are outside it, and each pane key lights or unlights
# a label in it (the rail's own label is left of it, but going to or from
# pane 1 always changes another frame's).
check_look_shot() {
   grim -g "80,58 $((CHECK_W - 80))x14" - 2>/dev/null | cksum | cut -d ' ' -f 1
}

# Sends keys and fails when the frames' labels did not change: a pane key
# lights another frame.
check_look_changes() {
   what="$1"
   shift
   before=$(check_look_shot)
   check_step "$what" "$@" || return 1
   if [ "$before" = "$(check_look_shot)" ]; then
      check_fail "'$what' left the frames' labels as they were: no frame lit or unlit"
   else
      echo "   labels changed"
   fi
}

# Turns vimcord's TUI look setting on or off through the debug shell.
# Usage: check_look_set true|false
check_look_set() {
   tok=$(cat "$DATA/debug-shell-token" 2>/dev/null || true)
   curl -fsS -X POST -H "X-Sunbird-Token: $tok" -H 'Content-Type: application/json' \
      -d "{\"key\":\"tui\",\"value\":$1}" "http://127.0.0.1:4242/plugins/vimcord/setting" >/dev/null
}

# Saves vimcord setting <key> as <JSON value> through the debug shell.
# Usage: check_look_put colors '"tokyo-night"'
check_look_put() {
   # For the next check, should this one be killed hard (check-colors.sh).
   [ "$1" != colors ] || check_colors_note "$2"
   tok=$(cat "$DATA/debug-shell-token" 2>/dev/null || true)
   curl -fsS -X POST -H "X-Sunbird-Token: $tok" -H 'Content-Type: application/json' \
      -d "{\"key\":\"$1\",\"value\":$2}" "http://127.0.0.1:4242/plugins/vimcord/setting" >/dev/null
}

# Screen x of the messages' left gutter: inside the messages frame, left of
# the avatars (at 288), where no message content sits. The panes left of it
# keep their width, whatever the window's.
CHECK_LOOK_GUTTER_X=280

# The messages' background: the commonest "r g b" down two columns where no
# message content sits, so an image, an embed or a code block in the newest
# messages (they reach right of the window's middle) cannot outvote it: the
# left gutter, and 30 px left of a DM profile's edge, right of the widest
# image (550 px from x 344) and left of any side panel.
check_look_background() {
   {
      check_look_column "$CHECK_LOOK_GUTTER_X"
      check_look_column $(($(check_look_side_edge 322) - 30))
   } | sort | uniq -c | sort -rn | head -n 1 | sed 's/^ *[0-9]* *//; s/  */ /g'
}

# The messages' background of the sample Omarchy theme below, #123456.
CHECK_LOOK_OMARCHY_BG="18 52 86"

# A home folder for the check's Discord whose current Omarchy theme is a
# sample, so the Omarchy pick has a known background: every entry of $HOME
# is linked into it, and every entry of ~/.config but omarchy. Sets
# SUNBIRD_DISCORD_HOME, which launch hands Discord as HOME.
check_look_omarchy_home() {
   home="$CHECK_DIR/home"
   theme="$home/.config/omarchy/current/theme"
   mkdir -p "$theme"
   for entry in "$HOME"/.[!.]* "$HOME"/*; do
      name=${entry##*/}
      [ "$name" = .config ] && continue
      [ -e "$entry" ] && ln -s "$entry" "$home/$name"
   done
   for entry in "$HOME"/.config/.[!.]* "$HOME"/.config/*; do
      name=${entry##*/}
      [ "$name" = omarchy ] && continue
      [ -e "$entry" ] && ln -s "$entry" "$home/.config/$name"
   done
   printf '%s\n' 'background = "#123456"' 'foreground = "#d8dee9"' 'accent = "#88c0d0"' \
      >"$theme/colors.toml"
   SUNBIRD_DISCORD_HOME="$home"
   export SUNBIRD_DISCORD_HOME
}

# Takes check_look_omarchy_home's folder away: its links (never what they
# point at), the sample theme and the folders. Says so when Discord left a
# file of its own there.
check_look_omarchy_home_cleanup() {
   home="$CHECK_DIR/home"
   [ -d "$home" ] || return 0
   find "$home" -maxdepth 2 -type l -delete
   rm -f "$home/.config/omarchy/current/theme/colors.toml"
   rmdir "$home/.config/omarchy/current/theme" "$home/.config/omarchy/current" \
      "$home/.config/omarchy" "$home/.config" "$home" 2>/dev/null \
      || echo "Discord left files in $home; delete it by hand"
}

# The Colors pick list: the settings page lists the palettes, Tokyo Night,
# Catppuccin Mocha, Catppuccin Latte, Omarchy (the sample theme of
# check_look_omarchy_home) and system24 each draw the messages on their own background, and an older
# vimcord's "system24 colors" switch saved off moves over to Discord's colors.
check_look_palettes() {
   echo "-- Colors: the palettes"
   tok=$(cat "$DATA/debug-shell-token" 2>/dev/null || true)
   page=$(curl -fsS -H "X-Sunbird-Token: $tok" "http://127.0.0.1:4242/plugins" || true)
   for value in discord system24 omarchy tokyo-night catppuccin-mocha catppuccin-latte; do
      case "$page" in
         *"\"$value\""*) ;;
         *) check_fail "the Colors pick list has no $value" ;;
      esac
   done
   for pick in '"tokyo-night" 26 27 38' '"catppuccin-mocha" 30 30 46' \
      '"catppuccin-latte" 239 241 245' "\"omarchy\" $CHECK_LOOK_OMARCHY_BG" 'false' \
      '"system24" 20 20 20'; do
      # shellcheck disable=SC2086 # split into the value and the color
      set -- $pick
      saved=$1
      # CHECK_LOOK_UNDRAWN_FIRST_PICK=1 (T55) runs the re-save below on
      # purpose: the first pick saves system24 in place of Tokyo Night, as
      # B87's failure looked (system24's background kept), so only the
      # re-save of Tokyo Night can draw it.
      if [ "${CHECK_LOOK_UNDRAWN_FIRST_PICK:-}" = 1 ] && [ "$1" = '"tokyo-night"' ]; then
         echo "   Colors $1 held back on purpose: saving \"system24\" in its place"
         saved='"system24"'
      fi
      if ! check_look_put colors "$saved"; then
         check_fail "could not save Colors as $1"
         return 1
      fi
      sleep 1.5
      check_snap "Colors $saved"
      check_alive "Colors $saved" || return 1
      got=$(check_look_background)
      value=$1
      shift
      want="$*"
      # The first pick after Discord starts can take longer than the sleep
      # to draw, so a background not yet the wanted one is read again for a
      # few seconds.
      tries=0
      while [ -n "$want" ] && [ "$got" != "$want" ] && [ "$tries" -lt 10 ]; do
         sleep 0.5
         got=$(check_look_background)
         tries=$((tries + 1))
      done
      # The first pick after Discord starts can also not draw at all (B87:
      # Tokyo Night kept system24's background for the whole wait), so a
      # pick still not shown is saved once more and waited on again.
      if [ -n "$want" ] && [ "$got" != "$want" ]; then
         echo "   Colors $value not drawn yet ($got); saving it again"
         if ! check_look_put colors "$value"; then
            check_fail "could not save Colors as $value again"
            return 1
         fi
         tries=0
         while [ "$got" != "$want" ] && [ "$tries" -lt 13 ]; do
            sleep 0.5
            got=$(check_look_background)
            tries=$((tries + 1))
         done
      fi
      if [ -n "$want" ]; then
         if [ "$got" = "$want" ]; then
            echo "   messages background $got"
         else
            check_fail "Colors $pick: messages background $got, not $want"
         fi
      elif [ "$got" = "20 20 20" ] || [ "$got" = "26 27 38" ]; then
         check_fail "the old switch off kept a palette ($got), not Discord's colors"
      else
         echo "   the old switch off: Discord's colors ($got)"
      fi
   done
}

check_look_steps() {
   # Never press look's keys in a honeypot channel (task B110).
   check_honeypot_leave
   check_look_palettes
   check_snap "look: four labelled panels, the messages one lit"
   check_look_changes "1: the servers frame lights up" -k 1 || exit 1
   check_look_changes "2: the channels frame lights up" -k 2 || exit 1
   check_look_changes "3: the messages frame lights up" -k 3 || exit 1
   check_look_changes "4: the members frame lights up" -k 4 || exit 1
   check_look_changes "Escape: back to the messages frame" -k Escape || exit 1
   before=$(check_look_shot)
   echo "-- the TUI look setting off: Discord's own layout"
   if ! check_look_set false; then
      check_fail "could not turn the TUI look setting off"
      exit 1
   fi
   sleep 1.5
   check_snap "look off: Discord's own layout"
   check_alive "the TUI look setting off" || exit 1
   if [ "$before" = "$(check_look_shot)" ]; then
      check_fail "turning the TUI look off left the frames' labels on screen"
   else
      echo "   labels changed"
   fi
   echo "-- the TUI look setting on again"
   if ! check_look_set true; then
      check_fail "could not turn the TUI look setting back on"
      exit 1
   fi
   sleep 1.5
   check_snap "look on again"
   check_alive "the TUI look setting on again" || exit 1
   if [ "$before" != "$(check_look_shot)" ]; then
      check_fail "the frames' labels are not back as before the TUI look went off"
   else
      echo "   labels as before"
   fi
   check_look_walks
}

# The steps of look that open other places: the side panels in a DM and a
# server channel, then the Friends page. Last in look: walking back to the
# DM can leave its message box focused, where the keys of the steps above
# would type.
check_look_walks() {
   check_look_side_panels
   check_look_friends
   # Ctrl-o may not get back where look started, and the next step presses
   # its keys where this one leaves Discord: never in a honeypot (task B110).
   check_honeypot_leave
}

# The left edge, in screen x, of a side panel that many px wide at the
# window's right, inside sway's 2 px border: the member list is 264 px and
# its 1 px border, a DM's profile 322 px, whatever the window's width, at
# 100% zoom. CHECK_LOOK_ZOOM (percent, default 100) scales the width, as
# Discord's zoom does.
check_look_side_edge() {
   echo $((CHECK_W - 2 - $1 * ${CHECK_LOOK_ZOOM:-100} / 100))
}

# The colors down screen column x, below the channel header and above the
# message box, one "r g b" line per pixel.
check_look_column() {
   rows=$((CHECK_H - 260))
   grim -t ppm -g "$1,140 1x$rows" - 2>/dev/null | tail -c $((rows * 3)) | od -An -v -tu1 -w3
}

# Says "line" when a border runs down screen column x: one color all the way
# down, not the messages' background 3 px left of the side panel's edge.
# Usage: check_look_line <x> <the panel's edge>
check_look_line() {
   colors=$(check_look_column "$1" | sort -u)
   background=$(check_look_column $(($2 - 4)) | sort | uniq -c | sort -rn | head -n 1 | sed 's/^ *[0-9]* //')
   if [ "$(printf '%s\n' "$colors" | wc -l)" -eq 1 ] && [ "$colors" != "$background" ]; then
      echo line
   else
      echo none
   fi
}

# How far each frame keeps in from its pane's edges (pane_frames.rs GAP),
# and how thick its border is (BORDER).
CHECK_LOOK_GAP=4
CHECK_LOOK_BORDER=2

# Says "shown" when borders run down both columns at a side panel's left
# edge (that many px wide): the messages frame's right border a gap left of
# it, and the members frame's left border a gap right of it. Says "hidden"
# when neither has one, as the messages area runs on there, and "partly"
# otherwise.
# Usage: check_look_side_state <the panel's width>
check_look_side_state() {
   edge=$(check_look_side_edge "$1")
   messages=$((edge - CHECK_LOOK_GAP - CHECK_LOOK_BORDER))
   members=$((edge + CHECK_LOOK_GAP))
   messages_line=$(check_look_line "$messages" "$edge")
   members_line=$(check_look_line "$members" "$edge")
   # Away from 100% zoom a panel's width is not a whole number of px, and
   # GPUI rounds each frame's edge on its own: a border can sit 1 px right
   # (a DM's profile at 110%: 354.2 px, its frame's border at 929, not 928).
   if [ "${CHECK_LOOK_ZOOM:-100}" != 100 ]; then
      [ "$messages_line" = line ] || messages_line=$(check_look_line $((messages + 1)) "$edge")
      [ "$members_line" = line ] || members_line=$(check_look_line $((members + 1)) "$edge")
   fi
   case "$messages_line $members_line" in
      "line line") echo shown ;;
      "none none") echo hidden ;;
      *) echo partly ;;
   esac
}

# check_look_side_state once Space m has had its effect: while the state is
# still the one before it, or "partly", it reads again every half second for
# up to 6 s more, as a DM's profile can draw late (it loads the person's
# profile) or be caught mid-draw. Says on stderr how long it took when it
# read again, so a slow panel shows in the log.
# Usage: check_look_side_state_after <the panel's width> <the state before>
check_look_side_state_after() {
   state=$(check_look_side_state "$1")
   reads=0
   while [ "$reads" -lt 12 ] && { [ "$state" = "$2" ] || [ "$state" = partly ]; }; do
      sleep 0.5
      state=$(check_look_side_state "$1")
      reads=$((reads + 1))
   done
   if [ "$reads" -gt 0 ]; then
      echo "   members frame: $state after $reads more reads, half a second apart" >&2
   fi
   echo "$state"
}

# Space m shows or hides the side panel: the member list in a server
# channel, the profile in a DM. Of the two states, one must have the frames'
# border on the panel's left edge, and the other none there: so the members
# frame is gone with the panel and the messages frame reaches the window's
# right. Space m is sent twice, so the panel is left as it was.
# Usage: check_look_side <what the panel is> <its width>
check_look_side() {
   echo "-- the members frame before Space m ($1)"
   first=$(check_look_side_state "$2")
   check_snap "members frame on the $1: $first"
   check_step "Space m: the $1 shows or hides" -k space -k m || return 1
   second=$(check_look_side_state_after "$2" "$first")
   check_snap "members frame on the $1 after Space m: $second"
   check_step "Space m: the $1 back as it was" -k space -k m || return 1
   if [ "$second" != "$first" ]; then
      check_look_side_state_after "$2" "$second" >/dev/null
   fi
   echo "   members frame: $first, then $second after Space m"
   case "$first $second" in
      "shown hidden"|"hidden shown")
         echo "   the members frame follows the $1"
         ;;
      *)
         check_fail "the members frame did not follow the $1 ($first, then $second); shown means a border at x $(($(check_look_side_edge "$2") - CHECK_LOOK_GAP - CHECK_LOOK_BORDER))"
         ;;
   esac
}

# check_step for a key that opens another place, then waits up to 5 s for
# the window title to change: under load it changes late (task B118), and
# read before then it names the place before, so the next look at it (a DM?
# a server channel? a honeypot?) would be of the wrong place. A title that
# never changes is no failure here: the callers read it as they did.
check_look_move() {
   look_from=$(check_title)
   check_step "$@" || return 1
   check_honeypot_title_moved "$look_from" || true
}

# check_look_side for a DM's profile: when the check is not in a DM, Space `
# goes to your DMs and J on until a DM is open (J walks Friends, Message
# Requests, Nitro, Shop and Quests first), and Space ` goes back to the
# server after.
check_look_dm_profile() {
   case "$(check_title)" in
      @*)
         check_look_side "DM profile" 322
         return
         ;;
   esac
   check_look_move "Space \`: to your DMs, for a DM's profile" -k space -k grave -s 1500 || return 1
   tries=0
   while [ "$tries" -lt 8 ]; do
      case "$(check_title)" in
         @*) break ;;
      esac
      check_look_move "J: the next place, for a DM" -M shift -k j -m shift -s 1500 || return 1
      tries=$((tries + 1))
   done
   case "$(check_title)" in
      @*) check_look_side "DM profile" 322 ;;
      *) check_fail "no DM open after Space \` and $tries J, for a DM's profile" ;;
   esac
   # The server channel it goes back to can be a honeypot (task B110):
   # check_look_side_panels looks, and moves on with g t before its Space m.
   check_look_move "Space \`: back to the server" -k space -k grave -s 1500 || return 1
}

# How many K check_look_friends sends at most: Space ` can land far down a
# long DM list, and Friends is the first of the DMs' places.
CHECK_LOOK_FRIENDS_K=80

# A screenshot of the Friends page, whose header row must sit inside the
# messages frame: Space ` goes to your DMs when the check is not there, K
# walks back up the DMs' places to Friends (until the title is Friends, or
# stops changing as the top is reached, or CHECK_LOOK_FRIENDS_K), and Ctrl-o
# goes back to where the check was. Only shot, not checked: says so when no
# Friends page came up.
check_look_friends() {
   start=$(check_title)
   went=0
   case "$start" in
      @*|Friends*) ;;
      *)
         check_look_move "Space \`: to your DMs, for the Friends page" -k space -k grave -s 1500 || return 1
         went=1
         ;;
   esac
   ks=0
   title=$(check_title)
   while [ "$ks" -lt "$CHECK_LOOK_FRIENDS_K" ]; do
      case "$title" in
         Friends*) break ;;
      esac
      if ! check_keys -M shift -k k -m shift -s 700; then
         check_fail "wtype could not send K, for the Friends page"
         return 1
      fi
      ks=$((ks + 1))
      went=$((went + 1))
      before=$title
      title=$(check_title)
      if [ "$title" = "$before" ]; then
         # A slow place: up to 5 s more before calling it the top (under
         # load the title changes late, task B118).
         check_honeypot_title_moved "$before" || true
         title=$(check_title)
         if [ "$title" = "$before" ]; then
            went=$((went - 1))
            break
         fi
      fi
   done
   check_alive "K up the DMs' places, for the Friends page" || return 1
   echo "   $ks K up the DMs' places"
   case "$title" in
      Friends*) check_snap "look: the Friends page inside its frame" ;;
      *) echo "   no Friends page after $ks K (the title stopped changing or the cap): its look is not shot" ;;
   esac
   # Back with Ctrl-o, not J: J into a DM can leave its message box focused.
   # Quietly, a step per key, as the walk up can be long.
   echo "-- Ctrl-o: back to where the check was"
   back=0
   while [ "$back" -lt "$went" ] && [ "$(check_title)" != "$start" ]; do
      back_from=$(check_title)
      if ! check_keys -M ctrl -k o -m ctrl -s 700; then
         check_fail "wtype could not send Ctrl-o, back to where the check was"
         return 1
      fi
      back=$((back + 1))
      # Under load the title changes late (task B118): read before it did,
      # the loop's test and check_look_walks' honeypot look would read the
      # place before.
      check_honeypot_title_moved "$back_from" || true
   done
   sleep 1
   check_snap "Ctrl-o: back to where the check was"
   check_alive "Ctrl-o: back to where the check was" || return 1
   if [ "$(check_title)" != "$start" ]; then
      echo "   not back where the check was after $back Ctrl-o"
   fi
}

# Whether the window title names a server channel ("#name | server -
# Discord"). " | " alone does not say so: a DM's title ("@name - Discord")
# or a group DM's (no "@") can hold it in the name (task B157).
check_look_in_server() {
   case "$(check_title)" in
      "#"*" | "*" - Discord") return 0 ;;
   esac
   return 1
}

# check_look_dm_profile, then check_look_side for the member list in a
# server channel: g t goes to the next server until one is open, and g T as
# many times goes back after. A server channel that is a honeypot (task
# B110) is moved on from with g t too: Space m is never pressed there.
check_look_side_panels() {
   check_look_dm_profile || return 1
   went=0
   honeypot=0
   check_honeypot_moved && honeypot=1
   while [ "$went" -lt 4 ]; do
      check_look_in_server && [ "$honeypot" -eq 0 ] && break
      check_look_move "g t: the next server, for a member list" -k g -k t || return 1
      went=$((went + 1))
      honeypot=0
      check_honeypot_moved && honeypot=1
   done
   if ! check_look_in_server; then
      check_fail "no server channel to show the member list in after $went g t"
   elif [ "$honeypot" -eq 0 ]; then
      check_look_side "member list" 265
   else
      check_fail "no server channel to show the member list in after $went g t, but honeypots"
   fi
   while [ "$went" -gt 0 ]; do
      check_look_move "g T: back where the check was" -k g -M shift -k t -m shift || return 1
      went=$((went - 1))
      # Only moves follow (g T, Space `, K, Ctrl-o); check_look_walks
      # leaves a honeypot before the keys after it.
      check_honeypot_moved || true
   done
}

# The look_zoom area, only when named (VIMCORD_CHECK_AREAS=look_zoom): the
# frames at Discord's 110% zoom. Ctrl+= zooms in a step (the frames' labels
# must move, as the title bar grows from 32 to 35 px), then the side panel
# steps run with the panels' widths scaled by 1.1 (the members frame must
# follow the DM profile and the member list at their zoomed edges), and the
# Friends page is shot inside its frame. Ctrl+- puts the zoom back a step
# (this build has no Ctrl+0), even after a failed step, and the labels must
# be back as before.
check_look_zoom_steps() {
   # Never press its keys in a honeypot channel (task B110).
   check_honeypot_leave
   # Not "before": the steps below set that one.
   unzoomed=$(check_look_shot)
   check_snap "look zoom: before, at 100%"
   check_look_changes "Ctrl+=: Discord's zoom to 110%" -M ctrl -k equal -m ctrl || exit 1
   CHECK_LOOK_ZOOM=110
   check_look_walks
   CHECK_LOOK_ZOOM=100
   check_step "Ctrl+-: Discord's zoom back to 100%" -M ctrl -k minus -m ctrl || exit 1
   if [ "$unzoomed" != "$(check_look_shot)" ]; then
      check_fail "the frames' labels are not back as before Ctrl+= after Ctrl+-"
   else
      echo "   labels as before"
   fi
}
