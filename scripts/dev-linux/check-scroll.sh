# shellcheck shell=sh
# vimcord-check's steps for scrolling the message list, and the frame checks
# only they use. Sourced by vimcord-check.sh.

# The message list's middle, clear of the sidebars, the header and the
# message box with its blinking cursor.
CHECK_LIST="340,90 560x480"

# A checksum of the message list's middle now.
check_list() {
   grim -g "$CHECK_LIST" - 2>/dev/null | cksum | cut -d ' ' -f 1
}

# A page glide takes about 450 ms, some 17 grabs at grim's pace; a jump
# changes the list once, plus up to 4 frames while an image fades in.
CHECK_MOST_CHANGES=8

# How long the list must hold still before a page key is sent, and the most
# to wait for that, in ms (task T12).
CHECK_SETTLE_MS=600
CHECK_SETTLE_MOST_MS=4000

# Waits until the list has held still for CHECK_SETTLE_MS, at most
# CHECK_SETTLE_MOST_MS (task T12). A page key sent while Discord still draws
# what the last one brought in (older messages, images fading in) can be
# handled after the 1.2 s check_list_frames watches: in T10's run 'u after
# G' changed the list 4 times and 'd after u' then saw no change at all.
# A list that never holds still (a GIF) is left to the checks after.
check_list_settle() {
   l_start=$(date +%s%N)
   l_last=$(check_list)
   l_since=$l_start
   while :; do
      l_now=$(date +%s%N)
      if [ $(((l_now - l_since) / 1000000)) -ge "$CHECK_SETTLE_MS" ]; then
         if [ "$l_since" != "$l_start" ]; then
            echo "   waited for the list to settle: it last changed $(((l_since - l_start) / 1000000)) ms in"
         fi
         return 0
      fi
      if [ $(((l_now - l_start) / 1000000)) -ge "$CHECK_SETTLE_MOST_MS" ]; then
         echo "   the list still changes after $CHECK_SETTLE_MOST_MS ms; going on"
         return 0
      fi
      sleep 0.05
      l_sum=$(check_list)
      if [ "$l_sum" != "$l_last" ]; then
         l_last=$l_sum
         l_since=$(date +%s%N)
      fi
   done
}

# Sends the keys, then takes the list's checksum as fast as grim allows for
# about a second, keeping the frames as jump-<what>-N.png. Sets CHANGES to
# how often it changed: 0 when the list did not move.
check_list_frames() {
   what="$1"
   shift
   tag=$(printf '%s' "$what" | tr -c 'A-Za-z0-9' '_')
   rm -f "$SHOT_DIR/jump-$tag"-*.png
   before=$(check_list)
   CHANGES=0
   # With no keys it only watches, for check_list_still.
   if [ "$#" -gt 0 ] && ! check_keys "$@"; then
      check_fail "wtype could not send '$what'"
      return 1
   fi
   frames=""
   n=0
   end=$(($(date +%s%N) + 1200000000))
   while [ "$(date +%s%N)" -lt "$end" ]; do
      frame="$SHOT_DIR/jump-$tag-$(printf %03d "$((n + 1))").png"
      # A failed grab is skipped, not counted as a frame.
      grim -g "$CHECK_LIST" "$frame" 2>/dev/null || continue
      n=$((n + 1))
      frames="$frames $(cksum <"$frame" | cut -d ' ' -f 1)"
   done
   last=$before
   at=""
   i=0
   for frame in $frames; do
      i=$((i + 1))
      if [ "$frame" != "$last" ]; then
         CHANGES=$((CHANGES + 1))
         at="$at $i"
         last=$frame
      fi
   done
   echo "   $n frames, $CHANGES changes${at:+ (at frames$at)}"
}

