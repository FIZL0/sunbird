# shellcheck shell=sh
# vimcord-check's steps for j and k in the DM list when Discord has
# restored the last DM (task B81): 1, Return reopens the DM that was open
# there and 2 rings its row; each j must then open the next DM (one row
# down, the open row's look moves) and stay in the channels pane, and k the
# one before. B81 was reported from a probe where the first j left pane 2
# for pane 3 and later keys were typed into the message box: that probe sent
# keys with a plain wtype, which put its first key (j) on Escape's evdev
# code. Keys sent with check_keys (WTYPE_US) do what they should. Sourced by
# vimcord-check.sh; run alone with VIMCORD_CHECK_AREAS=dm_ring.

# A checksum of the status bar's left part: the mode, the pane ("2
# channels") and its key hints. The right end names the open channel, which
# every j changes.
check_dm_ring_pane() {
   grim -g "0,$((CHECK_H - 20)) $((CHECK_W / 2))x20" - 2>/dev/null | cksum | cut -d ' ' -f 1
}

# Pictures of the DM list ($CHECK_DM_LIST, from check-list-hold.sh):
# $1-a.png, then $1-b.png a second later, for check_list_ring_pixels.
check_dm_ring_pair() {
   grim -g "$CHECK_DM_LIST" "$1-a.png" 2>/dev/null
   sleep 1
   grim -g "$CHECK_DM_LIST" "$1-b.png" 2>/dev/null
}

# The DM list's own bar for a moved open row (task T103). The list ring's
# CHECK_RING_PIXELS (1000) is too high here: moving the open row's look
# between two plain DM rows changes only 430 to 899 pixels (task T98), a move
# onto or off a row with a badge or the restored row 3600 to 12000. A
# timer's digit changing on the minute is about 100, so 300 still tells a
# moved row from none.
CHECK_DM_RING_PIXELS=300

# Fails unless key $2 (wtype commands after $1, what it is) opens another
# channel, moves the open row's look in the DM list (at least
# $CHECK_DM_RING_PIXELS pixels change there outside what changes by itself),
# and leaves the status bar's pane and mode as they were, so the pane is
# still the channels pane and the mode NORMAL: a key that fell to Escape
# moves the bar to "3 messages", one typed into the message box opens
# nothing and moves no row.
check_dm_ring_opens() {
   what="$1"
   shift
   bar=$(check_dm_ring_pane)
   title=$(check_title)
   check_dm_ring_pair "$CHECK_DIR/dm-ring-before"
   check_step "$what" "$@" || return 1
   check_dm_ring_pair "$CHECK_DIR/dm-ring-after"
   pixels=$(check_list_ring_pixels "$CHECK_DIR/dm-ring-before" "$CHECK_DIR/dm-ring-after")
   for shot in before-a before-b before-self after-a after-b after-self after-moved; do
      rm -f "$CHECK_DIR/dm-ring-$shot.png"
   done
   if [ "$title" = "$(check_title)" ]; then
      check_fail "'$what' left the window title as it was: no DM opened"
      return 1
   fi
   if [ "$bar" != "$(check_dm_ring_pane)" ]; then
      check_fail "'$what' changed the status bar: vimcord left the channels pane or NORMAL"
      return 1
   fi
   case "$pixels" in
      '' | *[!0-9]*)
         check_fail "could not take or compare the DM list pictures for '$what' (grim, magick)"
         return 1
         ;;
   esac
   if [ "$pixels" -lt "$CHECK_DM_RING_PIXELS" ]; then
      check_fail "'$what' changed $pixels pixels of the DM list (at least $CHECK_DM_RING_PIXELS): no row moved"
      return 1
   fi
   echo "   title changed, still the channels pane, $pixels pixels of the DM list moved"
}

check_dm_ring_steps() {
   check_bare_return_learn
   check_bar_changes "1: the servers pane" -k 1 || exit 1
   # 1 rings a server's row, not the DMs, when the server list is scrolled
   # down, as at a start in a server low in the list (task B168). Unchecked:
   # with the list at its top the ring is on the DMs already, so nothing
   # moves.
   check_step "g g: the ring goes to the top row (the DMs)" -k g -k g || exit 1
   check_bare_return_pane servers
   check_step "Return: the top row (the DMs) opens" -k Return || exit 1
   check_bar_changes "2: the channels pane (the DM list)" -k 2 || exit 1
   check_dm_open || exit 1
   # The DM just opened is the one Discord keeps for its home: 1, Return
   # restores it, as at a start where Discord reopened the last DM.
   check_bar_changes "1: the servers pane, to restore the open DM" -k 1 || exit 1
   check_bare_return_pane servers
   check_step "Return: the DMs open on the DM that was open" -k Return || exit 1
   case "$(check_title)" in
      "@"*) ;;
      *)
         check_fail "1, Return did not restore a DM (the title names none)"
         exit 1
         ;;
   esac
   check_bar_changes "2: the channels pane, the open DM's row rung" -k 2 || exit 1
   check_dm_ring_opens "j after 2: the next DM opens, one row down" -k j || exit 1
   check_dm_ring_opens "j again: the DM after it opens" -k j || exit 1
   check_dm_ring_opens "k: back one DM" -k k || exit 1
   # Still the channels pane, so the bar's pane must stay.
   bar=$(check_dm_ring_pane)
   check_step "2: the channels pane again" -k 2 || exit 1
   if [ "$bar" != "$(check_dm_ring_pane)" ]; then
      check_fail "'2' in the channels pane changed the bar's pane or mode"
      exit 1
   fi
   check_dm_ring_opens "k after 2: back to the DM restored at the start" -k k || exit 1
   # Five more rows down, so that at least one move is likely between two
   # plain DM rows (no badge, not the restored row): the smallest move, 430
   # to 899 pixels in task T107's runs, which CHECK_DM_RING_PIXELS must still
   # catch. Which move that is depends on the DM order and on which DM
   # Discord restored.
   check_dm_ring_opens "j: one row down from the restored DM" -k j || exit 1
   check_dm_ring_opens "j: two rows down" -k j || exit 1
   check_dm_ring_opens "j: three rows down" -k j || exit 1
   check_dm_ring_opens "j: four rows down" -k j || exit 1
   check_dm_ring_opens "j: five rows down" -k j || exit 1
   check_dm_ring_opens "k: back to four rows down" -k k || exit 1
   check_bar_changes "Escape: back to the messages pane" -k Escape || exit 1
}
