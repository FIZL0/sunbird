# shellcheck shell=sh
# vimcord-check's steps for the list panes' longer moves (task B65): a held
# j or k keeps up in the servers pane (the ring stops when the key is let
# go), how often Discord draws the chat while j or k is held in the
# channels pane (a measure, task B73), and G, g g, Ctrl-d and Ctrl-u move the ring in both
# panes, and in the DM list too, which must scroll to show the ring (tasks
# B74, B75). Sourced by vimcord-check.sh; run alone with
# VIMCORD_CHECK_AREAS=list_hold.

# Milliseconds since the epoch.
check_now_ms() {
   echo $(($(date +%s%N) / 1000000))
}

# Prints, one per line, the milliseconds at which $1 (a command printing a
# checksum or a title) changed, polling every 50 ms until it has stayed the
# same for 3 s or 20 s have passed. Run in the background beside a hold.
# With $2, a file, also writes there the milliseconds of every poll, so the
# hold can tell a list that stood still from polls that came slowly.
check_watch_changes() {
   probe="$1"
   polls="${2:-/dev/null}"
   last=$($probe)
   still_since=$(check_now_ms)
   end=$((still_since + 20000))
   while :; do
      sleep 0.05
      now=$(check_now_ms)
      seen=$($probe)
      echo "$now" >>"$polls"
      if [ "$seen" != "$last" ]; then
         echo "$now"
         last="$seen"
         still_since=$now
      elif [ $((now - still_since)) -ge 3000 ] || [ "$now" -ge "$end" ]; then
         return 0
      fi
   done
}

# The server list down the window's left edge, where the servers pane's
# ring moves.
CHECK_STRIP="0,0 72x780"

# A checksum of the server list, leaving out the pixels that change by
# themselves there (an animated server icon, a badge), once
# check_strip_learn has found them: one changed 2123 ms after a held k was
# let go, under load (task T19).
check_servers_strip() {
   keep="$CHECK_DIR/strip-keep.png"
   if [ -s "$keep" ]; then
      grim -g "$CHECK_STRIP" -t ppm - 2>/dev/null \
         | magick - "$keep" -compose multiply -composite ppm:- 2>/dev/null \
         | cksum | cut -d ' ' -f 1
   else
      grim -g "$CHECK_STRIP" - 2>/dev/null | cksum | cut -d ' ' -f 1
   fi
}

# Watches the server list for 5 s with no key down (20 pictures, 250 ms
# apart), past the 2123 ms the icon seen in task T19 stood still, and adds
# what changed, and 6 pixels round it, to the pixels check_servers_strip
# leaves out. Says how many it leaves out.
check_strip_learn() {
   self="$CHECK_DIR/strip-self.png"
   keep="$CHECK_DIR/strip-keep.png"
   prev="$CHECK_DIR/strip-prev.png"
   now="$CHECK_DIR/strip-now.png"
   diff="$CHECK_DIR/strip-diff.png"
   [ -s "$self" ] || magick -size 72x780 xc:black "$self" 2>/dev/null
   grim -g "$CHECK_STRIP" "$prev" 2>/dev/null
   n=0
   while [ "$n" -lt 20 ]; do
      sleep 0.25
      grim -g "$CHECK_STRIP" "$now" 2>/dev/null
      if check_list_diff "$prev" "$now" "$diff"; then
         magick "$self" "$diff" -compose lighten -composite "$self" 2>/dev/null
      fi
      mv -f "$now" "$prev"
      n=$((n + 1))
   done
   magick "$self" -morphology Dilate Square:6 -negate "$keep" 2>/dev/null
   left_out=$(magick "$keep" -negate -colorspace gray -format '%[fx:round(mean*w*h)]' info: 2>/dev/null)
   rm -f "$prev" "$now" "$diff"
   echo "   the server list changes by itself on ${left_out:-?} pixels, left out of the holds"
}

# Drops what check_strip_learn found.
check_strip_forget() {
   rm -f "$CHECK_DIR/strip-self.png" "$CHECK_DIR/strip-keep.png"
}

# The load average over the last minute and the cores, for the holds'
# output: under load the screenshots come slower (task T19).
check_load() {
   echo "load $(cut -d ' ' -f 1 /proc/loadavg) on $(nproc) cores"
}

