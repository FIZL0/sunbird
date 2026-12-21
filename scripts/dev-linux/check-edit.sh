# shellcheck shell=sh
# vimcord-check's steps for e (edit) on an older message of yours (task F55):
# it opens to edit in its row, though a newer one of yours is below it, and
# Escape cancels it. The open editor is known by its text, copied out of it:
# that message's, while the message box stays as it was. That it shows among
# the messages, and is gone after Escape, is told by the ground Discord gives
# the row it edits. Then e on a forwarded message of yours, where there is one:
# Discord opens no edit, and vimcord must be back in NORMAL. Run only when named (VIMCORD_CHECK_AREAS=edit), as the
# message is a real one: nothing is typed, Return is never pressed, and
# Discord's requests that change the account are dropped first (app-user.sh's
# guard; without it the area stops). Which messages are yours comes from GETs
# of Discord's API; no text, name or ID is printed. Sourced by
# vimcord-check.sh, after check-message.sh, check-big-server-hold.sh and
# app-user.sh.

# How many of a channel's latest messages may be walked up to one of yours.
CHECK_EDIT_LATEST=25

# Where the messages are drawn at 1280x800, inside the pane's frame.
CHECK_EDIT_PANE="376,110 560x590"
# The ground of the row being edited in system24, which the check pins. An
# open editor's row had 28000 pixels of it and more; no other row has it with
# no pointer over the messages.
CHECK_EDIT_GROUND="#242425"
CHECK_EDIT_ROW=10000

# JavaScript: a checksum of a text, as check_edit_sum makes one.
CHECK_EDIT_SUM_JS='const sumOf = text => {
      let sum = 0;
      for (const c of text.trim()) sum = (sum * 31 + c.codePointAt(0)) % 4294967291;
      return sum;
   };'

# Whether channel $1 has two plain messages of yours among its latest: prints
# the ID of the second newest, a checksum of its text and edit time and one of
# its text alone, or none, or an error. Only a second newest whose text the
# editor shows as it was sent will do: letters, digits and plain punctuation,
# no mention, emoji, link or markup.
check_edit_pick() {
   check_big_await '(async () => {
      '"$CHECK_EDIT_SUM_JS"'
      const get = async path => (await phoenix.discord.get(path)).json();
      const me = (await get("/users/@me")).id;
      const latest = await get("/channels/'"$1"'/messages?limit='"$CHECK_EDIT_LATEST"'");
      const mine = latest.filter(m => m.author.id === me && (m.type === 0 || m.type === 19)
         && m.content && !m.message_snapshots && !m.poll);
      if (mine.length < 2) return "none";
      const text = mine[1].content;
      if (!/^[A-Za-z0-9 ,.!?]+$/.test(text)) return "none";
      return [mine[1].id, sumOf(text + "|" + mine[1].edited_timestamp), sumOf(text)].join(" ");
   })().then(said => { globalThis.__vimcordBig = said; },
      e => { globalThis.__vimcordBig = "error " + e; }); 1' 30
}

# The checksum of the text on the clipboard, or nothing when it holds what
# check_edit_text marked it with. The text goes to Discord's own debug shell
# and is not printed.
check_edit_sum() {
   edit_text=$(check_clipboard)
   [ "$edit_text" != "$CHECK_DELETE_MARK" ] || return 0
   check_big_eval "(() => { $CHECK_EDIT_SUM_JS return String(sumOf($(printf %s "$edit_text" | jq -Rs .))); })()" \
      | tr -cd '0-9'
}

# The checksum of all the text in the box that has the focus, in INSERT, or
# nothing when it holds none.
check_edit_text() {
   wl-copy "$CHECK_DELETE_MARK" 9>&- || return 1
   check_keys -M ctrl -k a -m ctrl -s 200 -M ctrl -k c -m ctrl || return 1
   sleep 1
   check_edit_sum
}

# How many pixels of the messages have the ground of a row being edited, or
# nothing when no picture could be read. Not a comparison with the picture
# before e: Escape near the newest message scrolls the list back to its end.
check_edit_ground() {
   grim -g "$CHECK_EDIT_PANE" "$CHECK_DIR/edit.png" 2>/dev/null || return 0
   edit_pixels=$(magick "$CHECK_DIR/edit.png" -fill black +opaque "$CHECK_EDIT_GROUND" \
      -fill white -opaque "$CHECK_EDIT_GROUND" -format '%[fx:round(mean*w*h)]' info: 2>/dev/null)
   rm -f "$CHECK_DIR/edit.png"
   case "$edit_pixels" in
      '' | *[!0-9]*) ;;
      *) echo "$edit_pixels" ;;
   esac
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

