# shellcheck shell=sh
# vimcord-check's steps for the message box and the modes (NORMAL, INSERT).
# Sourced by vimcord-check.sh.

# Left on the clipboard before the message box is read: Discord copies
# nothing when nothing is selected, so reading it back means no text there.
CHECK_BOX_MARK="vimcord-check: nothing in the box"

# Whether the message box holds text, a draft of the person's (task B158):
# returns 0 when it does, 1 when it reads empty, 2 when it cannot be read.
# Only the letter on each side of the caret is selected and copied, one at a
# time, and nothing stays selected after: a letter typed next replaces
# nothing. It says nothing of what it read. An attached file is not seen.
check_box_has_text() {
   if ! command -v wl-copy >/dev/null 2>&1 || ! command -v wl-paste >/dev/null 2>&1; then
      check_fail "needs wl-copy and wl-paste to see whether the message box holds a draft"
      return 2
   fi
   if ! wl-copy "$CHECK_BOX_MARK" 9>&-; then
      check_fail "could not mark the clipboard to read the message box"
      return 2
   fi
   if ! check_keys -k i -s 300 -M shift -k Left -m shift -M ctrl -k c -m ctrl -s 200 \
      -M shift -k Right -m shift -M ctrl -k c -m ctrl -s 200 -k Left -k Escape; then
      check_fail "wtype could not send the keys that read the message box"
      return 2
   fi
   sleep 0.5
   check_alive "reading the message box" || return 2
   [ "$(check_clipboard)" != "$CHECK_BOX_MARK" ]
}

# In INSERT with a q just typed: whether the q reads back from the message
# box. When it does not, an empty read before it proves nothing.
check_box_reads_q() {
   wl-copy "$CHECK_BOX_MARK" 9>&- || return 1
   check_keys -M shift -k Left -m shift -M ctrl -k c -m ctrl -s 200 -k Right || return 1
   sleep 0.5
   [ "$(check_clipboard)" = q ]
}

# Whether the open place has a message box the check may type in: it holds no
# text, i and q must change the box's area, and deleting the q must bring it
# back (task B14: an announcements channel has a Follow bar there, where
# typing changes nothing). An area that changes by itself (more than a
# blinking cursor's two looks) is no box. The q is never sent. It is deleted
# with one BackSpace, never Ctrl+A: a draft that was not seen stays whole.
check_box_probe() {
   echo "-- i q: does this place have a message box?"
   before=$(check_box_shots)
   if [ "$(echo "$before" | sort -u | wc -l)" -gt 2 ]; then
      echo "   the box's area changes by itself"
      return 1
   fi
   has_text=0
   check_box_has_text || has_text=$?
   case $has_text in
      0)
         echo "   the box holds text (a draft?): left as it is"
         return 1
         ;;
      2) return 2 ;;
   esac
   if ! check_keys -k i -k q -s 300; then
      check_fail "wtype could not send 'i q'"
      return 2
   fi
   sleep 1
   after=$(check_box_shots)
   reads_q=0
   check_box_reads_q || reads_q=1
   check_keys -k BackSpace -s 300 -k Escape || return 2
   sleep 1
   check_alive "i q" || return 2
   check_shots_meet "$before" "$after" && return 1
   if [ "$reads_q" -ne 0 ]; then
      echo "   the q did not read back, so whether the box held a draft cannot be told"
      return 1
   fi
   check_shots_meet "$before" "$(check_box_shots)" || return 1
   # wtype's Shift can get lost on its way (check-insert-keys.sh), and a
   # draft then reads as empty: with the q gone, the box must read empty again.
   has_text=0
   check_box_has_text || has_text=$?
   case $has_text in
      0)
         echo "   the box holds text after all (a draft?): left as it is"
         return 1
         ;;
      2) return 2 ;;
   esac
}

