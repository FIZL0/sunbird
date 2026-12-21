# shellcheck shell=sh
# vimcord-check's steps for e (edit) on an older message of yours (task F55):
# it opens to edit in its row, though a newer one of yours is below it, and
# Escape cancels it. Run only when named (VIMCORD_CHECK_AREAS=edit), as the
# message is a real one: nothing is typed, Return is never pressed, and
# Discord's requests that change the account are dropped first (app-user.sh's
# guard; without it the area stops). Which messages are yours comes from two
# GETs of Discord's API; no text, name or ID is printed. Sourced by
# vimcord-check.sh, after check-message.sh, check-big-server-hold.sh and
# app-user.sh.

# How many of a channel's latest messages may be walked up to one of yours.
CHECK_EDIT_LATEST=25

# Whether channel $1 has two plain messages of yours among its latest: prints
# the ID of the second newest and a checksum of its text and edit time, or
# none, or an error.
check_edit_pick() {
   check_big_await '(async () => {
      const get = async path => (await phoenix.discord.get(path)).json();
      const me = (await get("/users/@me")).id;
      const latest = await get("/channels/'"$1"'/messages?limit='"$CHECK_EDIT_LATEST"'");
      const mine = latest.filter(m => m.author.id === me && (m.type === 0 || m.type === 19)
         && m.content && !m.message_snapshots && !m.poll);
      if (mine.length < 2) return "none";
      const text = mine[1].content + "|" + mine[1].edited_timestamp;
      let sum = 0;
      for (const c of text) sum = (sum * 31 + c.codePointAt(0)) % 4294967291;
      return mine[1].id + " " + sum;
   })().then(said => { globalThis.__vimcordBig = said; },
      e => { globalThis.__vimcordBig = "error " + e; }); 1' 30
}

# The open channel's ID, from the message link y l copies.
check_edit_channel() {
   wl-copy "$CHECK_DELETE_MARK" 9>&- || return 1
   check_keys -k y -k l || return 1
   for _ in 1 2 3 4 5 6; do
      sleep 0.5
      edit_link=$(check_clipboard)
      case "$edit_link" in
         https://discord.com/channels/*/*/*)
            edit_link=${edit_link%/*}
            echo "${edit_link##*/}"
            return 0
            ;;
      esac
   done
   return 1
}

# Opens a place with two messages of yours: sets edit_channel, edit_id and
# edit_sum, with the cursor on the newest message.
check_edit_place() {
   for edit_try in 1 2 3 4 5 6 7 8 9 10; do
      if ! check_honeypot_moved; then
         check_step "G: the cursor on the newest message" -M shift -k g -m shift -s 300 -k k -s 300 -k j || exit 1
         edit_channel=$(check_edit_channel) || edit_channel=""
         case "$edit_channel" in
            '' | *[!0-9]*) edit_found="no message link" ;;
            *) edit_found=$(check_edit_pick "$edit_channel") || edit_found="no answer" ;;
         esac
         case "$edit_found" in
            [0-9]*' '[0-9]*)
               edit_id=${edit_found% *}
               edit_sum=${edit_found#* }
               echo "   it has two messages of yours"
               return 0
               ;;
         esac
         echo "   no two messages of yours here (${edit_found%% *})"
      fi
      edit_was=$(check_title)
      if [ "$edit_try" -eq 1 ]; then
         check_step "Space \`: to your DMs" -k space -k grave -s 1500 || exit 1
      else
         check_step "J: the next place" -M shift -k j -m shift -s 1500 || exit 1
      fi
      check_honeypot_title_moved "$edit_was" || return 1
   done
   return 1
}

check_edit_steps() {
   if ! command -v wl-paste >/dev/null 2>&1 || ! command -v wl-copy >/dev/null 2>&1; then
      check_fail "e: needs wl-copy and wl-paste to know the message under the cursor"
      return 0
   fi
   if ! app_user_guard; then
      check_fail "e: Discord's requests could not be blocked, so e is not pressed"
      return 0
   fi
   if ! check_edit_place; then
      check_fail "e: no place of 10 has two messages of yours among its latest $CHECK_EDIT_LATEST"
      return 0
   fi
   edit_walk=0
   while [ "$(check_delete_id)" != "$edit_id" ]; do
      edit_walk=$((edit_walk + 1))
      if [ "$edit_walk" -gt $((CHECK_EDIT_LATEST + 5)) ]; then
         check_fail "e: k did not reach the older message of yours"
         return 0
      fi
      check_keys -k k || exit 1
      sleep 0.3
   done
   echo "   k reached the older message of yours in $edit_walk steps"
   # y i's toast goes, so only the edit changes the screen.
   sleep 5
   edit_lines=$(wc -l <"$LOG")
   edit_before=$(check_main)
   check_bar_changes "e: the older message opens to edit, INSERT" -k e || exit 1
   if tail -n "+$((edit_lines + 1))" "$LOG" \
      | grep -q "edit: message $edit_id, ran true"; then
      echo "   the log says Edit ran on that message"
   else
      check_fail "e did not run Edit on the message under the cursor (log: $LOG)"
   fi
   if [ "$edit_before" = "$(check_main)" ]; then
      check_fail "e changed nothing on screen"
   fi
   check_bar_changes "Escape: the edit cancelled, NORMAL" -k Escape || exit 1
   if [ "$(check_edit_pick "$edit_channel")" = "$edit_id $edit_sum" ]; then
      echo "   the message reads as before"
   else
      check_fail "e then Escape: the message could not be read back as it was"
   fi
}
