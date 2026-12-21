# shellcheck shell=sh
# vimcord-check's steps for vimcord's ? keys page. Sourced by
# vimcord-check.sh.

# A checksum of the window's bottom right above the status bar, where the
# which-key box shows. It lies right of check_main's area, over the member
# list when that is open, whose ticking timers can only make a step pass.
check_corner() {
   grim -g "$((CHECK_W - 300)),$((CHECK_H - 300)) 300x280" - 2>/dev/null | cksum | cut -d ' ' -f 1
}

# A checksum of a patch above the status bar about 1000 px left of the
# window's right edge: no which-key box reaches it, as each is one narrow
# column docked right.
check_far_left() {
   grim -g "$((CHECK_W - 1100)),$((CHECK_H - 200)) 100x150" - 2>/dev/null | cksum | cut -d ' ' -f 1
}

# The which-key box's height in px, measured down a column of its right
# padding 15 px in from the screen's right edge (the box's right border is
# at about 11 px in: 8 px of margin and sway's border), which shows only the box's background from its top border to its
# bottom one: from a row ~60 px above the window's bottom, walks up and down
# while the pixel keeps that row's colour (task B103). Prints nothing when no
# box shows there.
check_box_height() {
   grim -t ppm -g "$((CHECK_W - 15)),0 1x$CHECK_H" - 2>/dev/null | tail -c $((CHECK_H * 3)) \
      | od -An -v -tu1 -w3 | awk -v mid="$((CHECK_H - 60))" '
      { px[NR - 1] = $1 " " $2 " " $3 }
      END {
         if (!(mid in px)) exit
         top = mid
         while (top > 0 && px[top - 1] == px[mid]) top--
         bottom = mid
         while ((bottom + 1) in px && px[bottom + 1] == px[mid]) bottom++
         # Under ~100 px is no box: a strip of Discord in one colour. The
         # two border rows, at top - 1 and bottom + 1, count too.
         if (bottom - top > 100) print bottom - top + 3
      }'
}

# The tallest which-key box Discord's window fits, in px, as fit_lines in
# crates/runtime-desktop/src/which_key.rs works it out: 80% of the window, or
# all of it less the 20 px status bar, 8 px under it and the 176 px it leaves
# at the top (task B113), less the frame's 26 px, in whole 20 px lines, then
# the frame again. The window is sway's focused one, some 30 px shorter than
# the output under sway's title bar and border (at 1024x700: 670 px, a box
# of 466 px, not 486).
check_box_tallest() {
   win_h=$(swaymsg -t get_tree 2>/dev/null \
      | jq -r '[.. | objects | select(.focused? == true) | .window_rect.height // empty][0] // empty')
   # The output's height would be ~30 px too tall: print nothing instead.
   case "$win_h" in
      '' | *[!0-9]*) return 0 ;;
   esac
   room=$((win_h * 8 / 10))
   [ $((win_h - 204)) -lt "$room" ] && room=$((win_h - 204))
   echo $(((room - 26) / 20 * 20 + 26))
}

# A patch of the message list left of every which-key box (task B103): the
# widest box is about 416 px and sits 8 px in from the window's right edge,
# so the patch ends 440 px in from it, and at CHECK_LIST's right edge (900)
# on wider windows. At 1024 wide, CHECK_LIST's 340..900 reaches under the
# Space box, which then changes it as it hides.
check_list_left_of_box() {
   right=$((CHECK_W - 440))
   [ "$right" -gt 900 ] && right=900
   echo "340,90 $((right - 340))x480"
}

check_corner_changes() {
   what="$1"
   shift
   before=$(check_corner)
   check_step "$what" "$@" || return 1
   if [ "$before" = "$(check_corner)" ]; then
      check_fail "'$what' left the window's bottom right as it was"
   else
      echo "   bottom right changed"
   fi
}