# Finds the chat's header for check_chat_header, right before a hold: 22 px
# below the line on top of the chat, at y 58, or lower when Discord shows a
# notice above the chat ("This build expires in 3 days" takes 48 px). A fixed
# place watched that notice, which never changes, and the hold then read as
# no draws at all (task B149). The line is the first grey row clearly
# brighter than the rows beside it. Without one it keeps the usual place and
# says so.
check_chat_header_find() {
   CHECK_CHAT_HEADER_Y=80
   chat_line=$(grim -t ppm -g "382,50 440x120" - 2>/dev/null \
      | magick ppm:- -scale '1x120!' -depth 8 rgb:- 2>/dev/null \
      | od -An -v -tu1 -w3 \
      | awk '
         {
            low = $1; high = $1
            for (i = 2; i <= 3; i++) {
               if ($i < low) low = $i
               if ($i > high) high = $i
            }
            light = ($1 + $2 + $3) / 3
            if (NR > 2 && grey && was - before >= 16 && was - light >= 16) { print 50 + NR - 2; exit }
            before = was
            was = light
            grey = high - low <= 8
         }')
   if [ -z "$chat_line" ]; then
      echo "   the line on top of the chat was not found: watching the header's usual place"
      return 0
   fi
   CHECK_CHAT_HEADER_Y=$((chat_line + 22))
   [ "$CHECK_CHAT_HEADER_Y" -eq 80 ] \
      || echo "   a notice above the chat: its header is $((CHECK_CHAT_HEADER_Y - 80)) px lower"
}

# The chat's header, which names the open channel, where
# check_chat_header_find found it. The channel list itself is no fair mark:
# an animated name in the DM list changes it all the time.
check_chat_header() {
   grim -g "382,${CHECK_CHAT_HEADER_Y:-80} 440x26" - 2>/dev/null | cksum | cut -d ' ' -f 1
}

# A checksum of the window title, which names the open channel and changes
# once per open, where the header changes several times: its status dot
# fills over about 5 frames after each open (task T17). Never printed.
check_title_sum() {
   check_title | cksum | cut -d ' ' -f 1
}

# Holds key $1 for 2 s (the compositor repeats it) while $3 is watched, and
# fails when what it watches still changes more than $4 ms after the key is
# let go, or changes fewer than $5 times while the key is held (it must keep
# moving, not only stop). Says how many changes it saw while held. With $6,
# a second probe, the after-release bound is on $6's changes instead, and
# $3's after release are only said; and the fewest bound is on draws: $3's
# changes with a change of $6 before them since the last draw, as the
# header's status dot fills in frames after each open.
# Usage: check_hold_key <key> <what> <probe> <max ms after release> <fewest> [<late probe>]
check_hold_key() {
   key="$1"
   what="$2"
   probe="$3"
   most="$4"
   fewest="$5"
   late_probe="${6:-}"
   echo "-- $what"
   changes="$CHECK_DIR/hold-changes"
   late_changes="$CHECK_DIR/hold-late-changes"
   polls="$CHECK_DIR/hold-polls"
   : >"$polls"
   check_watch_changes "$probe" "$polls" >"$changes" &
   watch_pid=$!
   late_pid=""
   if [ -n "$late_probe" ]; then
      check_watch_changes "$late_probe" >"$late_changes" &
      late_pid=$!
   fi
   start=$(check_now_ms)
   # shellcheck disable=SC2086 # WTYPE_US is a word list on purpose.
   if ! timeout 10 wtype $WTYPE_US -P "$key" -s 2000 -p "$key"; then
      check_fail "wtype could not hold $key for '$what'"
   fi
   released=$(check_now_ms)
   wait "$watch_pid"
   [ -n "$late_pid" ] && wait "$late_pid"
   during=0
   after=0
   last_change="$released"
   # The longest the screen stood still while the key repeated, from the
   # first change on: a list that freezes while held lags.
   longest=0
   prev=""
   while read -r at; do
      if [ "$at" -le "$released" ]; then
         during=$((during + 1))
         [ -n "$prev" ] && [ $((at - prev)) -gt "$longest" ] && longest=$((at - prev))
         prev="$at"
      else
         after=$((after + 1))
         last_change="$at"
      fi
   done <"$changes"
   late=$((last_change - released))
   # A change is stamped by the poll that saw it, up to a poll after it came
   # (60 ms, 170 ms under load); it came after the poll before, so the
   # bounds below take that one (task T22). The stamp is taken before the
   # poll's screenshot, so a slow screenshot never makes a change look later.
   first=$(head -n 1 "$changes")
   lag=0
   if [ -n "$first" ]; then
      lag=$(($(check_poll_before "$polls" "$first" "$start") - start))
   fi
   late_from=0
   if [ "$after" -gt 0 ]; then
      late_from=$(($(check_poll_before "$polls" "$last_change" "$released") - released))
   fi
   # How long the ring stood still before the key was let go: at the list's
   # end in every hold of task T22 (330 to 660 ms), as the server list has
   # about 12 rows.
   still=$((released - ${prev:-$start}))
   # For check_hold_at_end: whether the ring had come to rest at release. It
   # was still on its way when it stood no longer than between two moves.
   CHECK_HOLD_RESTED=1
   [ "$still" -gt "$longest" ] || CHECK_HOLD_RESTED=0
   # The polls while the ring moved, from the one that saw the first change
   # to the one that saw the last before release: each could see it move, as
   # it moves on every key repeat (40 a second, faster than a poll). Not the
   # polls after: a held j or k takes the ring to the list's end well before
   # release, and the polls there see nothing move (task T22).
   looked=$(awk -v from="${first:-$start}" -v to="${prev:-$released}" \
      '$1 >= from && $1 <= to { n++ } END { print n + 0 }' "$polls")
   echo "   held $((released - start)) ms: $during changes while held, in $looked polls while it moved (first $lag ms after the press, longest still $longest ms, still $still ms before release), $after after; the last $late ms after release (from $late_from ms); $(check_load)"
   if [ -n "$late_probe" ]; then
      # Draws while held: changes of $3 with a change of $6 since the last
      # draw counted, so the dot's frames after one open count once. The
      # two are polled apart, so a change of $3 up to 70 ms (a poll) before
      # one of $6 counts too.
      draws=$({
         sed 's/$/ probe/' "$changes"
         sed 's/$/ late/' "$late_changes"
      } | sort -n | awk -v released="$released" '
         $1 > released { next }
         $2 == "late" && seen != "" && $1 - seen <= 70 { draws++; seen = ""; next }
         $2 == "late" { since = 1 }
         $2 == "probe" && since { draws++; since = 0; seen = ""; next }
         $2 == "probe" { seen = $1 }
         END { print draws + 0 }')
      opens_after=0
      last_open="$released"
      while read -r at; do
         if [ "$at" -gt "$released" ]; then
            opens_after=$((opens_after + 1))
            last_open="$at"
         fi
      done <"$late_changes"
      late=$((last_open - released))
      echo "   $draws draws while held; $late_probe: $opens_after changes after release, the last $late ms after"
      during="$draws"
   fi
   rm -f "$changes" "$late_changes" "$polls"
   check_snap "$what"
   check_alive "$what" || return 1
   # A measure only: says what it saw and never fails.
   [ "$most" = note ] && return 0
   # Under load each poll's screenshot takes longer: at load 29-50 the polls
   # came about 170 ms apart, so a ring that moved on every poll still showed
   # only 7 to 11 changes in 2 s (task B83). So the fewest is lowered to 3 in
   # 4 of the polls taken while the key was down: a list held back stands
   # still for polls in a row, which the poll rate does not explain. Not for
   # draws, which count something else.
   need="$fewest"
   if [ -z "$late_probe" ] && [ $((looked * 3 / 4)) -lt "$need" ]; then
      need=$((looked * 3 / 4))
      [ "$need" -lt 2 ] && need=2
   fi
   # Under load Discord's thread can fall behind the keys, and the runtime's
   # repeat of a taken key stops only when that thread reads the release, so
   # repeats sent meanwhile move the ring after the key is let go (task T22,
   # which saw none in 12 holds at load 20-28, and B83's run 3 one ending
   # 436 ms after). So the ring may change after release for as long as it
   # was seen behind while held: its first change after the press, or its
   # longest stand-still between moves. Not its stand-still before release,
   # which is mostly the ring waiting at the list's end. At most 600 ms (the
   # longest seen was 512 ms): more is a list held back, whatever holds it.
   # A ring that runs on moves steadily up to the release and goes on, so it
   # is behind by about a poll and still fails.
   slack="$lag"
   [ "$longest" -gt "$slack" ] && slack="$longest"
   [ "$slack" -gt 600 ] && slack=600
   if [ "$during" -lt "$need" ]; then
      if [ "$need" -lt "$fewest" ]; then
         check_fail "'$what' changed only $during times while $key was held, in $looked polls while it moved (at least $need: 3 in 4 polls, as the polls came slowly)"
      else
         check_fail "'$what' changed only $during times${late_probe:+ (draws)} while $key was held (at least $fewest)"
      fi
   elif [ -n "$late_probe" ] && [ "$late" -gt "$most" ]; then
      check_fail "'$what' still changed ($late_probe) $late ms after $key was let go (at most $most ms)"
   elif [ -z "$late_probe" ] && [ "$late_from" -gt $((most + slack)) ]; then
      check_fail "'$what' still changed $late_from ms after $key was let go (at most $most ms, and $slack ms more as the ring was that far behind while held)"
   fi
}

# The latest poll in file $1 (one millisecond time a line) before time $2,
# or $3 when there is none, or when it is earlier than $3.
check_poll_before() {
   awk -v at="$2" -v floor="$3" '
      $1 < at && $1 > best { best = $1 }
      END { print (best > floor ? best : floor) }' "$1"
}

# Prints the first and the last y of the ring in $1, a picture of the server
# list ($CHECK_STRIP), or nothing when it shows none. The ring is a blue
# frame round a row, read at its left side, x 20 to 23, darker inside: a
# blue folder is as blue at x 26, an icon starts at 24. Not its right side,
# which a badge on the row covers. At least 20 rows of it in one run, as
# the list's edge cuts the last row's ring short; the blue line under the
# list is 1 high.
check_strip_ring() {
   magick "$1" -alpha off -depth 8 rgb:- 2>/dev/null | od -An -v -tu1 -w216 | awk '
      function blue(x,   i) {
         i = 3 * x
         return $(i + 3) >= 215 && $(i + 3) - $(i + 1) >= 130 && $(i + 2) - $(i + 1) >= 50
      }
      blue(21) && blue(22) && !blue(26) { if (!run) from = NR - 1; run++; if (run > best) { best = run; top = from; end = NR - 1 }; next }
      { run = 0 }
      END { if (best >= 20) print top, end }'
}

# In how many of the server list's 14 bands, a row (48 px) high each from y
# 60 to 732, pictures $1 and $2 differ on 20 pixels or more. A list that
# scrolled differs in most of them; a badge, a voice icon or an animated
# server icon in the one or two it is in. Prints nothing when magick fails.
check_strip_bands() {
   check_list_diff "$1" "$2" "$CHECK_DIR/strip-end-diff.png" || return 0
   magick "$CHECK_DIR/strip-end-diff.png" -alpha off -crop 72x672+0+60 +repage \
      -depth 8 gray:- 2>/dev/null | od -An -v -tu1 -w72 | awk '
      { for (x = 1; x <= NF; x++) if ($x > 127) n[int((NR - 1) / 48)]++ }
      END { if (NR != 672) exit; for (band in n) if (n[band] >= 20) bands++; print bands + 0 }'
   rm -f "$CHECK_DIR/strip-end-diff.png"
}

# After a hold that should have taken the ring to an end of the server
# list: sends the jump to that end (wtype's arguments after $1), and fails
# when the ring moves or the list scrolls under it, so the hold stopped short
# of the end. The 3-in-4 bound counts only the polls while the ring moved, so
# a ring that stopped mid-list is this step's to catch (task T22). It looks
# at the ring, not at a checksum of the list: a mention count, a voice icon
# or a NEW mark can come at any time, once, and check_strip_learn cannot know
# it before (task T150). The two pictures are kept to look at on a failure,
# and when something else changed, to see what. A ring still on its way
# when the key was let go did not stop short: under load 2 s did not take a
# held k to the top (task T150, load 27 to 31, still 88 to 146 ms before
# release after pauses of 282 to 377 ms). That is said and does not fail, as
# check_hold_key judges how fast the ring went.
# Usage: check_hold_at_end <what> <wtype arguments>
check_hold_at_end() {
   end_what="$1"
   shift
   end_shots="$CHECK_DIR/strip-end"
   rm -f "$end_shots-before.png" "$end_shots-after.png"
   grim -g "$CHECK_STRIP" "$end_shots-before.png" 2>/dev/null
   check_step "$end_what" "$@" || return 1
   grim -g "$CHECK_STRIP" "$end_shots-after.png" 2>/dev/null
   end_before=$(check_strip_ring "$end_shots-before.png")
   end_after=$(check_strip_ring "$end_shots-after.png")
   end_bands=$(check_strip_bands "$end_shots-before.png" "$end_shots-after.png")
   end_keep=1
   if [ -z "$end_bands" ]; then
      check_fail "could not take or compare the server list's pictures for '$end_what' (grim, magick)"
   elif [ -z "$end_before" ] || [ -z "$end_after" ]; then
      check_fail "'$end_what': no ring in the server list (before: ${end_before:-none}, after: ${end_after:-none})"
   elif [ "${CHECK_HOLD_RESTED:-1}" -eq 0 ] && { [ "$end_before" != "$end_after" ] || [ "$end_bands" -ge 7 ]; }; then
      echo "   the ring was still on its way when the held key was let go: the hold did not get to the end, and did not stop short of it"
   elif [ "$end_before" != "$end_after" ]; then
      check_fail "'$end_what' moved the ring (from y $end_before to $end_after), so the hold left it short of the list's end"
   elif [ "$end_bands" -ge 7 ]; then
      check_fail "'$end_what' scrolled the server list under the ring ($end_bands of 14 bands changed), so the hold left it short of the list's end"
   else
      echo "   the ring stayed at y $end_before: the hold reached the end"
      if [ "$end_bands" -eq 0 ]; then
         end_keep=0
      else
         echo "   something else changed in $end_bands of the server list's 14 bands (a badge or an icon): see $SHOT_N-strip-end-before.png and -after.png in $SHOT_DIR"
      fi
   fi
   if [ "$end_keep" -eq 1 ]; then
      # Numbered as the step's own screenshot.
      cp -f "$end_shots-before.png" "$SHOT_DIR/$SHOT_N-strip-end-before.png" 2>/dev/null || true
      cp -f "$end_shots-after.png" "$SHOT_DIR/$SHOT_N-strip-end-after.png" 2>/dev/null || true
   fi
   rm -f "$end_shots-before.png" "$end_shots-after.png"
}

# Pictures of the window left of the member list ($CHECK_MAIN): $1-a.png,
# then $1-b.png a second later. When the two differ on $CHECK_RING_PIXELS
# pixels or more, the list was still drawing (the ring, or the DM list
# scrolling to its end, at a load of 40 to 50, task T30), and its move would
# count as changing by itself: takes the pair again, 4 pairs at most, and
# says so. A timer's digit changes about 100 pixels, so it never retakes.
check_list_pair() {
   list_pairs=0
   while :; do
      grim -g "$CHECK_MAIN" "$1-a.png" 2>/dev/null
      sleep 1
      grim -g "$CHECK_MAIN" "$1-b.png" 2>/dev/null
      list_pairs=$((list_pairs + 1))
      list_still=$(check_list_differ "$1-a.png" "$1-b.png")
      case "$list_still" in
         '' | *[!0-9]*) return ;;
      esac
      [ "$list_still" -lt "$CHECK_RING_PIXELS" ] && return
      if [ "$list_pairs" -ge 4 ]; then
         echo "   the list still changed $list_still pixels in a second, 4 pairs on: compared as it is"
         return
      fi
      echo "   the list still changed $list_still pixels in a second: the pictures again"
   done
}

# How many pixels differ between pictures $1 and $2, past check_list_diff's
# fuzz; prints nothing when magick fails.
check_list_differ() {
   magick compare -metric AE -fuzz 8% "$1" "$2" null: 2>&1 | cut -d' ' -f1 | cut -d. -f1
}

# Writes to $3 a mask of the pixels that differ between pictures $1 and $2,
# past a small fuzz: white where they differ, black elsewhere.
check_list_diff() {
   magick compare -fuzz 8% "$1" "$2" -compose src -highlight-color white \
      -lowlight-color black "$3" 2>/dev/null
   [ -s "$3" ]
}

# How many pixels of the ring moved between the pairs $1 and $2 (from
# check_list_pair, before and after a key): the pixels that differ between
# $1-b.png and $2-a.png, leaving out those that change by themselves (they
# differ within a pair), and 6 pixels around them, which covers a timer's
# other digits. Prints error when a picture is missing or magick fails.
check_list_ring_pixels() {
   for shot in "$1-a" "$1-b" "$2-a" "$2-b"; do
      [ -s "$shot.png" ] || { echo error; return; }
   done
   if ! check_list_diff "$1-a.png" "$1-b.png" "$1-self.png" \
      || ! check_list_diff "$2-a.png" "$2-b.png" "$2-self.png" \
      || ! check_list_diff "$1-b.png" "$2-a.png" "$2-moved.png"; then
      echo error
      return
   fi
   pixels=$(magick "$1-self.png" "$2-self.png" -compose lighten -composite \
      -morphology Dilate Square:6 -negate "$2-moved.png" -compose multiply \
      -composite -alpha off -colorspace gray -format '%[fx:round(mean*w*h)]' info: 2>/dev/null)
   case "$pixels" in
      '' | *[!0-9]*) echo error ;;
      *) echo "$pixels" ;;
   esac
}

