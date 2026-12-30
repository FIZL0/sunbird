# shellcheck shell=sh
# mc_wheel, for vimcord-steps.sh: k (B194) and L (B196) after a mouse wheel
# took the message cursor off screen, and u and Ctrl-u that page it off, put
# it on a row that shows. L and Ctrl-y too among messages taller than the
# screen (B198). d, Ctrl-d and Ctrl-f keep it off a first row cut off at the
# top (B197), and j and k after a wheel down too (B201). L, H and M work as
# the first key in a channel opened after keys in another (B199). mc_ends: gg
# and G put it on the oldest and the newest message, also where one scroll
# stops short of it (B200).

# Notches of the wheel up, one try each.
MC_WHEEL_TRIES="1 3 8 1 3 8 1 3 8 2 5"

# The least of the cursor's bar that counts as seen, in px: a last row that
# only its top edge is in the list shows none, or a sliver, above the message
# box.
MC_WHEEL_LEAST=18

# Notches of the wheel up before an L, one try each.
MC_WHEEL_L_TRIES="3 5 8 3 5 2"

# Notches of the wheel up before an L in #tall, one try each.
MC_WHEEL_TALL_TRIES="5 8 12"

# The keys pressed first in #long after keys in #tall, one try each.
MC_WHEEL_FIRST_KEYS="L H M L H M"

# How many u or Ctrl-u presses in a row, each looked at.
MC_WHEEL_PAGES=6

# How many d, Ctrl-d or Ctrl-f presses in a row, each looked at.
MC_WHEEL_DOWNS=3

# How far up #tall's second oldest message is.
MC_WHEEL_BELOW_TOP=28

# How often gg, and then G, is pressed in #tall opened where a wheel left it.
MC_ENDS_TRIES=10

# How long after gg or G the next key comes, and that when mc_draw_slow slows
# Discord: a draw then takes over 1 s (B365).
MC_ENDS_MS=2000
[ "${MICROCORD_HOLD_LOOPS:-0}" -eq 0 ] || MC_ENDS_MS=4000

# Notches of the wheel down before a j, and then before a k, one try each.
MC_WHEEL_DOWN_TRIES="3 5 8 3 5 8"

# Starts MICROCORD_HOLD_LOOPS busy loops on one processor and keeps Discord's
# main thread there with them, so it draws late (B365): loops on any processor
# leave it an idle one. mc_draw_fast ends them.
mc_draw_slow() {
   mc_loops=""
   [ "${MICROCORD_HOLD_LOOPS:-0}" -gt 0 ] || return 0
   mc_cpus=$(taskset -cp "$DISCORD_PID" | sed 's/.*: //')
   mc_cpu=${mc_cpus%%[,-]*}
   taskset -cp "$mc_cpu" "$DISCORD_PID" >/dev/null || check_fail "Discord's main thread could not be slowed"
   for _ in $(seq "$MICROCORD_HOLD_LOOPS"); do
      taskset -c "$mc_cpu" sh -c 'while :; do :; done' 9>&- &
      mc_loops="$mc_loops $!"
   done
}

mc_draw_fast() {
   [ -n "$mc_loops" ] || return 0
   # shellcheck disable=SC2086
   kill $mc_loops
   taskset -cp "$mc_cpus" "$DISCORD_PID" >/dev/null
}

