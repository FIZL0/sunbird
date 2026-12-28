# shellcheck shell=sh
# mc_new_keyboard, sourced by vimcord-steps.sh.

# How many times mc_new_keyboard presses j or k.
MC_NEW_KEYBOARD_KEYS=${MC_NEW_KEYBOARD_KEYS:-1000}

# B202: Discord makes a new wl_keyboard and releases the one before when a
# pointer or a keyboard comes or goes. Virtual pointers come and go while j and
# k, each from a keyboard of its own, make vimcord send Down and Up: a key sent
# just after a release went to the released wl_keyboard, and Discord crashed.
# GLIBC_TUNABLES=glibc.malloc.perturb=165 makes any use of freed memory fail.
mc_new_keyboard() {
   mc_open @me "$(mc_id dm)" "the DM" || exit 1
   check_step "2: the DM list" -k 2 || exit 1
   mc_made=$(check_log_count NoKeymap)
   mc_sent=$(check_log_count 'channel open sent')
   mc_pointers=
   for _ in 1 2 3 4; do
      (
         while :; do
            check_pointer move 640 795 >/dev/null 2>&1
         done
      ) &
      mc_pointers="$mc_pointers $!"
   done
   mc_n=0
   while [ "$mc_n" -lt "$MC_NEW_KEYBOARD_KEYS" ]; do
      mc_n=$((mc_n + 1))
      if [ $((mc_n % 2)) = 1 ]; then mc_key=j; else mc_key=k; fi
      check_keys -k "$mc_key" || check_fail "wtype could not send $mc_key"
      if ! check_alive "key $mc_n among new keyboards"; then
         # shellcheck disable=SC2086 # mc_pointers is a list of pids on purpose.
         kill $mc_pointers
         exit 1
      fi
   done
   # shellcheck disable=SC2086 # as above.
   kill $mc_pointers
   sleep 2
   check_alive "$mc_n keys among new keyboards" || exit 1
   # Discord logs NoKeymap for each new wl_keyboard, vimcord some of its keys.
   mc_made=$(($(check_log_count NoKeymap) - mc_made))
   mc_sent=$(($(check_log_count 'channel open sent') - mc_sent))
   echo "   Discord took $mc_n keys and made $mc_made new keyboards; vimcord logged $mc_sent sent keys"
   [ "$mc_made" -ge 100 ] || check_fail "only $mc_made new keyboards: the crash was not tried"
   [ "$mc_sent" -ge 10 ] || check_fail "vimcord logged only $mc_sent sent keys: the crash was not tried"
}

check_mc_new_keyboard_steps() {
   mc_area mc_new_keyboard mc_new_keyboard "keys vimcord sends while Discord's keyboard is replaced do not crash it (B202)"
}