# How many walks of the ring (DM list or a server's channel list) vimcord
# logged as ended.
check_walks_ended() {
   walks=$(grep -a -c '\[vimcord\] walked ' "$LOG" 2>/dev/null)
   echo "${walks:-0}"
}

# As check_step, for G or g g in the channels pane, whose walk of the ring
# goes on after the keys: waits, 15 s at most, until vimcord logs that the
# walk ended, so the pictures after show where it stopped, not the list
# still scrolling, and the next key does not stop it. The walk takes about
# 1.9 s (task B83), longer than check_step's 1.5 s, so the pictures after G
# came while it ran. Says how long it waited, and when the walk did not end.
# A panic or exit while it waits fails as check_alive does, keeping the log
# and maps (task B119): Discord panicked mid-walk (B115), and the step
# blamed the walk instead.
check_walk_step() {
   ended=$(check_walks_ended)
   check_step "$@" || return 1
   waited=0
   while [ "$(check_walks_ended)" -le "$ended" ]; do
      check_alive "$1" || return 1
      if [ "$waited" -ge 150 ]; then
         # A walk that lost the list's focus or could not send ends unlogged.
         check_fail "'$1': vimcord logged no end of the walk in 15 s (it stopped early or never started)"
         return 1
      fi
      sleep 0.1
      waited=$((waited + 1))
   done
   echo "   the walk ended $((waited / 10)).$((waited % 10)) s after the step's wait"
   check_snap "$1 (the walk ended)"
}