check_keys_page_steps() {
   # Space waits for the next key, and the which-key box at the bottom right
   # lists them; Escape drops Space and hides the box.
   before_box=$(check_corner)
   check_corner_changes "Space: the which-key box shows" -k space || exit 1
   check_corner_changes "Escape hides the which-key box" -k Escape || exit 1
   if [ "$before_box" = "$(check_corner)" ]; then
      echo "   bottom right as before Space"
   else
      # The member list's timers or a new message can change it meanwhile.
      echo "   bottom right not as before Space (the member list may have ticked)"
   fi
   # Down drops Space too and hides the box: vimcord holds Enter, Tab and
   # the arrows while a prefix waits, so Discord never scrolls the list.
   # g has a box of its own, titled g +go (task F33: its screenshot goes
   # beside Space's and ?'s).
   check_corner_changes "g: the which-key box after g shows" -k g || exit 1
   check_corner_changes "Escape hides the g box" -k Escape || exit 1
   # z has its own box too, titled z +align (task F36a: one narrow column in
   # the bottom right corner, like every panel).
   check_corner_changes "z: the which-key box after z shows" -k z || exit 1
   check_corner_changes "Escape hides the z box" -k Escape || exit 1
   # ], [ and y have boxes of their own too, each one column in the bottom
   # right corner (task T33: F36a never opened them live). ] and [ list
   # different keys (next / previous), so their boxes differ.
   check_corner_changes "]: the which-key box after ] shows" -k bracketright || exit 1
   next_box=$(check_corner)
   check_corner_changes "Escape hides the ] box" -k Escape || exit 1
   check_corner_changes "[: the which-key box after [ shows" -k bracketleft || exit 1
   if [ "$next_box" = "$(check_corner)" ]; then
      check_fail "the [ box looks the same as the ] box"
   fi
   check_corner_changes "Escape hides the [ box" -k Escape || exit 1
   check_corner_changes "y: the which-key box after y shows" -k y || exit 1
   check_corner_changes "Escape hides the y box" -k Escape || exit 1
   # Backspace takes back the last key typed, as the box's <bs> back says:
   # Space v, then back to Space's box, then nothing waits. v alone sends
   # nothing (mute and deafen need m or d after it).
   check_corner_changes "Space v: the which-key box after Space v shows" -k space -k v || exit 1
   space_v=$(check_corner)
   check_corner_changes "Backspace: back to the Space box" -k BackSpace || exit 1
   check_corner_changes "Backspace again hides the box" -k BackSpace || exit 1
   if [ "$space_v" = "$(check_corner)" ]; then
      check_fail "the second Backspace left the Space v box on screen"
   fi
   check_corner_changes "Space again: the which-key box shows" -k space || exit 1
   # The list is watched left of the box, so the box hiding cannot count as
   # the list moving (task B103: at 1024 wide the Space box covers part of
   # CHECK_LIST). check_list and check_list_still read CHECK_LIST.
   whole_list=$CHECK_LIST
   CHECK_LIST=$(check_list_left_of_box)
   list=$(check_list)
   check_corner_changes "Down hides the which-key box" -k Down || exit 1
   if [ "$list" = "$(check_list)" ]; then
      echo "   message list did not move"
   elif check_list_still "after Down"; then
      check_fail "Down with Space waiting reached Discord: the message list moved"
   else
      echo "   message list animates by itself: cannot tell whether Down moved it"
   fi
   CHECK_LIST=$whole_list
   # ? opens the which-key box with every binding, titled NORMAL, at the
   # bottom right. vimcord holds Escape while it is open and closes it
   # itself: after the steps before these, Discord took a passed-on Escape
   # for something else (task B17).
   far_left=$(check_far_left)
   check_corner_changes "?: the which-key box with every binding shows" \
      -M shift -k slash -m shift || exit 1
   check_all_keys_box_shown "?" || exit 1
   # Every binding is one narrow column docked right (task F36a), so the box
   # stays clear of the window ~1000 px from its right edge.
   if [ "$far_left" = "$(check_far_left)" ]; then
      echo "   the box stays clear of ~1000 px from the right edge (one column)"
   else
      check_fail "'?' changed the window ~1000 px from its right edge: the box is wider than one column"
   fi
   # A prefix typed while the box is open adds no prefix box beside it: a
   # second part would be drawn in the same right-anchored box and move its
   # columns. g g then finishes it (the oldest message), the box still open.
   # A patch inside the box only, so the member list's timers cannot change it.
   before=$(grim -g "$((CHECK_W - 250)),$((CHECK_H - 200)) 200x150" - 2>/dev/null | cksum)
   check_step "g with the ? box open: no prefix box beside it" -k g || exit 1
   if [ "$before" = "$(grim -g "$((CHECK_W - 250)),$((CHECK_H - 200)) 200x150" - 2>/dev/null | cksum)" ]; then
      echo "   bottom right as it was"
   else
      check_fail "g with the ? box open changed the window's bottom right"
   fi
   check_step "g again: the oldest message, the ? box stays" -k g || exit 1
   # The column is taller than the box shows (task F43): Ctrl-d scrolls it
   # half the view down, to the later bindings, and Ctrl-u back to its top,
   # so the patch inside the box changes and then comes back as it was. On
   # a window tall enough for the whole column (1600x1000: no '↓ more' in
   # the border) the box is shorter than the tallest it may be, and Ctrl-d
   # rightly changes nothing (task B103).
   box_px=$(check_box_height)
   tallest_px=$(check_box_tallest)
   if [ -z "$box_px" ]; then
      check_fail "no ? box found at the window's bottom right to measure"
      box_scrolls=yes
   elif [ -z "$tallest_px" ]; then
      echo "   the ? box is ${box_px} px tall; sway gave no window height to tell whether its column scrolls"
      box_scrolls=unknown
   elif [ "$box_px" -ge $((tallest_px - 10)) ]; then
      echo "   the ? box is ${box_px} px tall, the tallest this window fits (${tallest_px} px): its column scrolls"
      box_scrolls=yes
   else
      echo "   the ? box is ${box_px} px tall, under the ${tallest_px} px this window fits: its column fits whole"
      box_scrolls=no
   fi
   box_top=$(grim -g "$((CHECK_W - 250)),$((CHECK_H - 200)) 200x150" - 2>/dev/null | cksum)
   check_step "Ctrl-d scrolls the ? box down" -M ctrl -k d -m ctrl || exit 1
   if [ "$box_top" = "$(grim -g "$((CHECK_W - 250)),$((CHECK_H - 200)) 200x150" - 2>/dev/null | cksum)" ]; then
      if [ "$box_scrolls" = yes ]; then
         check_fail "Ctrl-d left the ? box as it was: it did not scroll"
      else
         echo "   the box as it was: nothing to scroll to"
      fi
   elif [ "$box_scrolls" = no ]; then
      check_fail "Ctrl-d changed the ? box, whose column fits whole"
   else
      echo "   the box shows other lines"
   fi
   check_step "Ctrl-u scrolls the ? box back up" -M ctrl -k u -m ctrl || exit 1
   if [ "$box_top" = "$(grim -g "$((CHECK_W - 250)),$((CHECK_H - 200)) 200x150" - 2>/dev/null | cksum)" ]; then
      echo "   the box is back at its first lines"
   else
      check_fail "Ctrl-u did not bring the ? box back to its first lines"
   fi
   check_corner_changes "Escape hides the box ? opened" -k Escape || exit 1
   # Again, so letting go of Escape and holding it once more both work, and
   # ? a second time closes the box too.
   check_corner_changes "? again: the box shows" -M shift -k slash -m shift || exit 1
   check_all_keys_box_shown "? again" || exit 1
   check_corner_changes "? once more hides the box" -M shift -k slash -m shift || exit 1
}