# Opens a place with two messages of yours: sets edit_channel, edit_id,
# edit_sum and edit_text_sum, with the cursor on the newest message.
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
            [0-9]*' '[0-9]*' '[0-9]*)
               edit_id=${edit_found%% *}
               edit_sum=${edit_found#* }
               edit_text_sum=${edit_sum#* }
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

# Walks up with k to the message $1; edit_walk counts the steps.
check_edit_walk() {
   edit_walk=0
   while [ "$(check_delete_id)" != "$1" ]; do
      edit_walk=$((edit_walk + 1))
      [ "$edit_walk" -le $((CHECK_EDIT_LATEST + 5)) ] || return 1
      check_keys -k k || exit 1
      sleep 0.3
   done
}

# The newest message of yours in channel $1 that forwards another, among its
# latest: its ID, or none, or an error.
check_edit_forward() {
   check_big_await '(async () => {
      const get = async path => (await phoenix.discord.get(path)).json();
      const me = (await get("/users/@me")).id;
      const latest = await get("/channels/'"$1"'/messages?limit='"$CHECK_EDIT_LATEST"'");
      const mine = latest.find(m => m.author.id === me && m.message_snapshots?.length);
      return mine ? mine.id : "none";
   })().then(said => { globalThis.__vimcordBig = said; },
      e => { globalThis.__vimcordBig = "error " + e; }); 1' 30
}

# e on a forwarded message of yours, which Discord runs Edit on and opens
# nothing: vimcord must be in NORMAL after. Skipped where the place has none.
check_edit_ignored() {
   edit_id=$(check_edit_forward "$edit_channel") || edit_id=""
   case "$edit_id" in
      '' | *[!0-9]*)
         echo "   SKIP: no forwarded message of yours here, to see e open nothing"
         return 0
         ;;
   esac
   check_step "G: the newest message again" -M shift -k g -m shift -s 300 -k k -s 300 -k j || exit 1
   if ! check_edit_walk "$edit_id"; then
      check_fail "e: k did not reach the forwarded message of yours"
      return 0
   fi
   edit_lines=$(wc -l <"$LOG")
   edit_label=$(check_pane_label)
   check_step "e: a forwarded message of yours opens no edit" -k e || exit 1
   if tail -n "+$((edit_lines + 1))" "$LOG" \
      | grep -q "edit: message $edit_id, ran true, opened false"; then
      echo "   the log says Discord opened no edit"
   else
      check_fail "e on a forwarded message: the log does not say that no edit opened (log: $LOG)"
   fi
   if [ -n "$edit_label" ] && [ "$(check_pane_label)" = "$edit_label" ]; then
      echo "   the status bar shows NORMAL, as before e"
   else
      check_fail "e opened no edit but the status bar does not show NORMAL as before"
   fi
}

check_edit_steps() {
   if ! command -v wl-paste >/dev/null 2>&1 || ! command -v wl-copy >/dev/null 2>&1; then
      check_fail "e: needs wl-copy and wl-paste to know the message under the cursor"
      return 0
   fi
   if ! command -v magick >/dev/null 2>&1; then
      check_fail "e: needs magick to see the editor open and go"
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
   if ! check_edit_walk "$edit_id"; then
      check_fail "e: k did not reach the older message of yours"
      return 0
   fi
   echo "   k reached the older message of yours in $edit_walk steps"
   # y i's toast goes, so only the edit changes the screen.
   sleep 5
   edit_lines=$(wc -l <"$LOG")
   edit_ground=$(check_edit_ground)
   if [ "${edit_ground:-$CHECK_EDIT_ROW}" -ge "$CHECK_EDIT_ROW" ]; then
      check_fail "e: the messages look as if one is being edited already, so e is not pressed"
      return 0
   fi
   edit_box=$(check_box_shots)
   check_bar_changes "e: the older message opens to edit, INSERT" -k e || exit 1
   if tail -n "+$((edit_lines + 1))" "$LOG" \
      | grep -q "edit: message $edit_id, ran true, opened true"; then
      echo "   the log says Discord opened that message to edit"
   else
      check_fail "e did not open the message under the cursor to edit (log: $LOG)"
   fi
   if [ "$(check_edit_text)" = "$edit_text_sum" ]; then
      echo "   an editor has the focus, with that message's text"
   else
      check_fail "e: the box with the focus does not hold the message's text: no editor open?"
   fi
   # What cksum says of no picture at all.
   edit_none=$(cksum </dev/null | cut -d ' ' -f 1)
   if ! check_shots_meet "$edit_box" "$edit_none" && check_shots_meet "$edit_box" "$(check_box_shots)"; then
      echo "   the message box is as it was: the editor is in the row"
   else
      check_fail "e changed the message box, or it could not be read"
   fi
   edit_ground=$(check_edit_ground)
   if [ "${edit_ground:-0}" -ge "$CHECK_EDIT_ROW" ]; then
      echo "   the row shows as being edited ($edit_ground pixels of its ground)"
   else
      check_fail "e: no row shows as being edited (${edit_ground:-no} pixels of its ground)"
   fi
   check_bar_changes "Escape: the edit cancelled, NORMAL" -k Escape || exit 1
   edit_ground=$(check_edit_ground)
   if [ "${edit_ground:-$CHECK_EDIT_ROW}" -lt "$CHECK_EDIT_ROW" ]; then
      echo "   no row shows as being edited any more ($edit_ground pixels)"
   else
      check_fail "Escape: a row still shows as being edited (${edit_ground:-no} pixels of its ground)"
   fi
   if [ "$(check_edit_pick "$edit_channel")" = "$edit_id $edit_sum" ]; then
      echo "   the message reads as before"
   else
      check_fail "e then Escape: the message could not be read back as it was"
   fi
   check_edit_ignored
}