# The ring of a list (2 or 3 pixels round a row 280 wide, off one row and
# onto another) changes about 5000 pixels; a timer's digit changing on the
# minute about 100.
CHECK_RING_PIXELS=1000

# For a key that moves Discord's ring in a list, as check_ring_moves, but
# the screen must change where nothing changes by itself: a voice channel's
# call timer in the channel list ticks every second, an animated avatar or
# LIVE badge more often, so a whole-screen checksum changed with no ring
# moved (task T18). Fails when the title changes (something opened) or
# fewer than $CHECK_RING_PIXELS pixels change outside what moved by itself in
# the second before and after the key. With --walk first, the key walks
# the ring and the pictures after wait for the walk's end (check_walk_step).
check_list_ring_moves() {
   list_step=check_step
   if [ "$1" = --walk ]; then
      list_step=check_walk_step
      shift
   fi
   what="$1"
   shift
   before=$(check_title)
   check_list_pair "$CHECK_DIR/ring-before"
   $list_step "$what" "$@" || return 1
   check_list_pair "$CHECK_DIR/ring-after"
   pixels=$(check_list_ring_pixels "$CHECK_DIR/ring-before" "$CHECK_DIR/ring-after")
   for shot in before-a before-b before-self after-a after-b after-self after-moved; do
      rm -f "$CHECK_DIR/ring-$shot.png"
   done
   if [ "$before" != "$(check_title)" ]; then
      check_fail "'$what' changed the window title: it opened something"
   elif [ "$pixels" = error ]; then
      check_fail "could not take or compare the pictures for '$what' (grim, magick)"
   elif [ "$pixels" -lt "$CHECK_RING_PIXELS" ]; then
      check_fail "'$what' changed $pixels pixels outside what changes by itself (at least $CHECK_RING_PIXELS): no ring moved"
   else
      echo "   title unchanged, $pixels pixels changed where nothing changes by itself"
   fi
}