# Says whether a page scroll jumped or glided, and fails when it did not
# move the list. The first frames after a jump already show the list a page
# on; a glide passes through frames between, each a change. vimcord holds
# the no-page-glide tweak, so a glide fails; its frames stay in SHOT_DIR.
check_list_jumps() {
   what="$1"
   shift
   echo "-- $what"
   check_list_settle
   check_list_frames "$what" "$@" || return 1
   # The list before this page key, for the next one's failure message.
   paged_from=$before
   check_snap "$what"
   tag=$(printf '%s' "$what" | tr -c 'A-Za-z0-9' '_')
   if [ "$CHANGES" -eq 0 ]; then
      # Look once more, to tell a key handled late from one that did nothing
      # (the list already at that end, or the key lost).
      check_list_settle
      if [ "$(check_list)" != "$before" ]; then
         check_fail "'$what' moved the messages only after the 1.2 s watch: Discord handled the key late"
      elif [ -n "${CHECK_PAGED_FROM:-}" ] && [ "$before" = "$CHECK_PAGED_FROM" ]; then
         check_fail "'$what' did not scroll the messages: before it, the list was back where it was before '$CHECK_PAGED_KEY', so that page key's jump was undone"
      else
         check_fail "'$what' did not scroll the messages (still the same after the list settled)"
      fi
   elif [ "$CHANGES" -gt "$CHECK_MOST_CHANGES" ]; then
      # check_list_still sets what, tag and CHANGES again: keep them.
      moved=$CHANGES
      paged=$what
      frames_of="jump-$tag-*.png"
      # Something animating in the list (a GIF, an image fading in) changes
      # it every frame too: watch it with no key to tell that from a glide.
      if check_list_still "after '$paged'"; then
         check_fail "'$paged' glided: the list changed $moved times ($frames_of in $SHOT_DIR)"
      else
         # Task B16: the page the keys land on animates (a GIF). Go back,
         # send the keys again and count only the bands that hold still.
         if [ "$*" = "-k u" ]; then
            check_list_jumps_past_animation "$paged" "-M shift -k g -m shift" "$@" || return 1
         else
            check_fail "'$paged' changed the list $moved times, but the list also moves with no key pressed, so a glide cannot be told from an animation ($frames_of in $SHOT_DIR)"
         fi
      fi
      what=$paged
   else
      echo "   jumped"
      rm -f "$SHOT_DIR/jump-$tag"-*.png
   fi
   CHECK_PAGED_FROM=$paged_from
   CHECK_PAGED_KEY=$what
   check_alive "$what"
}

# Watches the list for about a second with no key pressed. Returns 0 when it
# held still (at most one change, an image that finishes loading), 1 when
# something in it animates (task B15: a GIF in view changes every frame,
# which check_list_jumps would read as a glide).
check_list_still() {
   echo "-- is the list still $1?"
   check_list_frames "still" || return 1
   rm -f "$SHOT_DIR"/jump-still-*.png
   [ "$CHANGES" -le 1 ]
}

# The list's middle cut into bands this many px high, to leave out the parts
# of a page that animate by themselves (task B16).
CHECK_LIST_BAND=40

