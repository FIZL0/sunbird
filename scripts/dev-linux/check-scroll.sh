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
   for frame in $frames; do
      if [ "$frame" != "$last" ]; then
         CHANGES=$((CHANGES + 1))
         last=$frame
      fi
   done
   echo "   $n frames, $CHANGES changes"
}

# Says whether a page scroll jumped or glided, and fails when it did not
# move the list. The first frames after a jump already show the list a page
# on; a glide passes through frames between, each a change. vimcord holds
# the no-page-glide tweak, so a glide fails; its frames stay in SHOT_DIR.
check_list_jumps() {
   what="$1"
   shift
   echo "-- $what"
   check_list_frames "$what" "$@" || return 1
   check_snap "$what"
   tag=$(printf '%s' "$what" | tr -c 'A-Za-z0-9' '_')
   if [ "$CHANGES" -eq 0 ]; then
      check_fail "'$what' did not scroll the messages"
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
         check_fail "'$paged' changed the list $moved times, but the list also moves with no key pressed, so a glide cannot be told from an animation ($frames_of in $SHOT_DIR)"
      fi
      what=$paged
   else
      echo "   jumped"
      rm -f "$SHOT_DIR/jump-$tag"-*.png
   fi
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

# Holding k must scroll on past the page one k press scrolls (task B12):
# from the newest message, the list one k leaves is compared with the list
# k held for 1.5 s leaves. Without key repeat both show the same page.
check_hold_k() {
   echo "-- k held for 1.5 s scrolls past one page"
   check_step "G: to the newest message" -M shift -k g -m shift || return 1
   newest=$(check_list)
   check_step "k once" -k k || return 1
   one=$(check_list)
   check_step "G: back to the newest message" -M shift -k g -m shift || return 1
   check_step "k held" -P k -s 1500 -p k || return 1
   held=$(check_list)
   if [ "$one" = "$newest" ]; then
      check_fail "one k did not scroll the messages"
   elif [ "$held" = "$one" ]; then
      check_fail "k held scrolled only as far as one k"
   elif [ "$held" = "$newest" ]; then
      check_fail "k held did not scroll the messages"
   else
      echo "   held k scrolled past one page"
   fi
}

check_scroll_steps() {
   # Starts at the newest message: k scrolls up first, j back down.
   check_screen_changes "k" -k k -k k -k k || exit 1
   check_screen_changes "j" -k j -k j -k j || exit 1
   check_screen_changes "gg" -k g -k g || exit 1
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