# G, g g, Ctrl-d and Ctrl-u in the list pane named $1 (task B65): each moves
# Discord's ring (the screen changes) and opens nothing (the title stays),
# where they used to scroll the messages. Each starts where it must move the
# ring, even in a list shorter than half a page (Ctrl-u after G reached the
# first row of a five-row server, so g g after it moved nothing, task T18):
# G from the first row, g g from the last, then Ctrl-d and Ctrl-u, which
# ends the ring back on the first row. In the channels pane G and g g walk
# the ring, and the check waits for the walk to end (check_walk_step).
# Not check_list_jumps: check-scroll.sh has that name for the messages' page
# jumps, and vimcord-check.sh sources this file after it, so the same name
# here replaced that one and ran these steps for u and d (task B88).
check_pane_jumps() {
   walk_step=check_step
   walk=""
   if [ "$1" = channels ]; then
      walk_step=check_walk_step
      walk=--walk
   fi
   # shellcheck disable=SC2086 # walk is empty or one word on purpose.
   check_list_ring_moves $walk "G in the $1 pane: the ring goes to the last row" -M shift -k g -m shift || exit 1
   # shellcheck disable=SC2086
   check_list_ring_moves $walk "g g in the $1 pane: the ring goes to the first row" -k g -k g || exit 1
   check_list_ring_moves "Ctrl-d in the $1 pane: the ring goes down half the list" -M ctrl -k d -m ctrl || exit 1
   check_list_ring_moves "Ctrl-u in the $1 pane: the ring goes back up to the first row" -M ctrl -k u -m ctrl || exit 1
   # Unchecked (the ring is on the first row already, so nothing moves): the
   # steps after count on the first row, whatever Ctrl-u did.
   $walk_step "g g in the $1 pane: the ring stays on the first row" -k g -k g || exit 1
}

# Opens a server, whose channel list the channels-pane jumps are checked in:
# 1 rings the open row (the DMs, Discord's home), n j's ring the n-th row
# below it and Return opens that, for n = 1 to 8, until the window title
# names a server's channel ("#channel | server"). A DM's starts with @, and
# Favorites, the row under the DMs when Discord shows it, left "Friends". A
# row whose Return leaves the title is a server folder (it opens, so the
# next n reaches its first server). "Space backtick, back to the server
# before" did this until the check's first channel (Ctrl+K Return, the quick
# switcher's top row) was a DM: there was no server before, and the jumps ran
# in the DM list, whose ring goes off screen, so they "changed nothing on
# screen" (task B70). Titles name the person's chats, so they are never
# printed.
check_open_server() {
   echo "-- 1, j's, Return: open the first server below the DMs"
   rows=1
   while [ "$rows" -le 8 ]; do
      js=""
      n=0
      while [ "$n" -lt "$rows" ]; do
         js="$js -k j"
         n=$((n + 1))
      done
      open_from=$(check_title)
      # shellcheck disable=SC2086 # js is a word list on purpose.
      check_step "1, $rows j" -k 1 $js || return 1
      check_bare_return_pane servers
      check_step "Return: row $rows opens" -k Return || return 1
      # Under load the title changes late (task B118): read before it did,
      # it names the place before, so the server's channel (a honeypot,
      # maybe) would not be seen and the next row's keys pressed there.
      check_honeypot_title_moved "$open_from" || true
      now_title=$(check_title)
      case "$now_title" in
         "#"*)
            echo "   a server's channel opened on row $rows"
            return 0
            ;;
      esac
      rows=$((rows + 1))
   done
   check_fail "no server opened on the 8 rows below the DMs"
   return 1
}

# Opens a DM, where the channels-pane holds start, when the title names
# none (a DM's title starts with @). Return on the DMs row reopens the DM
# that was open there, or Friends when none was (the check's first channel
# was a server's): from Friends a held j walked Message Requests, Nitro,
# Shop and Quests, slow pages, and opened one DM at most, after release
# (task T17). So j until a DM opens, 6 times at most.
check_dm_open() {
   tries=0
   while [ "$tries" -lt 6 ]; do
      case "$(check_title)" in
         "@"*)
            [ "$tries" -gt 0 ] && echo "   a DM opened after $tries j"
            return 0
            ;;
      esac
      check_step "j: on to the first DM (the holds start on a DM)" -k j || return 1
      tries=$((tries + 1))
   done
   case "$(check_title)" in
      "@"*) echo "   a DM opened after $tries j" ;;
      *)
         check_fail "6 j in the DM list opened no DM"
         return 1
         ;;
   esac
}

# The DM list below its search button, where the wheel scrolls it.
CHECK_DM_LIST="82,130 288x590"
CHECK_DM_LIST_X=225
CHECK_DM_LIST_Y=450

# How far past its end row the DM list may still scroll: the list's own
# padding. Under load (task B80) Discord scrolled the ring onto the last DM
# with the row flush at the list's bottom edge, 16 pixels short of the
# list's end, and three notches of the wheel then moved every row those 16
# pixels; without load the list showed its padding too.
CHECK_DM_END_SLACK=24

# The DM list's own rows in its pictures: the columns left of the divider
# beside it (at 175). The page right of the divider does not move with the
# list, so a shift compared across the whole picture never matched: task
# T29's G at load 23 left the last DM flush at the bottom edge, the wheel
# moved the rows 16 pixels, and the check failed with the ring on the end
# row.
CHECK_DM_LIST_ROWS_W=170

# Prints how many pixels, 1 to $CHECK_DM_END_SLACK, the DM list's rows
# moved from picture $1 to picture $2 ($3: wheel, up; wheelup, down): the
# shift at which the two match best, when they match there in all but
# $CHECK_RING_PIXELS pixels, leaving out the black pixels of mask $4 (those
# that change by themselves, in $1's place). Prints nothing when no shift
# that small matches (the list scrolled further, or changed otherwise).
check_dm_list_shift() {
   size=$(magick identify -format '%w %h' "$1" 2>/dev/null) || return 0
   w=${size% *}
   h=${size#* }
   [ "$w" -gt "$CHECK_DM_LIST_ROWS_W" ] && w=$CHECK_DM_LIST_ROWS_W
   best=""
   best_pixels=$CHECK_RING_PIXELS
   k=1
   while [ "$k" -le "$CHECK_DM_END_SLACK" ]; do
      if [ "$3" = wheel ]; then
         from=$k
         to=0
      else
         from=0
         to=$k
      fi
      rows=$((h - k))
      magick "$1" -crop "${w}x${rows}+0+$from" +repage "$CHECK_DIR/dm-shift-b.png" 2>/dev/null
      magick "$2" -crop "${w}x${rows}+0+$to" +repage "$CHECK_DIR/dm-shift-c.png" 2>/dev/null
      differ=""
      if check_list_diff "$CHECK_DIR/dm-shift-b.png" "$CHECK_DIR/dm-shift-c.png" \
         "$CHECK_DIR/dm-shift-d.png"; then
         differ=$(magick "$4" -crop "${w}x${rows}+0+$from" +repage "$CHECK_DIR/dm-shift-d.png" \
            -compose multiply -composite -alpha off -colorspace gray \
            -format '%[fx:round(mean*w*h)]' info: 2>/dev/null)
      fi
      case "$differ" in
         '' | *[!0-9]*) ;;
         *)
            if [ "$differ" -lt "$best_pixels" ]; then
               best=$k
               best_pixels=$differ
            fi
            ;;
      esac
      k=$((k + 1))
   done
   rm -f "$CHECK_DIR/dm-shift-b.png" "$CHECK_DIR/dm-shift-c.png" "$CHECK_DIR/dm-shift-d.png"
   [ -n "$best" ] && echo "$best"
   return 0
}