# Leaves Discord in a place with an empty message box: the open channel,
# else your DMs (Space `), else the next place (J), at most 10 tries. Opening a place
# sends nothing. Space ` can land on Friends, five places (Friends, Message
# Requests, Nitro, Shop, Quests) above the first DM, so it takes up to 6 J.
check_box_place() {
   for try in 1 2 3 4 5 6 7 8 9 10; do
      # dev-linux.sh runs under set -e: keep the probe's answer, not exit.
      found=0
      # Never i q in a server's honeypot channel (task B109): a J can open
      # one; the walk moves on from it as from a place with no box.
      none="no message box to use"
      # Under load the title changes late (task B117): read before it
      # did, it names the place before, and a honeypot passes as safe. A
      # move whose title never changes fails the walk: the place open
      # cannot be named, so no i q.
      if [ "$try" -gt 1 ] && ! check_honeypot_title_moved "$was"; then
         check_fail "'$moved' left the window title as it was, so the place it opened could not be checked for a honeypot"
         return 1
      fi
      if check_honeypot_moved; then
         found=1
         none="not probed"
      else
         check_box_probe || found=$?
      fi
      case $found in
         0)
            echo "   it has one"
            check_snap "a place with a message box"
            return 0
            ;;
         2) return 1 ;;
      esac
      # No move after the last probe: nothing would look at that place.
      if [ "$try" -eq 10 ]; then
         break
      elif [ "$try" -eq 1 ]; then
         echo "   $none; trying your DMs"
         was=$(check_title)
         moved="Space \`"
         check_step "Space \`: to your DMs" -k space -k grave -s 1500 || return 1
      else
         echo "   $none; trying the next place"
         was=$(check_title)
         moved="J"
         check_step "J: try the next place" -M shift -k j -m shift -s 1500 || return 1
      fi
   done
   check_fail "no place of 10 had an empty message box to type in"
   return 1
}

# The message list's middle (left of the member list, above the box), cut
# into bands 40 px high.
CHECK_BANDS_AT="340,90"
CHECK_BANDS_W=560
CHECK_BANDS_H=480
CHECK_BAND=40

# One line: a checksum per band of the list's middle now, or "no-grab" when
# grim could not take it.
check_band_sums() {
   grab="$SHOT_DIR/bands.ppm"
   if ! grim -t ppm -g "$CHECK_BANDS_AT ${CHECK_BANDS_W}x$CHECK_BANDS_H" "$grab" 2>/dev/null; then
      echo "no-grab"
      return 0
   fi
   row=$((CHECK_BANDS_W * 3))
   # The pixels end the file; what comes before them is the PPM header.
   head_len=$(($(wc -c <"$grab") - row * CHECK_BANDS_H))
   sums=""
   band=0
   while [ "$band" -lt $((CHECK_BANDS_H / CHECK_BAND)) ]; do
      sum=$(tail -c +$((head_len + 1 + band * CHECK_BAND * row)) "$grab" \
         | head -c $((CHECK_BAND * row)) | cksum | cut -d ' ' -f 1)
      sums="$sums $sum"
      band=$((band + 1))
   done
   rm -f "$grab"
   echo "$sums"
}

# Fails when the keys move the message list. Bands that change with no key
# pressed (task B14: a GIF or an animated emoji in view) are left out; the
# rest must stay as they were. Fails too when every band changes by itself.
check_list_put() {
   what="$1"
   shift
   before=""
   for _ in 1 2 3 4 5 6 7 8; do
      before="$before$(check_band_sums)
"
      sleep 0.2
   done
   check_step "$what" "$@" || return 1
   after=""
   for _ in 1 2 3 4 5 6 7 8; do
      after="$after$(check_band_sums)
"
      sleep 0.2
   done
   case "$before$after" in
      *no-grab*)
         check_fail "'$what': grim could not take the message list"
         return 0
         ;;
   esac
   first=$(echo "$before" | head -n 1)
   bands=$((CHECK_BANDS_H / CHECK_BAND))
   still=0
   moved=0
   band=1
   while [ "$band" -le "$bands" ]; do
      sum=$(echo "$first" | cut -d ' ' -f $((band + 1)))
      kinds=$(echo "$before" | grep -v '^$' | cut -d ' ' -f $((band + 1)) | sort -u | wc -l)
      # A band counts only when it holds still both before and after the
      # keys: one that starts moving later animates too slowly to tell.
      later=$(echo "$after" | grep -v '^$' | cut -d ' ' -f $((band + 1)) | sort -u)
      if [ "$kinds" -eq 1 ] && [ "$(echo "$later" | wc -l)" -eq 1 ]; then
         still=$((still + 1))
         if [ "$later" != "$sum" ]; then
            moved=$((moved + 1))
         fi
      fi
      band=$((band + 1))
   done
   if [ "$still" -eq 0 ]; then
      check_fail "'$what': every part of the message list moves with no key pressed, so whether it stayed put cannot be told"
   elif [ "$moved" -gt 0 ]; then
      check_fail "'$what' moved the message list ($moved of $still still bands changed)"
   else
      echo "   message list stayed put ($((bands - still)) of $bands bands animate and were left out)"
   fi
}