# Fails when vimcord fell back to the keys page for ?, which it does only
# where the host refused the which-key box (it says so in the log).
check_all_keys_box_shown() {
   if grep -n 'no which-key box for ?' "$LOG" >/dev/null 2>&1; then
      check_fail "'$1' opened the keys page: the host refused the which-key box"
      return 1
   fi
   echo "   the which-key box, not the keys page"
}

# a, and the Escape ladder (task T13): each Escape in NORMAL backs out one
# thing. a enters INSERT as i does (the mode block changes) and Escape comes
# back. Then 2 picks the channels pane and z waits there: the first Escape
# drops the waiting z only (the bar shows the channels pane again), the
# second goes back to the messages pane. A reply cannot wait in NORMAL here:
# r goes to INSERT with it, and the Escape that leaves INSERT goes on to
# Discord, which drops the reply (its 'Replying to' bar goes). The next rung,
# an Escape that marks the channel read, changes the account and is never
# sent: nothing after this sends Escape.
check_escape_ladder_steps() {
   normal_block=$(check_mode_block)
   check_bar_changes "a: INSERT" -k a || exit 1
   if [ "$(check_mode_block)" = "$normal_block" ]; then
      check_fail "'a' left the status bar's mode at NORMAL"
   fi
   check_bar_changes "Escape after a: NORMAL" -k Escape || exit 1
   check_mode_normal "$normal_block" "Escape after a" || exit 1
   # The bar's left part only: the toast g d may show reaches into its
   # right end for a while.
   normal_bar=$(check_bar_hints)
   check_bar_changes "2: the channels pane" -k 2 || exit 1
   channels_bar=$(check_bar_hints)
   before_z=$(check_bar)
   check_bar_changes "z in the channels pane: z waits" -k z || exit 1
   [ "$(check_bar)" = "$before_z" ] && check_list_focus_notes
   check_bar_changes "Escape: the waiting z dropped, still the channels pane" -k Escape || exit 1
   if [ "$(check_bar_hints)" = "$channels_bar" ]; then
      echo "   status bar as in the channels pane"
   else
      check_fail "the first Escape did not leave the channels pane with nothing waiting"
   fi
   check_bar_changes "Escape: back to the messages pane" -k Escape || exit 1
   check_bar_is "$normal_bar" "the second Escape" || exit 1
   # r needs a message box for its 'Replying to' bar: the areas before may
   # leave Discord in an announcement channel, whose Follow bar has none
   # (task B61). check_box_place moves to a place with one, as the box
   # area does.
   check_box_place || exit 1
   check_step "G then k: the cursor on a message, for r" -M shift -k g -m shift -s 300 -k k || exit 1
   before_reply=$(check_reply_bar)
   check_bar_changes "r: a reply waits, INSERT" -k r || exit 1
   reply_bar=$(check_reply_bar)
   if [ "$reply_bar" = "$before_reply" ]; then
      check_fail "'r' left the place above the message box as it was: no 'Replying to' bar"
   else
      echo "   the 'Replying to' bar shows"
   fi
   check_bar_changes "Escape: the reply dropped, NORMAL" -k Escape || exit 1
   check_mode_normal "$normal_block" "Escape after r" || exit 1
   if [ "$(check_reply_bar)" = "$reply_bar" ]; then
      check_fail "the 'Replying to' bar still shows after 'Escape': the reply still waits"
   else
      echo "   the 'Replying to' bar is gone"
   fi
   # The same without the ping, which only the bar's switch and the log show.
   check_step "G then k: the cursor on a message, for R" -M shift -k g -m shift -s 300 -k k || exit 1
   before_reply=$(check_reply_bar)
   check_bar_changes "R: a reply without a ping waits, INSERT" -M shift -k r -m shift || exit 1
   if [ "$(check_reply_bar)" = "$before_reply" ]; then
      check_fail "'R' left the place above the message box as it was: no 'Replying to' bar"
   elif ! grep -q 'reply: to message .* ping false, ran true' "$LOG"; then
      check_fail "'R' did not ask Discord for a reply without a ping"
   else
      echo "   the 'Replying to' bar shows, without a ping"
   fi
   check_bar_changes "Escape: the reply without a ping dropped, NORMAL" -k Escape || exit 1
   check_mode_normal "$normal_block" "Escape after R" || exit 1
}