# The pixels of diff picture $2 (check_list_diff's) outside those that
# changed by themselves in diff picture $1.
check_dm_list_changed() {
   magick "$1" -morphology Dilate Square:6 -negate "$2" \
      -compose multiply -composite -alpha off -colorspace gray \
      -format '%[fx:round(mean*w*h)]' info: 2>/dev/null
}

# Retakes picture $1-c.png until the hover look the wheel's pointer left on
# a row is gone, 3 s at most: at a load of 85 to 95 Discord had not drawn
# the row without it 300 ms after the pointer left, and the check counted
# that row (1244 pixels) as the list scrolling, with the ring on the last
# DM and the list at its end (task B116). Gone means that the list looks as
# in $1-b.png, before the wheel, but for what changes by itself
# ($1-self.png): two pictures alike could both show the hover, and an
# animated nameplate on the hovered row made none alike (task T149). Moves
# the pointer again each time, in case Discord missed that it left.
check_dm_list_hover_gone() {
   tries=0
   while [ "$tries" -lt 6 ]; do
      check_list_diff "$1-b.png" "$1-c.png" "$1-c-moved.png" || break
      still=$(check_dm_list_changed "$1-self.png" "$1-c-moved.png")
      case "$still" in
         '' | *[!0-9]*) break ;;
      esac
      [ "$still" -lt 100 ] && break
      check_pointer move $((CHECK_W - 2 - tries % 2)) 2 >/dev/null 2>&1
      sleep 0.5
      grim -g "$CHECK_DM_LIST" "$1-c2.png" 2>/dev/null || break
      mv -f "$1-c2.png" "$1-c.png"
      tries=$((tries + 1))
   done
   rm -f "$1-c2.png" "$1-c-moved.png"
}

# Adds to $1, a picture of what changes by itself in the DM list, the row
# under the wheel's pointer: 44 pixels either way hold it wherever the
# pointer is on it, and $CHECK_DM_END_SLACK more where the list moved by its
# padding. The rows above and below stay to show a list that scrolled.
check_dm_list_leave_row() {
   list_at=${CHECK_DM_LIST%% *}
   row_y=$((CHECK_DM_LIST_Y - ${list_at#*,}))
   row_half=$((44 + CHECK_DM_END_SLACK))
   magick "$1" -alpha off -fill white \
      -draw "rectangle 0,$((row_y - row_half)) 9999,$((row_y + row_half))" "$1" 2>/dev/null
}

# Fails unless the DM list is at its end: three notches of the wheel ($1:
# wheel for down, wheelup for up) over it move fewer than
# $CHECK_RING_PIXELS pixels, leaving out those that change by themselves in
# the second before (an animated avatar or emoji in the list), or move its
# rows no more than its padding ($CHECK_DM_END_SLACK pixels), which leaves
# the end row in full view. A scroll moves every row. The pointer rests in
# the window's top right corner for the pictures, so no row shows its hover
# look, and goes over the list only for the wheel. When a hover look stays on
# the row the wheel's pointer was on, that row is left out.
check_dm_list_at_end() {
   way="$1"
   what="$2"
   shots="$CHECK_DIR/dm-end"
   check_pointer move $((CHECK_W - 2)) 2 wait 300 >/dev/null 2>&1
   grim -g "$CHECK_DM_LIST" "$shots-a.png" 2>/dev/null
   sleep 1
   grim -g "$CHECK_DM_LIST" "$shots-b.png" 2>/dev/null
   check_pointer move "$CHECK_DM_LIST_X" "$CHECK_DM_LIST_Y" wait 500 || {
      check_fail "the virtual pointer could not move for '$what'"
      return 1
   }
   check_pointer "$way" 3 wait 800 || {
      check_fail "the virtual pointer could not scroll for '$what'"
      return 1
   }
   check_pointer move $((CHECK_W - 2)) 2 wait 300 >/dev/null 2>&1
   grim -g "$CHECK_DM_LIST" "$shots-c.png" 2>/dev/null
   pixels=error
   if check_list_diff "$shots-a.png" "$shots-b.png" "$shots-self.png"; then
      check_dm_list_hover_gone "$shots"
      if check_list_diff "$shots-b.png" "$shots-c.png" "$shots-moved.png"; then
         pixels=$(check_dm_list_changed "$shots-self.png" "$shots-moved.png")
         case "$pixels" in
            '' | *[!0-9]*) ;;
            *)
               # A hover that stayed (task T149): count the other rows.
               if [ "$pixels" -ge "$CHECK_RING_PIXELS" ] && check_dm_list_leave_row "$shots-self.png"; then
                  all_pixels=$pixels
                  pixels=$(check_dm_list_changed "$shots-self.png" "$shots-moved.png")
                  echo "   $all_pixels pixels changed, ${pixels:-?} of them outside the row under the wheel's pointer (its hover look can stay)"
               fi
               ;;
         esac
      fi
   fi
   shift_px=""
   case "$pixels" in
      '' | *[!0-9]*) ;;
      *)
         if [ "$pixels" -ge "$CHECK_RING_PIXELS" ]; then
            magick "$shots-self.png" -morphology Dilate Square:6 -negate "$shots-keep.png" 2>/dev/null
            shift_px=$(check_dm_list_shift "$shots-b.png" "$shots-c.png" "$way" "$shots-keep.png")
         fi
         ;;
   esac
   if [ -z "$shift_px" ] && [ "$pixels" != error ] && [ "${pixels:-0}" -ge "$CHECK_RING_PIXELS" ] 2>/dev/null; then
      # Kept to look at: what the wheel moved (task B83).
      for shot in a b c moved; do
         cp -f "$shots-$shot.png" "$SHOT_DIR/dm-end-$way-$shot.png" 2>/dev/null
      done
   fi
   for shot in a b c self moved keep; do
      rm -f "$shots-$shot.png"
   done
   case "$pixels" in
      '' | *[!0-9]*)
         check_fail "could not take or compare the DM list pictures for '$what' (grim, magick)"
         return 1
         ;;
   esac
   if [ -n "$shift_px" ]; then
      echo "   the wheel moved the DM list's rows only $shift_px pixels ($pixels pixels changed): its padding, the end row shows"
      return 0
   fi
   if [ "$pixels" -ge "$CHECK_RING_PIXELS" ]; then
      check_fail "'$what': the wheel still scrolled the DM list ($pixels pixels moved, more than its $CHECK_DM_END_SLACK pixels of padding), so the ring is not on its end row"
      return 1
   fi
   echo "   the wheel scrolls the DM list no further ($pixels pixels moved): it shows its end"
}

