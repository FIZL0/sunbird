# shellcheck shell=sh
# mc_voice, check-microcord.sh's voice area (tasks T119, T153, T159): 2, then
# G or Ctrl-d, then Return joins the ringed voice channel, and the check tools
# see Discord record sound there. Agents may not join voice with the person's
# account, so this joins Microcord's own voice server with a disposable one.
# Sourced by check-microcord.sh's guest (voice_backend) and vimcord-steps.sh.

# The guest's own sound: a PipeWire with one silent microphone and one sink
# that plays to nothing. check-microcord.sh has hidden /dev/snd by then and
# XDG_RUNTIME_DIR is private, so neither the person's microphone nor their
# speakers can be reached. Then what makes Microcord run its voice server.
voice_backend() {
   if [ -e /dev/snd/seq ] || [ "${XDG_RUNTIME_DIR#/tmp/}" = "$XDG_RUNTIME_DIR" ]; then
      echo "mc_voice: the person's sound devices are in reach" >&2
      return 1
   fi
   mkdir -p "$XDG_CONFIG_HOME/pipewire/pipewire.conf.d"
   cat >"$XDG_CONFIG_HOME/pipewire/pipewire.conf.d/mc-voice.conf" <<'CONF'
context.objects = [
   { factory = adapter
     args = { factory.name = support.null-audio-sink, node.name = mc-microphone
              node.description = "Silent microphone", media.class = Audio/Source/Virtual
              audio.position = [ MONO ], object.linger = true } }
   { factory = adapter
     args = { factory.name = support.null-audio-sink, node.name = mc-speakers
              node.description = "Silent speakers", media.class = Audio/Sink
              audio.position = [ FL FR ], object.linger = true } }
]
CONF
   pipewire >/tmp/mc/pipewire.log 2>&1 &
   sleep 1
   # The policy profile looks for no hardware and no Bluetooth.
   wireplumber -p policy >/tmp/mc/wireplumber.log 2>&1 &
   pipewire-pulse >/tmp/mc/pipewire-pulse.log 2>&1 &
   for _ in 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 20; do
      if [ "$(pactl get-default-source 2>/dev/null)" = mc-microphone ]; then
         export DCB__ROLES='["api","gateway","cdn","voice"]'
         export DCB__VOICE__ENDPOINTS='["voice.discord.gg:443"]'
         export DCB__VOICE__UDP_BIND=127.0.0.1:50000
         return 0
      fi
      sleep 0.5
   done
   echo "mc_voice: the guest's own PipeWire did not start" >&2
   tail -n 5 /tmp/mc/pipewire.log /tmp/mc/wireplumber.log /tmp/mc/pipewire-pulse.log >&2
   return 1
}

mc_voice_py() {
   python3 "$REPO/scripts/microcord/voice.py" "$@"
}

# Polls Microcord for up to $2 s until the account's voice state is $1; sets
# mc_voice_got to what it read last.
mc_voice_wait() {
   mc_voice_end=$(($(date +%s) + $2))
   while :; do
      mc_voice_got=$(mc_voice_py state)
      [ "$mc_voice_got" = "$1" ] && return 0
      [ "$(date +%s)" -lt "$mc_voice_end" ] || return 1
      sleep 0.5
   done
}

# Polls app-user's look at recording programs for up to $2 s until it says $1.
mc_voice_records() {
   mc_voice_from=$(date +%s)
   while :; do
      mc_voice_heard=$(check_big_in_voice)
      if [ "$mc_voice_heard" = "$1" ]; then
         echo "   the check tools' look at Discord recording sound: $1, after $(($(date +%s) - mc_voice_from)) s"
         return 0
      fi
      if [ $(($(date +%s) - mc_voice_from)) -ge "$2" ]; then
         return 1
      fi
      sleep 1
   done
}