# Prints vimcord's last log lines about the list panes' focus, for a z that
# did not wait in the channels pane (task B67: seen once in a DM, not
# reproduced since). They name keys and lists only, never a chat.
check_list_focus_notes() {
   notes=$(grep -E '\[vimcord\] (cannot focus the|not sending)' "$LOG" 2>/dev/null | tail -n 3)
   if [ -n "$notes" ]; then
      echo "   vimcord said:"
      printf '%s\n' "$notes" | sed 's/^/      /'
   else
      echo "   vimcord logged nothing about the list's focus"
   fi
}

# Not in the default areas: VIMCORD_CHECK_AREAS='dm look escape_ladder'
# starts the areas after it in a DM (task B67), where Ctrl+K Return mostly
# opens a server channel. Space ` goes to your DMs, then J until a DM is open.
check_dm_steps() {
   case "$(check_title)" in
      @*) return 0 ;;
   esac
   check_step "Space \`: to your DMs, to start in a DM" -k space -k grave -s 1500 || exit 1
   tries=0
   while [ "$tries" -lt 8 ]; do
      case "$(check_title)" in
         @*)
            echo "   in a DM"
            return 0
            ;;
      esac
      check_step "J: the next place, for a DM" -M shift -k j -m shift -s 1500 || exit 1
      tries=$((tries + 1))
   done
   check_fail "no DM open after Space \` and $tries J"
   exit 1
}