# Puts the DM list on a known row before its jumps: Friends open and
# ringed, with the list at its top. The servers pane's Return reopens the DM
# that was open last, and a run that stopped after "Return after G" left the
# list's last DM open: G then moved no ring and its Return opened nothing new
# (task T21). g g (unchecked: from Friends it moves nothing) rings Friends
# and Return opens it, so G has rows to walk and its Return a DM to open.
# Not the first DM: after j's opened it, G under load (about 50 on 16
# cores) stopped with the last DM flush at the list's bottom edge, and the
# wheel then scrolled the list further than check_dm_list_at_end allows;
# from Friends it passed at the same load.
check_dm_list_start() {
   check_walk_step "g g in the DM list: the ring goes to Friends (unchecked)" -k g -k g || return 1
   # Unchecked title: Friends is open already when the check's first
   # channel was a server's (see check_dm_open).
   check_bare_return_pane channels
   check_step "Return: Friends opens, so G has rows to walk" -k Return || return 1
   # The title must name Friends (as check-look.sh matches it), not only
   # name no @: the last DM is often a group DM, whose title names no @.
   case "$(check_title)" in
      Friends*) ;;
      *)
         check_fail "g g and Return in the DM list did not open Friends"
         return 1
         ;;
   esac
   # Unchecked bar: the G after it checks the ring moves.
   check_step "2: the channels pane (the DM list), for G" -k 2
}

# j, j, G, g g as the first keys in the DM list since Discord started (task
# B185): g g must go by the wheel. It walked batches of Ups, which made
# Discord panic (B115), until vimcord knew the list's first row.
check_dm_list_first_gg() {
   check_step "j: the DM list's next channel opens, before any g g" -k j || return 1
   check_step "j: and the next" -k j || return 1
   check_walk_step "G after j j in the DM list" -M shift -k g -m shift || return 1
   wheeled=$(check_log_count 'walked Up by the wheel.*the ring is on the first row')
   check_walk_step "the first g g in the DM list, after j j G" -k g -k g || return 1
   if [ "$(check_log_count 'walked Up by the wheel.*the ring is on the first row')" -le "$wheeled" ]; then
      check_fail "the first g g in the DM list did not go by the wheel to the first row"
      return 1
   fi
   echo "   g g went by the wheel and the ring is on the first row"
}

# G, g g and Ctrl-d in the DM list (tasks B74, B75). Discord's jump lands
# on the DM list itself, not on a row, and its End and Home ring rows it
# has not drawn: vimcord rings a row with Shift+Tab and Tab, then steps the
# ring with Downs and Ups. G must ring the last DM with the list scrolled
# to its bottom (the wheel scrolls it no further down than its padding) and
# Return must open it; g g must ring
# Friends with the list at its top; Ctrl-d must move the ring and Return
# open that DM. Starts in the channels pane just picked, before the holds,
# and ends there, on the DM Ctrl-d opened. The Tabs ring the row Discord last
# ringed in the list, and none when that row is scrolled out of view (after
# the holds' opens scrolled the list): then these keys move nothing.
check_dm_list_jumps() {
   check_dm_list_start || return 1
   check_list_ring_moves --walk "G in the DM list: the ring goes to the last DM" -M shift -k g -m shift || return 1
   check_dm_list_at_end wheel "G in the DM list" || return 1
   check_bare_return_pane channels
   check_title_changes "Return after G in the DM list: the last DM opens" -k Return || return 1
   check_bar_changes "2: the channels pane (the DM list)" -k 2 || return 1
   check_list_ring_moves --walk "g g in the DM list: the ring goes to Friends" -k g -k g || return 1
   check_dm_list_at_end wheelup "g g in the DM list" || return 1
   check_list_ring_moves "Ctrl-d in the DM list: the ring goes down half the list" -M ctrl -k d -m ctrl || return 1
   check_bare_return_pane channels
   check_title_changes "Return after Ctrl-d in the DM list: that DM opens" -k Return || return 1
   check_bar_changes "2: the channels pane (the DM list), for the holds" -k 2 || return 1
}

# G in the DM list after the channels pane's holds (task B79): their opens
# scroll the list, which can take the row Discord rang last, where its Tab
# enters the list, out of view; with no row rung, G moved nothing. vimcord
# scrolls the DM list back to where its ring keys left the ring, through
# the runtime's scroll-at, which works from Discord's start with no wheel
# over the chat first (task F52): the list_hold area wheels only the DM
# list, and only after its first G. The holds open a DM or two at times
# (each repeat waits for the open before), which leaves Ctrl-d's row in
# view, so the wheel then takes it out of view: 10 notches down the DM
# list, as B79's probe 4 did with 7. Fails when vimcord logged that it
# could not scroll the list for its ring since the area began, or never
# logged that it did.
check_dm_list_after_holds() {
   check_pointer move "$CHECK_DM_LIST_X" "$CHECK_DM_LIST_Y" wait 300 wheel 10 wait 800 \
      move $((CHECK_W - 2)) 2 wait 300 || {
      check_fail "the virtual pointer could not wheel the DM list before G after the holds"
      return 1
   }
   check_list_ring_moves --walk "G in the DM list after the holds: the ring goes to the last DM" -M shift -k g -m shift || return 1
   check_dm_list_at_end wheel "G in the DM list after the holds" || return 1
   check_bare_return_pane channels
   check_title_changes "Return after G in the DM list after the holds: the last DM opens" -k Return || return 1
   check_bar_changes "2: the channels pane (the DM list) after the holds' G" -k 2 || return 1
   check_ring_scrolls || return 1
}