# Fails when less than MC_WHEEL_LEAST px of the cursor's bar show after $1.
mc_wheel_shows() {
   mc_bar=$(check_cursor_bar)
   mc_tall=0
   [ -z "$mc_bar" ] || mc_tall=$((${mc_bar#* } - ${mc_bar% *} + 1))
   echo "   its bar: ${mc_bar:-none} ($mc_tall px)"
   mc_looks=$((mc_looks + 1))
   if [ "$mc_tall" -lt "$MC_WHEEL_LEAST" ]; then
      mc_hidden=$((mc_hidden + 1))
      check_fail "$1 put the cursor where $mc_tall px of its bar show"
   fi
}

# Wheels up $1 notches over the messages.
mc_wheel_up() {
   echo "-- wheel up $1, the pointer left in place"
   check_pointer move 700 400 wait 200 wheelup "$1" wait 200 || check_fail "the virtual pointer could not wheel"
   sleep 3
}

# B196: L, u and Ctrl-u, which took the last row though it was hidden.
mc_wheel_screen_keys() {
   mc_looks=0
   mc_hidden=0
   # No key was pressed in #long yet, so vimcord never saw its newest message.
   mc_open "$(mc_id server)" "$(mc_id long_channel)" "#long" || exit 1
   mc_wheel_up 3
   check_step "L after wheel up 3, the first key in #long" -M shift -k l -m shift || exit 1
   mc_wheel_shows "L, the first key in #long, after wheel up 3"
   for mc_notches in $MC_WHEEL_L_TRIES; do
      check_step "G k k" -M shift -k g -m shift -s 1200 -k k -s 400 -k k || exit 1
      mc_wheel_up "$mc_notches"
      check_step "L after wheel up $mc_notches" -M shift -k l -m shift || exit 1
      mc_wheel_shows "L after wheel up $mc_notches"
   done
   for mc_key in u Ctrl-u; do
      check_step "G k k" -M shift -k g -m shift -s 1200 -k k -s 400 -k k || exit 1
      mc_press=0
      while [ "$mc_press" -lt "$MC_WHEEL_PAGES" ]; do
         mc_press=$((mc_press + 1))
         if [ "$mc_key" = u ]; then
            check_step "u, press $mc_press" -k u || exit 1
         else
            check_step "Ctrl-u, press $mc_press" -M ctrl -k u -m ctrl || exit 1
         fi
         mc_wheel_shows "$mc_key, press $mc_press after G k k,"
      done
   done
   # Presses faster than Discord draws: the cursor comes along with the last.
   for mc_press in 1 2 3; do
      check_step "G k k, then u u u at once" -M shift -k g -m shift -s 1200 -k k -s 400 -k k -s 400 -k u -s 30 -k u -s 30 -k u || exit 1
      mc_wheel_shows "u u u at once, try $mc_press,"
   done
   # At the channel's end L still takes the newest message: a k from it is 1 up.
   check_step "G k k" -M shift -k g -m shift -s 1200 -k k -s 400 -k k || exit 1
   mc_from=$(($(wc -l <"$LOG") + 1))
   check_step "L k at the newest messages" -M shift -k l -m shift -s 800 -k k || exit 1
   mc_up=$(mc above long_channel "$(check_walk_at "$mc_from")")
   if [ "$mc_up" = 1 ]; then
      echo "   L at the channel's end took the newest message"
   else
      check_fail "L then k at the channel's end is ${mc_up:-nowhere} messages up, not 1"
   fi
   echo "   $mc_hidden of $mc_looks looks after L, u and Ctrl-u found the cursor on a hidden row"
}

# B198: in #tall, where a wheel can leave one tall message, or a tall one and
# two short ones, on screen: L, and Ctrl-y as the first key there.
mc_wheel_tall_keys() {
   mc_looks=0
   mc_hidden=0
   mc_open "$(mc_id server)" "$(mc_id tall_channel)" "#tall" || exit 1
   mc_wheel_up 3
   check_step "Ctrl-y after wheel up 3, the first key in #tall" -M ctrl -k y -m ctrl || exit 1
   mc_wheel_shows "Ctrl-y, the first key in #tall, after wheel up 3"
   for mc_notches in $MC_WHEEL_TALL_TRIES; do
      check_step "G in #tall" -M shift -k g -m shift || exit 1
      mc_wheel_up "$mc_notches"
      check_step "L in #tall after wheel up $mc_notches" -M shift -k l -m shift || exit 1
      mc_wheel_shows "L in #tall after wheel up $mc_notches"
   done
   echo "   $mc_hidden of $mc_looks looks in #tall found the cursor on a hidden row"
}

# Opens #$1 and waits up to 60 s more for its title: on a starved machine
# Discord took a link that late, and the keys went to the channel before.
mc_wheel_open() {
   mc_open "$(mc_id server)" "$(mc_id "$1_channel")" "#$1" || exit 1
   for _ in $(seq 60); do
      case "$(check_title)" in "#$1 "*) return ;; esac
      sleep 1
   done
   check_fail "#$1 did not open"
   exit 1
}

# B199: L, H and M as the first key in #long after keys in #tall, which did
# nothing: vimcord's first look after a channel change finds no rows yet.
mc_wheel_first_keys() {
   mc_looks=0
   mc_hidden=0
   for mc_key in $MC_WHEEL_FIRST_KEYS; do
      mc_wheel_open tall
      check_step "G k in #tall" -M shift -k g -m shift -s 1200 -k k || exit 1
      mc_wheel_open long
      mc_wheel_up 3
      check_step "$mc_key after wheel up 3, the first key in #long after #tall" \
         -M shift -k "$(echo "$mc_key" | tr HML hml)" -m shift || exit 1
      mc_wheel_shows "$mc_key, the first key in #long after keys in #tall,"
   done
   echo "   $mc_hidden of $mc_looks looks after L, H and M as the first key found the cursor on a hidden row"
}

# B197: d, Ctrl-d and Ctrl-f, which took the first row though only a sliver of
# it showed at the top.
mc_wheel_down_keys() {
   mc_looks=0
   mc_hidden=0
   mc_open "$(mc_id server)" "$(mc_id long_channel)" "#long" || exit 1
   for mc_key in d Ctrl-d Ctrl-f d Ctrl-d; do
      check_step "G k k, then Ctrl-u 4 times" -M shift -k g -m shift -s 1200 -k k -s 400 -k k -s 800 \
         -M ctrl -k u -s 700 -k u -s 700 -k u -s 700 -k u -m ctrl || exit 1
      mc_press=0
      while [ "$mc_press" -lt "$MC_WHEEL_DOWNS" ]; do
         mc_press=$((mc_press + 1))
         case "$mc_key" in
            d) check_step "d, press $mc_press" -k d || exit 1 ;;
            *) check_step "$mc_key, press $mc_press" -M ctrl -k "${mc_key#Ctrl-}" -m ctrl || exit 1 ;;
         esac
         mc_wheel_shows "$mc_key, press $mc_press after 4 Ctrl-u,"
      done
   done
   # At the channel's top the oldest message keeps the cursor: a j from it is
   # 1 down. #tall is short enough to load whole.
   mc_open "$(mc_id server)" "$(mc_id tall_channel)" "#tall" || exit 1
   for mc_press in 1 2 3; do
      mc_draw_slow
      mc_from=$(($(wc -l <"$LOG") + 1))
      check_step "gg, Ctrl-u, Ctrl-e, then j, try $mc_press" -k g -s 100 -k g -s 1500 \
         -M ctrl -k u -s 800 -k e -m ctrl -s 800 -k j || { mc_draw_fast; exit 1; }
      mc_draw_fast
      mc_up=$(mc above tall_channel "$(check_walk_at "$mc_from")")
      if [ "$mc_up" = "$MC_WHEEL_BELOW_TOP" ]; then
         echo "   at the channel's top the oldest message kept the cursor"
      else
         check_fail "gg, Ctrl-u, Ctrl-e, then j is ${mc_up:-nowhere} messages up, not $MC_WHEEL_BELOW_TOP"
      fi
   done
   echo "   $mc_hidden of $mc_looks looks after d, Ctrl-d and Ctrl-f found the cursor on a hidden row"
}