# A checksum of the words 'Replying to <name>' in the bar Discord shows
# right above the message box while a reply waits. Without a reply the
# messages show there, so only its change counts. The whole screen does not
# do: an animated avatar in a DM's profile panel changes it every frame.
check_reply_bar() {
   grim -g "400,704 300x24" - 2>/dev/null | cksum | cut -d ' ' -f 1
}

# Not in the default areas: VIMCORD_CHECK_AREAS=unread_box opens the next
# unread channel with ]u and the ? box there, for its screenshot beside
# Discord's 'new messages since ... / Mark As Read' bar (task B113: the bar
# hid the box's title). Look at the ? step's screenshot: the box's title and
# first line show below the bar. With no unread channel the title stays and
# the step only says so. Mark As Read is never clicked.
check_unread_box_steps() {
   unread_from=$(check_title)
   check_title_note "]u: the next unread channel" -k bracketright -k u || exit 1
   check_honeypot_title_moved "$unread_from" || true
   check_honeypot_leave
   check_corner_changes "?: the which-key box beside the new messages bar" \
      -M shift -k slash -m shift || exit 1
   check_all_keys_box_shown "?" || exit 1
   check_corner_changes "? again hides the box" -M shift -k slash -m shift || exit 1
}

# Not in the default areas: VIMCORD_CHECK_AREAS=unread_box_zoom runs the
# unread_box steps at Discord's 110% zoom (task T93: the band the box keeps
# clear of is set in rems, so it grows with the header and bar). Ctrl+=
# zooms in a step and Ctrl+- puts it back, even after a failed step. Look at
# the ? step's screenshot as for unread_box.
check_unread_box_zoom_steps() {
   check_step "Ctrl+=: Discord's zoom to 110%" -M ctrl -k equal -m ctrl || exit 1
   # In a subshell, so an exit there still reaches Ctrl+-; its failures
   # come back as its status.
   (
      check_unread_box_steps
      [ "${CHECK_FAILED:-0}" != 1 ]
   ) || CHECK_FAILED=1
   check_step "Ctrl+-: Discord's zoom back to 100%" -M ctrl -k minus -m ctrl || exit 1
}