# One line: a checksum per band of a PPM grab of CHECK_LIST.
check_list_bands_of() {
   b_size=${CHECK_LIST#* }
   b_w=${b_size%x*}
   b_h=${b_size#*x}
   b_row=$((b_w * 3))
   # The pixels end the file; what comes before them is the PPM header.
   b_head=$(($(wc -c <"$1") - b_row * b_h))
   b_sums=""
   b_n=0
   while [ "$b_n" -lt $((b_h / CHECK_LIST_BAND)) ]; do
      b_sum=$(tail -c +$((b_head + 1 + b_n * CHECK_LIST_BAND * b_row)) "$1" \
         | head -c $((CHECK_LIST_BAND * b_row)) | cksum | cut -d ' ' -f 1)
      b_sums="$b_sums $b_sum"
      b_n=$((b_n + 1))
   done
   echo "$b_sums"
}

# Prints how often the bands named in $1 (numbers from 1, top first, space
# separated) change from each PPM grab to the next, the first grab being the
# list before the keys.
check_list_band_changes() {
   c_bands="$1"
   shift
   c_last=""
   c_changes=0
   for c_file in "$@"; do
      c_all=$(check_list_bands_of "$c_file")
      c_kept=""
      for c_band in $c_bands; do
         c_kept="$c_kept $(echo "$c_all" | cut -d ' ' -f $((c_band + 1)))"
      done
      if [ -n "$c_last" ] && [ "$c_kept" != "$c_last" ]; then
         c_changes=$((c_changes + 1))
      fi
      c_last=$c_kept
   done
   echo "$c_changes"
}

# Watches the list with no key pressed, 8 grabs over about 1.2 s, and sets
# CHECK_STILL_BANDS to the bands that held still in all of them. Returns 1
# when none did, 2 when grim could not take the list (already reported).
check_list_still_bands() {
   s_dir="$SHOT_DIR/still-bands"
   mkdir -p "$s_dir"
   s_grabs=""
   for s_n in 1 2 3 4 5 6 7 8; do
      if ! grim -t ppm -g "$CHECK_LIST" "$s_dir/$s_n.ppm" 2>/dev/null; then
         rm -f "$s_dir"/*.ppm
         rmdir "$s_dir"
         check_fail "grim could not take the message list"
         return 2
      fi
      # The bands are cut by byte offsets: only an 8-bit grab at scale 1
      # (pixels plus a header of a few bytes) can be cut.
      s_w=${CHECK_LIST##* }
      s_head=$(($(wc -c <"$s_dir/$s_n.ppm") - ${s_w%x*} * ${s_w#*x} * 3))
      if [ "$s_head" -lt 7 ] || [ "$s_head" -gt 40 ]; then
         rm -f "$s_dir"/*.ppm
         rmdir "$s_dir"
         check_fail "grim's grab of the message list is not 8-bit at scale 1, so it cannot be cut into bands"
         return 2
      fi
      s_grabs="$s_grabs $s_dir/$s_n.ppm"
      sleep 0.15
   done
   s_size=${CHECK_LIST##*x}
   s_bands=$((s_size / CHECK_LIST_BAND))
   CHECK_STILL_BANDS=""
   s_band=1
   while [ "$s_band" -le "$s_bands" ]; do
      # shellcheck disable=SC2086 # s_grabs is a word list on purpose.
      if [ "$(check_list_band_changes "$s_band" $s_grabs)" -eq 0 ]; then
         CHECK_STILL_BANDS="$CHECK_STILL_BANDS $s_band"
      fi
      s_band=$((s_band + 1))
   done
   rm -f "$s_dir"/*.ppm
   rmdir "$s_dir"
   echo "   bands that hold still:${CHECK_STILL_BANDS:- none} (of $s_bands)"
   [ -n "$CHECK_STILL_BANDS" ]
}

# For a page that animates by itself where the keys land (task B16: a GIF on
# the page above the newest): finds the bands of that page that hold still,
# goes back with the keys in $2, sends the keys again and counts how often
# only those bands change: a glide moves them every frame, a jump once (plus
# an image fading in). Its frames stay in SHOT_DIR as jump-<what>-N.ppm when
# it fails.
check_list_jumps_past_animation() {
   a_what="$1"
   a_back="$2"
   shift 2
   a_tag=$(printf '%s' "$a_what" | tr -c 'A-Za-z0-9' '_')
   echo "-- '$a_what' lands on a page that animates: count only the bands that hold still"
   a_rc=0
   check_list_still_bands || a_rc=$?
   if [ "$a_rc" -eq 2 ]; then
      return 0
   elif [ "$a_rc" -ne 0 ]; then
      check_fail "'$a_what': every part of the page it lands on moves with no key pressed, so a glide cannot be told from an animation (jump-$a_tag-*.png in $SHOT_DIR)"
      return 0
   fi
   a_still=$CHECK_STILL_BANDS
   # shellcheck disable=SC2086 # a_back is a word list on purpose.
   check_step "back before '$a_what'" $a_back || return 1
   rm -f "$SHOT_DIR/jump-$a_tag"-*.ppm
   a_frames="$SHOT_DIR/jump-$a_tag-000.ppm"
   if ! grim -t ppm -g "$CHECK_LIST" "$a_frames" 2>/dev/null; then
      check_fail "grim could not take the message list"
      return 0
   fi
   if ! check_keys "$@"; then
      check_fail "wtype could not send '$a_what'"
      return 1
   fi
   a_n=0
   a_end=$(($(date +%s%N) + 1200000000))
   while [ "$(date +%s%N)" -lt "$a_end" ]; do
      a_frame="$SHOT_DIR/jump-$a_tag-$(printf %03d "$((a_n + 1))").ppm"
      grim -t ppm -g "$CHECK_LIST" "$a_frame" 2>/dev/null || continue
      a_n=$((a_n + 1))
      a_frames="$a_frames $a_frame"
   done
   # A band counts only when it holds still after the keys too, in the
   # frames after the first 600 ms, when a glide is over: one that held
   # still in the watch above may animate slowly (as check_list_put does).
   a_late=""
   a_i=0
   for a_frame in $a_frames; do
      if [ "$a_i" -gt $((a_n / 2)) ]; then
         a_late="$a_late $a_frame"
      fi
      a_i=$((a_i + 1))
   done
   a_bands=""
   for a_band in $a_still; do
      # shellcheck disable=SC2086 # a_late is a word list on purpose.
      if [ "$(check_list_band_changes "$a_band" $a_late)" -eq 0 ]; then
         a_bands="$a_bands $a_band"
      fi
   done
   if [ -z "$a_bands" ]; then
      check_fail "'$a_what': every band of the page it lands on moved with no key pressed, before or after the keys, so a glide cannot be told from an animation (jump-$a_tag-*.ppm in $SHOT_DIR)"
      return 0
   fi
   # shellcheck disable=SC2086 # a_frames is a word list on purpose.
   a_changes=$(check_list_band_changes "$a_bands" $a_frames)
   echo "   $a_n frames, $a_changes changes in the bands that hold still:$a_bands"
   if [ "$a_changes" -eq 0 ]; then
      check_fail "'$a_what' did not scroll the messages (the bands that hold still did not change; jump-$a_tag-*.ppm in $SHOT_DIR)"
   elif [ "$a_changes" -gt "$CHECK_MOST_CHANGES" ]; then
      check_fail "'$a_what' glided: the bands that hold still changed $a_changes times (jump-$a_tag-*.ppm in $SHOT_DIR)"
   else
      echo "   jumped"
      rm -f "$SHOT_DIR/jump-$a_tag"-*.ppm "$SHOT_DIR/jump-$a_tag"-*.png
   fi
}

# Opens the next channel (J) until one is long enough that u scrolls it and
# its newest messages hold still, at most 6 tries, so u and d have pages to
# move and a glide shows as one. Returns 1 when none was.
check_long_channel() {
   for _ in 1 2 3 4 5 6; do
      echo "-- u: is this channel longer than a page?"
      check_list_frames "u probe" -k u || return 1
      rm -f "$SHOT_DIR"/jump-u_probe-*.png
      if [ "$CHANGES" -gt 0 ]; then
         check_step "d back to the newest" -k d || return 1
         if check_list_still "at the newest"; then
            return 0
         fi
         echo "   it moves by itself (something animates); trying the next channel"
      fi
      check_step "J: try the next channel" -M shift -k j -m shift -s 1500 || return 1
   done
   check_fail "no channel of 6 was long enough to page with u and d and held still"
   return 1
}

# Holding k must go on past where one k press goes (task B12): from the
# newest message, the list one k leaves is compared with the list k held for
# 1.5 s leaves. One k moves the message cursor up one message, which may not
# scroll; held, the cursor reaches the top row and the list scrolls up.
# Without key repeat both show the same list.
check_hold_k() {
   echo "-- k held for 1.5 s scrolls past where one k goes"
   check_step "G: to the newest message" -M shift -k g -m shift || return 1
   newest=$(check_list)
   check_step "k once" -k k || return 1
   one=$(check_list)
   check_step "G: back to the newest message" -M shift -k g -m shift || return 1
   check_step "k held" -P k -s 1500 -p k || return 1
   held=$(check_list)
   if [ "$held" = "$newest" ]; then
      check_fail "k held did not scroll the messages"
   elif [ "$held" = "$one" ]; then
      check_fail "k held went only as far as one k"
   else
      echo "   held k scrolled past where one k goes"
   fi
}

check_scroll_steps() {
   # Starts at the newest message: k scrolls up first, j back down.
   check_screen_changes "k" -k k -k k -k k || exit 1
   check_screen_changes "j" -k j -k j -k j || exit 1
   check_screen_changes "gg" -k g -k g || exit 1
   # From the top, Ctrl-d scrolls half a page down and Ctrl-u back up.
   check_screen_changes "Ctrl-d" -M ctrl -k d -m ctrl || exit 1
   check_screen_changes "Ctrl-u" -M ctrl -k u -m ctrl || exit 1
   check_screen_changes "G" -M shift -k g -m shift || exit 1
   # From the newest message (G pages down past it), u pages up and d back
   # down: both must move the list.
   if check_long_channel; then
      check_step "G: to the newest message" -M shift -k g -m shift || exit 1
      check_list_jumps "u after G" -k u || exit 1
      check_list_jumps "d after u" -k d || exit 1
      check_hold_k || exit 1
      check_step "G: to the newest message" -M shift -k g -m shift || exit 1
   fi
}

# The message list's visible area in the headless screen, top and bottom:
# under the channel header, above the message box (task F28). The window sits
# 26 px down the headless screen. check_list_edges sets them for the build.
CHECK_LIST_TOP=157
CHECK_LIST_BOTTOM=748
# How far from the list's middle z z may leave the cursor's row middle, px.
CHECK_MIDDLE_SLACK=40

# The Discord build the check runs, from the release_version Discord logs at
# start: 2.0.100825, 2.0.1, or nothing for a build not listed here.
check_discord_build() {
   case "$(grep -o 'release_version=[^ ]*' "$LOG" 2>/dev/null | head -n 1)" in
      *.g66c2368) echo 2.0.100825 ;;
      *.gd033504) echo 2.0.1 ;;
   esac
}

# Sets CHECK_LIST_TOP and CHECK_LIST_BOTTOM to the build's list edges, as
# Phoenix logs them at align ("in list [x, y, width, height]"): y 82 to 722
# in the window on 2.0.100825 (task R6), y 131 to 722 on 2.0.1 (task F28),
# the default for other builds.
check_list_edges() {
   case "$(check_discord_build)" in
      2.0.100825) CHECK_LIST_TOP=108 ;;
      *) CHECK_LIST_TOP=157 ;;
   esac
   CHECK_LIST_BOTTOM=748
}

# How many "align Middle" lines the log holds: each is an exact z z, from
# where Phoenix drew the cursor's row ([phoenix INFO] list scroll: align ...).
check_align_middle_count() {
   grep -c 'list scroll: align Middle' "$LOG" 2>/dev/null || true
}

# Where check_cursor_bar looks: a 40 px column round the list's left edge
# (x 372 on 2.0.100825 and 2.0.1; the bar is drawn at 374 to 376), so a blue
# emoji or link in a message is not taken for the bar (task T59 saw a blue
# circle emoji pass for a short cursor's message).
CHECK_BAR_STRIP="355,0 40x780"

# The cursor's bar along its row's left edge, in the vimcord blue (0x61afef):
# prints the top and bottom pixel row of the tallest run of rows that hold
# two or more bar pixels side by side, in CHECK_BAR_STRIP; nothing without one.
check_cursor_bar() {
   b_w=40
   b_h=780
   grim -t ppm -g "$CHECK_BAR_STRIP" - 2>/dev/null | tail -c $((b_w * b_h * 3)) \
      | od -An -v -tu1 -w$((b_w * 3)) | awk '
      function near(v, want) { return v >= want - 12 && v <= want + 12 }
      {
         run = 0; bar = 0
         for (i = 1; i + 2 <= NF; i += 3) {
            if (near($i, 97) && near($(i + 1), 175) && near($(i + 2), 239)) {
               run++
               if (run >= 2) bar = 1
            } else run = 0
         }
         y = NR - 1
         if (bar) {
            if (start < 0 || y != last + 1) start = y
            last = y
            if (last - start > best_end - best_start) { best_start = start; best_end = last }
         }
      }
      BEGIN { start = -1; last = -2; best_start = 0; best_end = -1 }
      END { if (best_end >= best_start) print best_start, best_end }'
}

# After z z, the cursor's row sits near the list's middle (task F28): its
# bar's middle within CHECK_MIDDLE_SLACK px of the list's edges for this
# build. On 2.0.100825 the log must also gain an "align Middle" line past $1
# (check_align_middle_count before z z), so vimcord's estimate from the rows'
# order, which may land near the middle by chance, cannot pass (task T15).
check_cursor_middle() {
   sleep 0.3
   check_list_edges
   build=$(check_discord_build)
   echo "   Discord ${build:-of an unlisted build}: list edges ${CHECK_LIST_TOP}..${CHECK_LIST_BOTTOM}"
   if [ "$build" = 2.0.100825 ]; then
      # The line is written as the list scrolls; give a slow log 2 s more.
      tries=0
      aligns=$(check_align_middle_count)
      while [ "${aligns:-0}" -le "${1:-0}" ] && [ "$tries" -lt 10 ]; do
         sleep 0.2
         tries=$((tries + 1))
         aligns=$(check_align_middle_count)
      done
      if [ "${aligns:-0}" -le "${1:-0}" ]; then
         check_fail "z z: no 'list scroll: align Middle' line in the log, so Phoenix did not measure the cursor's row"
         return 1
      fi
      grep 'list scroll: align Middle' "$LOG" | tail -n 1 | sed 's/^.*list scroll: /   /'
   fi
   bar=$(check_cursor_bar)
   if [ -z "$bar" ]; then
      check_fail "z z: no cursor bar on screen"
      return 1
   fi
   top=${bar% *}
   bottom=${bar#* }
   middle=$(((top + bottom) / 2))
   list_middle=$(((CHECK_LIST_TOP + CHECK_LIST_BOTTOM) / 2))
   off=$((middle - list_middle))
   if [ "${off#-}" -gt "$CHECK_MIDDLE_SLACK" ]; then
      check_fail "z z: the cursor's row middle is ${off} px from the list's middle (rows ${top}-${bottom})"
      return 1
   fi
   echo "   the cursor's row middle is ${off} px from the list's middle (rows ${top}-${bottom})"
   span=$((bottom - top + 1))
   half=$(((CHECK_LIST_BOTTOM - CHECK_LIST_TOP) / 2))
   if [ "$span" -lt "$half" ]; then
      echo "   z z row span ${span} px, under half the list (${half} px)"
   else
      echo "   note: z z row span ${span} px, not under half the list (${half} px), so the centring proves little"
   fi
}

# How many k steps check_short_cursor takes at most, looking for a short
# message for z z.
CHECK_SHORT_TRIES=15

# Moves the cursor up a message at a time (k) until its bar is shorter than
# half the list and wholly inside it, so z z has room to show where it put the
# row (task T59: on 2.0.1 the cursor's message had spanned the whole list, and
# a row that fills the list sits at its middle wherever it is). Prints a note
# and goes on with the cursor where it is when no such message is found in
# CHECK_SHORT_TRIES steps.
check_short_cursor() {
   check_list_edges
   half=$(((CHECK_LIST_BOTTOM - CHECK_LIST_TOP) / 2))
   tries=0
   while :; do
      bar=$(check_cursor_bar)
      if [ -n "$bar" ]; then
         top=${bar% *}
         bottom=${bar#* }
         if [ $((bottom - top + 1)) -lt "$half" ] && [ "$top" -gt "$CHECK_LIST_TOP" ] \
            && [ "$bottom" -lt "$CHECK_LIST_BOTTOM" ]; then
            echo "   a short message for z z: rows ${top}-${bottom}, under half the list (${half} px), after ${tries} k"
            return 0
         fi
      fi
      if [ "$tries" -ge "$CHECK_SHORT_TRIES" ]; then
         echo "   note: no message under half the list (${half} px) in ${tries} k; z z runs on the cursor's message as it is"
         return 0
      fi
      check_step "k: the cursor up a message, looking for a short one" -k k || exit 1
      tries=$((tries + 1))
   done
}

# Opens the next channel (J) until its newest three messages are each under a
# third of the list, at most 6 tries, so the screen holds three or more rows
# and H, M and L each have a row of their own (task B96: with two rows, as
# in a channel of one long post, M rightly picks H's row and moves nothing).
# Ends on the newest message. Returns 1 when no channel had three.
check_rows_channel() {
   check_list_edges
   third=$(((CHECK_LIST_BOTTOM - CHECK_LIST_TOP) / 3))
   for _ in 1 2 3 4 5 6; do
      check_step "G: the cursor to the newest message" -M shift -k g -m shift || return 1
      shorts=0
      while :; do
         bar=$(check_cursor_bar)
         [ -n "$bar" ] || break
         top=${bar% *}
         bottom=${bar#* }
         [ $((bottom - top + 1)) -lt "$third" ] && [ "$top" -gt "$CHECK_LIST_TOP" ] || break
         shorts=$((shorts + 1))
         [ "$shorts" -lt 3 ] || break
         check_step "k: is the message above short too?" -k k || return 1
      done
      if [ "$shorts" -ge 3 ]; then
         echo "   the newest three messages are each under a third of the list (${third} px)"
         check_step "G: back to the newest message" -M shift -k g -m shift || return 1
         return 0
      fi
      echo "   ${shorts} short message(s) at the newest; trying the next channel"
      check_step "J: try the next channel" -M shift -k j -m shift -s 1500 || return 1
   done
   check_fail "no channel of 6 had three messages under a third of the list at its newest, for H, M and L"
   return 1
}

# The message cursor's screen keys (task T13), from the newest message of a
# channel with three or more rows on screen (check_rows_channel), with the
# cursor on the bottom row. H, M and L move the
# cursor's ring to the top, middle and bottom row on screen: the screen
# changes and the title stays (check_ring_moves). Then H again, k until the
# cursor's message is short (check_short_cursor), and z b, z z
# and z t scroll the cursor's message (the top row's) to the bottom, the
# middle and the top: from the top row each has room to scroll, and
# check_main changes. G ends at the newest message again.
check_cursor_keys_steps() {
   check_rows_channel || return 0
   check_ring_moves "H: the cursor to the top row on screen" -M shift -k h -m shift || exit 1
   check_ring_moves "M: the cursor to the middle row" -M shift -k m -m shift || exit 1
   check_ring_moves "L: the cursor to the bottom row" -M shift -k l -m shift || exit 1
   check_ring_moves "H again: the cursor to the top row" -M shift -k h -m shift || exit 1
   check_short_cursor
   check_main_changes "z b: the cursor's message to the bottom" -k z -k b || exit 1
   middles=$(check_align_middle_count)
   check_main_changes "z z: the cursor's message to the middle" -k z -k z || exit 1
   check_cursor_middle "$middles" || exit 1
   check_main_changes "z t: the cursor's message to the top" -k z -k t || exit 1
   check_step "G: back to the newest message" -M shift -k g -m shift || exit 1
}