# Whether Discord's main thread stalled since line $1 of the log: it then takes
# the keys and the wheel all at once, and the picture comes too early. A stall
# still on is logged only once it ends, so without a bar it waits for that.
mc_stalled() {
   [ -n "$(check_cursor_bar)" ] || sleep 20
   tail -n "+$1" "$LOG" | grep -q "main thread stall ended"
}

# B201: j and k after a wheel down took the cursor off the top, which took the
# first row though only a sliver of it showed there.
mc_wheel_down_jk() {
   mc_looks=0
   mc_hidden=0
   mc_open "$(mc_id server)" "$(mc_id long_channel)" "#long" || exit 1
   for mc_key in j k; do
      for mc_notches in $MC_WHEEL_DOWN_TRIES; do
         for mc_try in 1 2 3; do
            mc_from=$(($(wc -l <"$LOG") + 1))
            check_step "G, Ctrl-u 4 times, then H" -M shift -k g -m shift -s 1200 \
               -M ctrl -k u -s 700 -k u -s 700 -k u -s 700 -k u -m ctrl -s 800 -M shift -k h -m shift || exit 1
            echo "-- wheel down $mc_notches, the pointer left in place"
            check_pointer move 700 400 wait 200 wheel "$mc_notches" wait 200 || check_fail "the virtual pointer could not wheel"
            sleep 3
            check_step "$mc_key after wheel down $mc_notches" -k "$mc_key" || exit 1
            mc_stalled "$mc_from" || break
            echo "   Discord stalled during try $mc_try"
         done
         mc_wheel_shows "$mc_key after wheel down $mc_notches"
      done
   done
   echo "   $mc_hidden of $mc_looks looks after j and k found the cursor on a hidden row"
}

