# shellcheck shell=sh
# vimcord-check's steps for Return (open) on a message's image or video: it
# opens Phoenix's own media viewer full size (the log says so and the screen
# changes, and the step's screenshot shows it), and Escape closes it. From the
# newest message it walks up with k, pressing Return on each message, until
# one has opened the viewer and one has opened a link, up to
# VIMCORD_CHECK_OPEN_TRIES messages (default 15); for what it did not find
# among them it says so and skips. Return on a message
# with only a link would open the browser: vimcord-check puts a stand-in
# xdg-open first on Discord's PATH ($CHECK_DIR/bin), which only counts the
# calls, so no browser opens and no link is printed. Return with no message
# cursor on screen is Discord's own Enter, which sends a draft (task B125), so
# each Return comes only after the message box read as empty
# (check-bare-return.sh). Sourced by vimcord-check.sh.

# How many lines the log has now.
check_open_lines() {
   wc -l <"$LOG" 2>/dev/null || echo 0
}

# The log's lines after line $1.
check_open_since() {
   tail -n "+$(($1 + 1))" "$LOG" 2>/dev/null
}

# Saves the channel list down the window's left to $1. The media viewer
# covers the whole window and dims it; a toast or a scrolled message list
# leaves it as it was. grim takes a region or an output, not both; the
# headless sway has one output.
check_open_side() {
   rm -f "$1"
   grim -g "80,130 280x540" "$1" 2>/dev/null
}

# Whether the pictures $1 and $2 of the channel list differ: prints yes when
# more than 1 in 20 of their pixels do, past a small fuzz, no when not, and
# error when a picture is missing or cannot be compared. An animated avatar
# or status dot changes a few hundred pixels, the viewer's dimming over 1 in
# 7 (a checksum failed on those animations). Without ImageMagick, any change
# counts.
check_open_differs() {
   if [ ! -s "$1" ] || [ ! -s "$2" ]; then
      echo error
   elif ! command -v magick >/dev/null 2>&1; then
      if [ "$(cksum <"$1" | cut -d ' ' -f 1)" != "$(cksum <"$2" | cut -d ' ' -f 1)" ]; then
         echo yes
      else
         echo no
      fi
   else
      pixels=$(magick compare -metric AE -fuzz 8% "$1" "$2" null: 2>&1 | cut -d ' ' -f 1)
      pixels="${pixels%.*}"
      case "$pixels" in
         '' | *[!0-9]*) echo error ;;
         *) if [ "$pixels" -gt 7560 ]; then echo yes; else echo no; fi ;;
      esac
   fi
}

# Presses Escape on the media viewer and fails when the channel list does
# not look as it did before Return. $1 names the step.
check_open_close() {
   check_step "$1" -k Escape || exit 1
   check_open_side "$CHECK_DIR/open-after.png"
   case "$(check_open_differs "$CHECK_DIR/open-before.png" "$CHECK_DIR/open-after.png")" in
      no) echo "   the channel list shows again" ;;
      yes)
         check_fail "Escape left the channel list covered: the media viewer did not close"
         return 1
         ;;
      *)
         check_fail "could not take or compare the pictures of the channel list (grim, magick)"
         return 1
         ;;
   esac
}

# How many links the stand-in xdg-open has opened.
check_open_links() {
   if [ -f "$CHECK_DIR/xdg-open.count" ]; then
      wc -l <"$CHECK_DIR/xdg-open.count"
   else
      echo 0
   fi
}

check_open_steps() {
   check_step "G: the cursor on the newest message" -M shift -k g -m shift -s 300 || exit 1
   tries="${VIMCORD_CHECK_OPEN_TRIES:-15}"
   n=0
   viewer=""
   link=""
   while [ "$n" -lt "$tries" ]; do
      n=$((n + 1))
      # Each time: a link to a channel may have opened one with a draft.
      check_bare_return_box
      lines=$(check_open_lines)
      links=$(check_open_links)
      check_open_side "$CHECK_DIR/open-before.png"
      check_step "Return: open the message's image, video or link ($n)" -k Return || exit 1
      if check_open_since "$lines" | grep -q 'cannot open the media viewer'; then
         check_fail "Return found an image or video but the media viewer did not open (log: $LOG)"
         check_open_since "$lines" | grep -n 'media viewer' | tail -n 5 | cut -c 1-300 >&2
         break
      fi
      # A message with only a link opens it with the stand-in xdg-open; a
      # refused or failed open is a fail.
      if check_open_since "$lines" | grep -q 'cannot open the link'; then
         check_fail "Return found a link but could not open it (log: $LOG)"
         check_open_since "$lines" | grep -n 'cannot open the link' | tail -n 3 | cut -c 1-200 >&2
         link=failed
      elif [ "$(check_open_links)" -gt "$links" ]; then
         echo "   the message's link opened (with the stand-in xdg-open)"
         link=opened
      fi
      if check_open_since "$lines" | grep -q 'media viewer: opened on message'; then
         echo "   the log says the media viewer opened"
         if [ -n "$viewer" ]; then
            # Seen once already: only close it and walk on to a link.
            check_open_close "Escape: close the media viewer again" || break
         else
            viewer=opened
            check_open_side "$CHECK_DIR/open-viewer.png"
            case "$(check_open_differs "$CHECK_DIR/open-before.png" "$CHECK_DIR/open-viewer.png")" in
               yes) echo "   the media viewer covers the window" ;;
               no) check_fail "Return left the channel list as it was: no media viewer over the window" ;;
               *) check_fail "could not take or compare the pictures of the channel list (grim, magick)" ;;
            esac
            check_open_close "Escape: the media viewer closed" || break
         fi
      fi
      if [ -n "$viewer" ] && [ -n "$link" ]; then
         break
      fi
      check_step "k: the cursor on the message above" -k k || exit 1
   done
   rm -f "$CHECK_DIR/open-before.png" "$CHECK_DIR/open-viewer.png" "$CHECK_DIR/open-after.png"
   [ -n "$viewer" ] || echo "   SKIP: none of the last $n messages has an image or video to open"
   [ -n "$link" ] || echo "   SKIP: none of the last $n messages has only a link to open"
}
