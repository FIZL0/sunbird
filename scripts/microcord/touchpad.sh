# shellcheck shell=sh
# mc_touchpad, sourced by vimcord-steps.sh after wheel.sh.

# The swipes before each k: millimetres down the pad (up when negative) and
# milliseconds, for each swipe of the try.
MC_TOUCHPAD_TRIES="-50,1000 -50,300 -50,120 -40,250,-40,250,-40,250 -50,120,-50,120,-50,120,-50,120"

# Seconds from the last swipe to the k.
MC_TOUCHPAD_WAITS="3 1"

# T164: k after two fingers on a touchpad scrolled the cursor's message off
# screen puts the cursor on a message that shows. A touchpad scrolls by pixels
# in many small steps, a mouse wheel by lines.
mc_touchpad() {
   mc_looks=0
   mc_hidden=0
   mc_open "$(mc_id server)" "$(mc_id long_channel)" "#long" || exit 1
   for mc_wait in $MC_TOUCHPAD_WAITS; do
      for mc_swipes in $MC_TOUCHPAD_TRIES; do
         mc_from=$(($(wc -l <"$LOG") + 1))
         check_step "G k k" -M shift -k g -m shift -s 1200 -k k -s 400 -k k || exit 1
         # G can stop short of the newest message after a long scroll (B398).
         mc_on=$(check_walk_at "$mc_from")
         mc_was_up=$([ -z "$mc_on" ] || mc above long_channel "$mc_on")
         echo "-- two fingers scroll up ($mc_swipes), then $mc_wait s"
         check_pointer move 700 400 wait 200 || check_fail "the virtual pointer could not move"
         # shellcheck disable=SC2046 # A word for each number on purpose.
         check_swipe $(echo "$mc_swipes" | tr , ' ') || check_fail "the kernel touchpad could not swipe"
         sleep "$mc_wait"
         check_snap "after the swipes $mc_swipes"
         mc_from=$(($(wc -l <"$LOG") + 1))
         check_step "k after the swipes $mc_swipes" -k k || exit 1
         mc_on=$(check_walk_at "$mc_from")
         mc_up=$([ -z "$mc_on" ] || mc above long_channel "$mc_on")
         echo "   k went from the message ${mc_was_up:-nowhere} up to the one ${mc_up:-nowhere} up"
         # With nothing scrolled, k goes one up.
         [ "${mc_up:-0}" -gt $((${mc_was_up:-999} + 1)) ] || check_fail "k after the swipes $mc_swipes is ${mc_up:-nowhere} messages up: they did not scroll the cursor off, or k did nothing"
         mc_wheel_shows "k, $mc_wait s after the swipes $mc_swipes,"
      done
   done
   echo "   $mc_hidden of $mc_looks looks after a touchpad's scroll found the cursor on a hidden row"
}

check_mc_touchpad_steps() {
   mc_area mc_touchpad mc_touchpad "k after a two-finger scroll up on a touchpad puts the message cursor on a row that shows (T164)"
}
