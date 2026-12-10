# shellcheck shell=sh
# vimcord-check's steps for Return (open) on a message's image or video: it
# opens Phoenix's own media viewer full size (the log says so and the screen
# changes, and the step's screenshot shows it), and Escape closes it. From the
# newest message it walks up with k, pressing Return on each message, until
# one opens the viewer, up to VIMCORD_CHECK_OPEN_TRIES messages (default 15);
# with no image or video among them it says so and skips. Return on a message
# with only a link would open the browser: vimcord-check puts a stand-in
# xdg-open first on Discord's PATH ($CHECK_DIR/bin), which only counts the
# calls, so no browser opens and no link is printed. Return in NORMAL never
# reaches Discord, so no draft is sent. Sourced by vimcord-check.sh.

# How many lines the log has now.
check_open_lines() {
   wc -l <"$LOG" 2>/dev/null || echo 0
}

# The log's lines after line $1.
check_open_since() {
   tail -n "+$(($1 + 1))" "$LOG" 2>/dev/null
}

# A checksum of the channel list down the window's left. The media viewer
# covers the whole window and dims it; a toast or a scrolled message list
# leaves it as it was. grim takes a region or an output, not both; the
# headless sway has one output.
check_open_side() {
   grim -g "80,130 280x540" - 2>/dev/null | cksum | cut -d ' ' -f 1
}

check_open_steps() {
   check_step "G: the cursor on the newest message" -M shift -k g -m shift -s 300 || exit 1
   tries="${VIMCORD_CHECK_OPEN_TRIES:-15}"
   n=0
   while [ "$n" -lt "$tries" ]; do
      n=$((n + 1))
      lines=$(check_open_lines)
      side=$(check_open_side)
      check_step "Return: open the message's image or video ($n)" -k Return || exit 1
      if check_open_since "$lines" | grep -q 'cannot open the media viewer'; then
         check_fail "Return found an image or video but the media viewer did not open (log: $LOG)"
         check_open_since "$lines" | grep -n 'media viewer' | tail -n 5 | cut -c 1-300 >&2
         return
      fi
      if check_open_since "$lines" | grep -q 'media viewer: opened on message'; then
         echo "   the log says the media viewer opened"
         if [ "$side" = "$(check_open_side)" ]; then
            check_fail "Return left the channel list as it was: no media viewer over the window"
         else
            echo "   the media viewer covers the window"
         fi
         check_step "Escape: the media viewer closed" -k Escape || exit 1
         if [ "$side" = "$(check_open_side)" ]; then
            echo "   the channel list shows again"
         else
            check_fail "Escape left the channel list covered: the media viewer did not close"
         fi
         return
      fi
      check_step "k: the cursor on the message above" -k k || exit 1
   done
   echo "   SKIP: none of the last $tries messages has an image or video to open"
}