# #general, then 2 with a row ringed. With the ring still on a row from an
# earlier G, 2 rings the pane divider every second time (a bug of vimcord's
# own, with no voice in it), where G, Ctrl-d and Return do nothing: then
# Escape and 2 once more, as this area is about what they do on a row.
mc_voice_pane() {
   for mc_voice_try in 1 2 3; do
      mc_open "$(mc_id server)" "$(mc_id channel)" "#general" || exit 1
      check_bar_changes "2: the channels pane" -k 2 || exit 1
      mc_ppm "$SHOT_DIR/voice-pane.ppm"
      mc_voice_ring=$(mc_voice_py ring "$SHOT_DIR/voice-pane.ppm")
      rm -f "$SHOT_DIR/voice-pane.ppm"
      [ "$mc_voice_ring" = row ] && return 0
      echo "   NOTE: 2 rang no row (ring: $mc_voice_ring), try $mc_voice_try"
      check_step "Escape: out of the channels pane" -k Escape || exit 1
   done
   check_fail "2 rang no row of the channel list 3 times"
   exit 1
}

# Joins from #general: 2, the key $1 (wtype arguments follow $3) and Return.
# $2: the voice state Microcord must then give; $3: what this join is.
mc_voice_join() {
   mc_voice_key=$1
   mc_voice_want=$2
   mc_voice_what=$3
   shift 3
   mc_voice_pane
   check_step "$mc_voice_key: the ring goes to a voice channel" "$@" || exit 1
   mc_voice_wait none 2 || check_fail "$mc_voice_key alone joined voice ($mc_voice_got)"
   check_step "Return on the voice channel" -k Return || exit 1
   if mc_voice_wait "$mc_voice_want" 15; then
      echo "   Microcord: the account is in the voice channel ($mc_voice_got)"
   else
      check_fail "2, $mc_voice_key, Return ($mc_voice_what) did not join a voice channel as wanted: Microcord says '$mc_voice_got', not '$mc_voice_want'"
      return
   fi
   if ! mc_voice_records yes 20; then
      check_fail "Discord is in a voice channel ($mc_voice_what), but the check tools' look says '$mc_voice_heard'"
      echo "   programs recording: $(pactl list short source-outputs | wc -l)"
   fi
   # Still so once the connection has settled, not only while it connects.
   sleep 15
   echo "   15 s later: $(check_big_in_voice); Microcord: $(mc_voice_py state)"
   [ "$(check_big_in_voice)" = yes ] || check_fail "15 s into the voice channel ($mc_voice_what) the look no longer says yes"
   check_snap "in the voice channel ($mc_voice_what)"
}

# Microcord takes the account out of voice, as a moderator's Disconnect does.
mc_voice_leave() {
   mc_voice_wait none 0 && return
   mc_voice_py leave
   mc_voice_wait none 10 || check_fail "the account is still in voice after the disconnect"
   mc_voice_records no 60 || check_fail "60 s after leaving voice the look still says '$mc_voice_heard'"
}

mc_voice() {
   mc_voice_py add || { check_fail "Microcord did not add the voice channels"; return; }
   sleep 2
   mc_voice_records no 1 || check_fail "before any join the look says '$mc_voice_heard'"
   # The channels are #general, #long, #tall, then voice 1 to 12: Ctrl-d goes
   # 8 rows down from #general, G to the last row.
   mc_voice_join Ctrl-d "in unmuted voice 6" "joined with Ctrl-d" -M ctrl -k d -m ctrl
   mc_voice_leave
   mc_voice_join G "in unmuted voice 12" "joined with G" -M shift -k g -m shift
   mc_voice_leave
   mc_open "$(mc_id server)" "$(mc_id channel)" "#general" || exit 1
   check_step "Escape, Space v m: Discord mutes the microphone" -k Escape -s 300 -k space -s 200 -k v -s 200 -k m || exit 1
   mc_voice_join G "in muted voice 12" "joined muted" -M shift -k g -m shift
   mc_voice_leave
}

check_mc_voice_steps() {
   mc_area mc_voice mc_voice "2, G or Ctrl-d, Return joins a voice channel, and the check tools see Discord record there, muted too (T159)"
}