mc_wheel() {
   mc_wheel_screen_keys
   mc_wheel_tall_keys
   mc_wheel_first_keys
   mc_wheel_down_keys
   mc_wheel_down_jk
   mc_open "$(mc_id server)" "$(mc_id long_channel)" "#long" || exit 1
   mc_try=0
   mc_hidden=0
   for mc_notches in $MC_WHEEL_TRIES; do
      mc_try=$((mc_try + 1))
      check_step "try $mc_try: G k k" -M shift -k g -m shift -s 1200 -k k -s 400 -k k || exit 1
      echo "-- wheel up $mc_notches, the pointer left in place"
      check_pointer move 700 400 wait 200 wheelup "$mc_notches" wait 200 || check_fail "the virtual pointer could not wheel"
      sleep 3
      check_snap "try $mc_try wheel up $mc_notches"
      mc_from=$(($(wc -l <"$LOG") + 1))
      check_step "try $mc_try: k after wheel up $mc_notches" -k k || exit 1
      mc_on=$(check_walk_at "$mc_from")
      mc_bar=$(check_cursor_bar)
      mc_tall=0
      [ -z "$mc_bar" ] || mc_tall=$((${mc_bar#* } - ${mc_bar% *} + 1))
      echo "   k went on the message $(mc above long_channel "${mc_on:-0}") up; its bar: ${mc_bar:-none} ($mc_tall px)"
      if [ -z "$mc_on" ] || [ "$mc_tall" -lt "$MC_WHEEL_LEAST" ]; then
         mc_hidden=$((mc_hidden + 1))
         check_fail "try $mc_try: after wheel up $mc_notches, k put the cursor where $mc_tall px of its bar show"
      fi
   done
   echo "   $mc_hidden of $mc_try wheels left the cursor on a hidden row after k"
}

check_mc_wheel_steps() {
   mc_area mc_wheel mc_wheel "j, k, H, M, L, u, d and the Ctrl scroll keys keep the message cursor on a row that shows (B194, B196, B197, B198, B199, B201)"
}

# B200: gg then j, and G then k, in #tall opened where a wheel up had left it.
# The first gg after a start could stop two or three messages below the oldest.
# With MICROCORD_HOLD_LOOPS Discord draws late during each press (mc_draw_slow):
# gg then left the cursor on a row from before it (B365).
mc_ends() {
   for mc_key in gg G; do
      mc_missed=0
      mc_try=0
      while [ "$mc_try" -lt "$MC_ENDS_TRIES" ]; do
         mc_try=$((mc_try + 1))
         mc_wheel_open tall
         check_step "G in #tall" -M shift -k g -m shift -s 1200 || exit 1
         mc_wheel_up 12
         mc_wheel_open long
         mc_wheel_open tall
         mc_draw_slow
         mc_from=$(($(wc -l <"$LOG") + 1))
         if [ "$mc_key" = gg ]; then
            mc_want=$MC_WHEEL_BELOW_TOP
            check_step "gg, then j, try $mc_try" -k g -s 100 -k g -s "$MC_ENDS_MS" -k j || { mc_draw_fast; exit 1; }
         else
            mc_want=1
            check_step "G, then k, try $mc_try" -M shift -k g -m shift -s "$MC_ENDS_MS" -k k || { mc_draw_fast; exit 1; }
         fi
         mc_draw_fast
         mc_on=$(check_walk_at "$mc_from")
         mc_up=$([ -z "$mc_on" ] || mc above tall_channel "$mc_on")
         echo "   the next message is ${mc_up:-nowhere} up"
         if [ "$mc_up" != "$mc_want" ]; then
            mc_missed=$((mc_missed + 1))
            check_fail "$mc_key, try $mc_try: the key after it is ${mc_up:-nowhere} messages up, not $mc_want"
         fi
      done
      echo "   $mc_missed of $mc_try presses of $mc_key missed the channel's end"
   done
}

check_mc_ends_steps() {
   mc_area mc_ends mc_ends "gg and G put the message cursor on the oldest and the newest message, also where one scroll stops short of it (B200)"
}