# Runs swaymsg command $1 in the headless sway, waits for Discord to draw
# the new size and saves a screenshot named $2. Fails the check when sway
# refuses the command.
check_sway_size() {
   echo "-- $2"
   if ! swaymsg "$1" >/dev/null 2>&1; then
      check_fail "sway refused '$1'"
      return 1
   fi
   sleep 1.5
   check_snap "$2"
   check_alive "$2"
}

# A subshell's screenshots counted SHOT_N up in it only: sets SHOT_N to the
# highest number in SHOT_DIR, so the next screenshot goes on after them, not
# over them.
check_shot_n_after_subshell() {
   SHOT_N=$(ls "$SHOT_DIR" 2>/dev/null | awk -F- -v n="$SHOT_N" '$1 + 0 > n { n = $1 + 0 } END { print n }')
}

# The lines the which-key box shows, from its height in px (check_box_height):
# a 26 px frame around 20 px lines. Prints nothing when no box shows.
check_box_lines() {
   lines_px=$(check_box_height)
   [ -n "$lines_px" ] && echo $(((lines_px - 26) / 20))
}

# Not in the default areas: VIMCORD_CHECK_AREAS=which_key_resize (task T110:
# the ? box follows the window's size, F44). A gap at the top of the
# workspace makes Discord's window short, keeping its right and bottom edges
# where check_box_height looks; ? opens the box there. Then sway's
# fullscreen makes the window the whole output in one jump, Ctrl-u (the box
# is at its top already, so it scrolls nothing) is the key pressed after,
# and the box must show more lines than before. Escape closes it, and the
# fullscreen and the gap are undone even after a failed step. Look at the
# two ? steps' screenshots: the box is taller in the second.
check_which_key_resize_steps() {
   # 300 px at 800 high: a gap that scales with VIMCORD_CHECK_H leaves a
   # box over the 100 px check_box_height needs on shorter outputs too.
   resize_gap=$((CHECK_H * 3 / 8))
   check_sway_size "gaps top current set $resize_gap" "a $resize_gap px gap at the top: a short window" || exit 1
   # In a subshell, so an exit there still reaches the undoing below; its
   # failures come back as its status.
   (
      check_corner_changes "?: the which-key box in the short window" \
         -M shift -k slash -m shift || exit 1
      check_all_keys_box_shown "?" || exit 1
      short_lines=$(check_box_lines)
      short_fits=$(check_box_tallest)
      if [ -z "$short_lines" ]; then
         check_fail "no ? box found at the window's bottom right to measure"
         exit 1
      fi
      echo "   the box shows $short_lines lines (this window fits a box of ${short_fits:-?} px)"
      # In a subshell too, so the box ? opened is closed even after a
      # failed step here.
      (
         check_sway_size "fullscreen enable" "fullscreen: the window the whole output in one jump" || exit 1
         check_step "Ctrl-u: a key with the ? box open after the resize" -M ctrl -k u -m ctrl || exit 1
         tall_lines=$(check_box_lines)
         tall_fits=$(check_box_tallest)
         if [ -z "$tall_lines" ]; then
            check_fail "no ? box found at the window's bottom right after the resize"
         elif [ "$tall_lines" -gt "$short_lines" ]; then
            echo "   the box shows $tall_lines lines, more than $short_lines (this window fits a box of ${tall_fits:-?} px)"
         else
            check_fail "the ? box shows $tall_lines lines after the resize, not more than the $short_lines before"
         fi
         [ "${CHECK_FAILED:-0}" != 1 ]
      ) || CHECK_FAILED=1
      check_shot_n_after_subshell
      check_corner_changes "Escape hides the box ? opened" -k Escape || exit 1
      [ "${CHECK_FAILED:-0}" != 1 ]
   ) || CHECK_FAILED=1
   check_shot_n_after_subshell
   check_sway_size "fullscreen disable" "fullscreen off" || exit 1
   check_sway_size "gaps top current set 0" "the top gap gone: the window as before" || exit 1
}
