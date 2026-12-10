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
   grim -g "0,$((CHECK_H - 20)) 640x20" - 2>/dev/null | cksum | cut -d ' ' -f 1
}

# Fails unless key $2 (wtype commands after $1, what it is) opens another
# channel and leaves the status bar's pane and mode as they were, so the
# pane is still the channels pane and the mode NORMAL: a key that fell to
# Escape moves the bar to "3 messages", one typed into the message box
# opens nothing.
check_dm_ring_opens() {
   what="$1"
   shift
   bar=$(check_dm_ring_pane)
   check_title_changes "$what" "$@" || return 1
   if [ "$bar" != "$(check_dm_ring_pane)" ]; then
      check_fail "'$what' changed the status bar: vimcord left the channels pane or NORMAL"
      return 1
   fi
   echo "   status bar unchanged: still the channels pane"
}

check_dm_ring_steps() {
   check_bar_changes "1: the servers pane" -k 1 || exit 1
   check_step "Return: the top row (the DMs) opens" -k Return || exit 1
   check_bar_changes "2: the channels pane (the DM list)" -k 2 || exit 1
   check_dm_open || exit 1
   # The DM just opened is the one Discord keeps for its home: 1, Return
   # restores it, as at a start where Discord reopened the last DM.
   check_bar_changes "1: the servers pane, to restore the open DM" -k 1 || exit 1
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
   # Still the channels pane, so the bar stays: unchecked.
   check_step "2: the channels pane again" -k 2 || exit 1
   check_dm_ring_opens "k after 2: back to the DM restored at the start" -k k || exit 1
   check_bar_changes "Escape: back to the messages pane" -k Escape || exit 1
}
