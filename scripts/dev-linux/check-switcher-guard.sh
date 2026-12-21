# shellcheck shell=sh
# Types a channel's name into the quick switcher only while it is open (task
# B159a). A changed screen is no proof that Ctrl+K opened it: with none open
# the name lands in the message box and Return sends it, which in a honeypot
# gets the account banned. Uses check_switcher_open (check-switcher.sh).

# Waits up to 5 s for the quick switcher to show, in two looks on end.
# Returns 1 when it does not; $guard_saw then says what was seen.
check_switcher_await() {
   guard_tries=0
   guard_seen=0
   while [ "$guard_tries" -lt 25 ]; do
      guard_saw=$(check_switcher_open)
      if [ "$guard_saw" = open ]; then
         guard_seen=$((guard_seen + 1))
         [ "$guard_seen" -lt 2 ] || return 0
      else
         guard_seen=0
      fi
      sleep 0.2
      guard_tries=$((guard_tries + 1))
   done
   return 1
}

# Run after Ctrl+K: types #$2 into the quick switcher and presses Return,
# and looks for the switcher before each. Exits the check when it is not
# open: no key may follow, as it would go to the open channel.
# Usage: check_switcher_open_channel <what> <channel name>
check_switcher_open_channel() {
   guard_what="$1"
   if ! check_switcher_await; then
      check_fail "'$guard_what': the quick switcher is not open after Ctrl+K (saw '${guard_saw:-nothing}'), so no name is typed: the check stops"
      exit 1
   fi
   # # in the quick switcher looks for text channels only.
   check_step "$guard_what: type #name" "#$2" || exit 1
   # The search took over 1.2 s under load: with check_step's wait, 3 s.
   sleep 1.5
   guard_saw=$(check_switcher_open)
   if [ "$guard_saw" != open ]; then
      check_fail "'$guard_what': the quick switcher is not open once the name is typed (saw '${guard_saw:-nothing}'), so no Return: the check stops. The name may be left unsent in the message box: delete it there"
      exit 1
   fi
   check_step "$guard_what: Return" -k Return || exit 1
}