# How many lines of the log hold $1.
check_log_count() {
   # grep -c exits 1 when it counts none, which set -e would stop on.
   count=$(grep -a -c -- "$1" "$LOG" 2>/dev/null || true)
   echo "${count:-0}"
}

# Fails unless every scroll of the DM list for its ring (vimcord's
# scroll-at before its focus jump) since check_list_hold_steps began worked,
# and there was one.
check_ring_scrolls() {
   refused=$(($(check_log_count 'cannot scroll the channel list') - CHECK_RING_REFUSED))
   scrolled=$(($(check_log_count 'scrolling the channel list to its') - CHECK_RING_SCROLLED))
   echo "   ring scrolls of the DM list: $scrolled scrolled, $refused refused"
   if [ "$refused" -gt 0 ]; then
      grep -a 'cannot scroll the channel list' "$LOG" | tail -n 1 | cut -c1-200
      check_fail "vimcord could not scroll the DM list for its ring $refused times (scroll-at refused)"
      return 1
   fi
   tops=$(($(check_log_count 'scrolling the channel list to its Top for its ring') - CHECK_RING_TOPS))
   if [ "$scrolled" -lt 1 ] || [ "$tops" -lt 1 ]; then
      check_fail "vimcord never scrolled the DM list to its Top for its ring ($scrolled scrolls)"
      return 1
   fi
}

# In the servers pane a held j moves the ring down and a held k back up,
# to the top row, Discord's home (the DMs), which Return opens: the DM list
# is long enough to hold j in, where a server may have three text channels.
# check_open_server then opens a server, whose channel list the jumps are
# checked in.
check_list_hold_steps() {
   check_bare_return_learn
   # The ring scrolls' log lines so far, for check_ring_scrolls.
   CHECK_RING_REFUSED=$(check_log_count 'cannot scroll the channel list')
   CHECK_RING_SCROLLED=$(check_log_count 'scrolling the channel list to its')
   CHECK_RING_TOPS=$(check_log_count 'scrolling the channel list to its Top for its ring')
   # Keys repeat as Omarchy sets them (40 a second after 250 ms), not at
   # sway's 25 after 600 ms; set back after.
   swaymsg -q 'input type:keyboard repeat_rate 40' 2>/dev/null
   swaymsg -q 'input type:keyboard repeat_delay 250' 2>/dev/null
   check_bar_changes "1: the servers pane, for a held j" -k 1 || exit 1
   # The key repeats about 70 times in 2 s; the screenshots, each tens of
   # ms, catch 15 to 19 moves of the ring, and fewer than 12 is a list held
   # back. The ring stopped at release (0 ms after) in every run; a poll
   # every 50 ms plus a screenshot gives the 150 ms bound. What the server
   # list changes by itself is left out, learned with the ring still before
   # each hold.
   check_strip_learn
   check_hold_key j "hold j for 2 s in the servers pane: the ring keeps up" check_servers_strip 150 12
   # The list is short (about 12 rows): each hold takes the ring to its end
   # well before release, which G and g g after it then leave as it is.
   check_hold_at_end "G after the held j: the ring is on the last row already" -M shift -k g -m shift || exit 1
   check_strip_learn
   check_hold_key k "hold k for 2 s in the servers pane: the ring keeps up" check_servers_strip 150 12
   check_hold_at_end "g g after the held k: the ring is on the first row already" -k g -k g || exit 1
   check_strip_forget
   check_pane_jumps "servers"
   check_bare_return_pane servers
   check_title_note "Return: the top row (the DMs) opens" -k Return || exit 1
   check_bar_changes "2: the channels pane (the DM list), for a held j" -k 2 || exit 1
   # Before the holds: their opens scroll the DM list, which can take the
   # row Discord keeps for its Tab out of view (see check_dm_list_jumps).
   # And before check_dm_open: G's Return opens the last DM, often a group
   # DM, whose title names no @; Ctrl-d's Return opens one near the top.
   check_dm_list_first_gg || exit 1
   check_dm_list_jumps || exit 1
   check_dm_open || exit 1
   # Each change is a channel drawn: the chat's header names it. Discord
   # gives up drawing a channel when the next opens within about 210 ms, and
   # vimcord opens one per key repeat (task B73, which dropped B65a's 250 ms
   # pacing): Discord may draw the chat once or not at all while the key is
   # held, then after it is let go. The person accepted that, so this is a
   # measure and never fails. The header's status dot fills over about
   # 300 ms after each open, so what it says is draws (a header change after
   # a window title change), and the opens after release by the window
   # title, which changes once per open (task T17).
   check_chat_header_find
   check_hold_key j "hold j for 2 s in the channels pane: how often the chat draws" check_chat_header note 0 check_title_sum
   check_chat_header_find
   check_hold_key k "hold k for 2 s in the channels pane: how often the chat draws" check_chat_header note 0 check_title_sum
   check_dm_list_after_holds || exit 1
   check_bar_changes "Escape: back to the messages pane" -k Escape || exit 1
   check_list_hold_server
   swaymsg -q 'input type:keyboard repeat_rate 25' 2>/dev/null
   swaymsg -q 'input type:keyboard repeat_delay 600' 2>/dev/null
}

# list_hold's last steps, in a server: check_open_server opens one, and the
# jumps run in its channels pane. Either channel opened can be a honeypot
# (task B110): check_honeypot_leave then opens another channel, in a server
# all the same, before 2 (whose message box can have Discord's focus) and
# before the jumps, after which 2 picks the channels pane again.
check_list_hold_server() {
   check_open_server || exit 1
   check_honeypot_leave
   # After j opens a channel the message box has Discord's focus: G must
   # put it back in the list first.
   check_bar_changes "2: the channels pane (a server's list)" -k 2 || exit 1
   j_from=$(check_title)
   check_title_note "j: the next channel opens, the message box takes the focus" -k j || exit 1
   # Under load the title changes late (task B118).
   check_honeypot_title_moved "$j_from" || true
   if check_honeypot_moved; then
      check_honeypot_leave
      check_bar_changes "2: the channels pane (the list of the channel opened instead)" -k 2 || exit 1
   fi
   check_pane_jumps "channels"
   check_bar_changes "Escape: back to the messages pane" -k Escape || exit 1
}