# How many looks the message box takes in 1.5 s: a checksum every 0.25 s,
# so two of them are half a second apart wherever a blink falls.
check_caret_looks() {
   for _ in 1 2 3 4 5 6 7; do
      grim -g "$CHECK_BOX" - 2>/dev/null | cksum | cut -d ' ' -f 1
      sleep 0.25
   done | sort -u | wc -l
}

# NORMAL hides the message box's caret, so the empty box holds still and
# does not look ready for typing; i (INSERT) blinks it again and Escape
# hides it (task F20).
check_caret_steps() {
   echo "-- NORMAL: the message box shows no blinking caret"
   looks=$(check_caret_looks)
   if [ "$looks" -eq 1 ]; then
      echo "   the box holds still"
   else
      check_fail "in NORMAL the message box took $looks looks in 1.5 s: its caret still blinks"
   fi
   check_step "i: INSERT shows the caret" -k i || return 1
   looks=$(check_caret_looks)
   if [ "$looks" -gt 1 ]; then
      echo "   the caret blinks"
   else
      check_fail "in INSERT the message box held still: no caret blinks"
   fi
   check_step "Escape: NORMAL hides the caret again" -k Escape || return 1
   looks=$(check_caret_looks)
   if [ "$looks" -eq 1 ]; then
      echo "   the box holds still"
   else
      check_fail "after Escape the message box took $looks looks in 1.5 s: its caret still blinks"
   fi
}

check_box_steps() {
   check_box_place || exit 1
   # The message box has focus now, as it has by default. With text in it,
   # NORMAL's keys must leave it alone: k must not open the last message to
   # edit, gg and G must not move the cursor, so x lands after abc. Look at
   # the screenshots: the status bar shows the mode, the box reads abcx.
   # Nothing is sent: no Return, and the box is emptied after, with one
   # BackSpace a letter typed: Ctrl+A could take a draft too (task B158).
   check_step "i abc Escape in the message box" -k i -k a -k b -k c -s 300 -k Escape || exit 1
   check_step "gg with text in the message box" -k g -k g || exit 1
   check_step "G with text in the message box" -M shift -k g -m shift || exit 1
   check_step "k with text in the message box" -k k || exit 1
   check_step "j with text in the message box" -k j || exit 1
   check_bar_changes "i: the status bar shows INSERT" -k i || exit 1
   check_bar_changes "x Escape: the box reads abcx, the bar NORMAL" -k x -s 300 -k Escape || exit 1
   check_bar_changes "g: the status bar shows g pending" -k g || exit 1
   check_bar_changes "j clears the pending g" -k j || exit 1
   # Space has the most next keys: on a narrow window (VIMCORD_CHECK_W) the
   # bar drops the last hints whole, and the open channel's name stays.
   check_bar_changes "Space: the status bar shows Space's next keys" -k space || exit 1
   check_bar_changes "j clears the pending Space" -k j || exit 1
   check_step "empty the message box" -k i -k BackSpace -k BackSpace -k BackSpace -k BackSpace -s 300 -k Escape || exit 1
   check_caret_steps || exit 1
   # NORMAL holds every printable key, bound or not, so none of them types
   # into the empty message box: the box stays as it was, whatever animates
   # in the messages above it. INSERT still types, and the box is emptied
   # again after. Never a message key here (plain x deletes the message
   # under the cursor, after a dialog). Not 1 to 4 either: they pick a pane,
   # and a list pane takes Discord's focus out of the message box.
   check_box_same "qwz567; X ! in NORMAL: the box stays empty" -k q -k w -k z -k 5 -k 6 -k 7 \
      -k semicolon -M shift -k x -k 1 -m shift || exit 1
   check_box_changes "i def: INSERT still types" -k i -k d -k e -k f || exit 1
   check_step "empty the message box again" -k BackSpace -k BackSpace -k BackSpace -s 300 -k Escape || exit 1
   # Escape after i only comes back to NORMAL: Discord's own Escape would
   # jump the scrolled-up message list back to the newest message. u scrolls
   # a page; k only moves the message cursor, and a list left at the newest
   # message moves when one arrives.
   check_step "u: scroll the messages up a page" -k u || exit 1
   check_list_put "i Escape after u: the message list stays put" -k i -s 300 -k Escape || exit 1
   check_step "d: back down a page" -k d || exit 1
}
