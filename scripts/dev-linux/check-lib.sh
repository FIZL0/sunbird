# shellcheck shell=sh
# What vimcord-check's steps are written with: sending keys, screenshots and
# effect checks. Sourced by vimcord-check.sh. The steps themselves are in the
# check-<area>.sh files beside this one.

# JavaScript for the debug shell: storeGuilds() resolves to the servers in
# Discord's cache, each { id, name, channels }, the channels the account can
# see as { id, type, name, topic, listed } in the order the channel list
# shows them. It sees those with the View Channel bit (1 << 10) in
# channel_access' second field, the account's permissions there, and a
# category above one of them. The last field is not that: it says whether the
# channel has permission overwrites of its own, so reading it left out every
# channel without any (task T148). listed is false for a channel the
# list leaves out, in a server where the account picks its channels.
# Upstream 0.8.6 took out the call to Discord's named commands, which
# listed them before.
CHECK_STORE_JS=$(cat <<'JS'
globalThis.storeGuilds = async () => {
   const sql = query => phoenix.stores.sql(query);
   const guilds = await sql(
      "SELECT k, json_extract(CAST(v AS TEXT), '$.properties.name') AS name FROM guilds"
   );
   const rows = await sql(
      "SELECT c.k AS k, json_extract(CAST(c.v AS TEXT), '$.type') AS type, " +
         "json_extract(CAST(c.v AS TEXT), '$.name') AS name, " +
         "json_extract(CAST(c.v AS TEXT), '$.position') AS position, " +
         "json_extract(CAST(c.v AS TEXT), '$.parent_id') AS parent, " +
         "json_extract(CAST(t.v AS TEXT), '$') AS topic, " +
         "(json_extract(CAST(a.v AS TEXT), '$[1]') >> 10) & 1 AS seen " +
         "FROM channels c JOIN channel_access a ON a.k = c.k " +
         "AND (seen = 1 OR type = 4) " +
         "LEFT JOIN channel_topics t ON t.k = c.k"
   );
   const settings = await sql("SELECT CAST(v AS TEXT) AS v FROM user_guild_settings");
   // The guild's 1 << 14: the account picks its channels. A channel's or a
   // category's 1 << 12: it is picked.
   const picks = {};
   for (const row of settings) {
      const set = JSON.parse(row.v);
      if (!set.guild_id || !(set.flags & 16384)) continue;
      const on = (set.channel_overrides || []).filter(o => o.flags & 4096);
      picks[set.guild_id] = new Set(on.map(o => String(o.channel_id)));
   }
   const id = key => String(key).replace(/^0+/, "");
   const byGuild = {};
   for (const row of rows) {
      const [guild, channel] = String(row.k).split(":");
      const picked = picks[id(guild)];
      (byGuild[guild] = byGuild[guild] || []).push({
         id: id(channel),
         type: row.type,
         name: row.name || "",
         position: row.position || 0,
         parent: row.parent ? String(row.parent) : "",
         topic: typeof row.topic === "string" ? row.topic : null,
         seen: row.seen !== 0,
         listed: !picked || picked.has(id(channel)) || picked.has(String(row.parent)),
      });
   }
   // Voice and stage channels come after the text ones of their category.
   const voice = channel => (channel.type === 2 || channel.type === 13 ? 1 : 0);
   const order = (a, b) => voice(a) - voice(b) || a.position - b.position;
   return guilds.map(guild => {
      const all = byGuild[guild.k] || [];
      const inside = parent => all.filter(c => c.type !== 4 && c.parent === parent).sort(order);
      const heads = all.filter(c => c.type === 4 && (c.seen || inside(c.id).length)).sort(order);
      const seen = new Set(heads.map(c => c.id));
      const loose = all.filter(c => c.type !== 4 && !seen.has(c.parent)).sort(order);
      return {
         id: id(guild.k),
         name: guild.name || "",
         channels: loose.concat(...heads.map(head => [head, ...inside(head.id)])),
      };
   });
};
JS
)

# wtype gives each key it types the next keycode in a keymap of its own, but
# vimcord matches evdev codes (the physical key). Releasing keys that are not
# down first fills wtype's keymap so each key below lands on its US-layout
# evdev code: Escape on 1, j on 36, Space on 57, Down on 108, Page Down
# (Next) on 109. sway drops those releases. Modifiers and locks take F13-F29
# in their slots so nothing can latch. The keymap must reach Page Down:
# Discord reads the keys vimcord sends through it, and a Page Down past its
# end has no keysym, so j, d and G did nothing here (task B8).
WTYPE_US="-p Escape -p 1 -p 2 -p 3 -p 4 -p 5 -p 6 -p 7 -p 8 -p 9 -p 0 -p minus
   -p equal -p BackSpace -p Tab -p q -p w -p e -p r -p t -p y -p u -p i -p o -p p
   -p bracketleft -p bracketright -p Return -p F13 -p a -p s -p d -p f -p g -p h
   -p j -p k -p l -p semicolon -p apostrophe -p grave -p F14 -p backslash -p z
   -p x -p c -p v -p b -p n -p m -p comma -p period -p slash -p F15 -p KP_Multiply
   -p F16 -p space -p F17 -p F1 -p F2 -p F3 -p F4 -p F5 -p F6 -p F7 -p F8 -p F9
   -p F10 -p F18 -p F19 -p KP_7 -p KP_8 -p KP_9 -p KP_Subtract -p KP_4 -p KP_5
   -p KP_6 -p KP_Add -p KP_1 -p KP_2 -p KP_3 -p KP_0 -p KP_Decimal -p F20 -p F21
   -p less -p F11 -p F12 -p F22 -p F23 -p F24 -p F25 -p F26 -p F27 -p KP_Separator
   -p KP_Enter -p F28 -p KP_Divide -p Print -p F29 -p Linefeed -p Home -p Up
   -p Prior -p Left -p Right -p End -p Down -p Next"

# Sends wtype commands (e.g. -k j, or -M shift -k g -m shift) on US evdev codes.
check_keys() {
   # shellcheck disable=SC2086 # WTYPE_US is a word list on purpose.
   timeout 10 wtype $WTYPE_US -d 40 "$@"
}

# With VIMCORD_CHECK_KEYBOARD=kernel the keys come from a keyboard of the
# kernel's (uinput, kernel-keyboard.py) instead of wtype's virtual one, and
# reach Discord through sway's libinput as a physical keyboard's do. Every
# program that reads keyboards sees that one, the desktop too, so the check's
# sway holds it grabbed and opens no other device (kernel-keyboard-seat.c),
# and the keyboard types only while it is grabbed.
#
# Makes it all in CHECK_DIR/keyboard, before sway starts: the keyboard, the
# preload, a copy of sway, as LD_PRELOAD is ignored for one with a file
# capability (cap_sys_nice), and a stand-in 'wtype', first on PATH, that asks
# the keyboard. Sets HOLD_PID, KEYBOARD_NODE and KEYBOARD_PHYS. Returns 1,
# saying why, when one of them cannot be had.
check_keyboard_start() {
   keyboard_dir="$CHECK_DIR/keyboard"
   mkdir -p "$keyboard_dir"
   cc -shared -fPIC -O1 -Wall -o "$keyboard_dir/seat.so" \
      "$REPO/scripts/dev-linux/kernel-keyboard-seat.c" -ldl || return 1
   cp "$(command -v sway)" "$keyboard_dir/sway" || return 1
   cat >"$keyboard_dir/wtype" <<EOF
#!/bin/sh
exec python3 "$REPO/scripts/dev-linux/kernel-keyboard.py" type "$keyboard_dir/sock" "\$@"
EOF
   chmod +x "$keyboard_dir/wtype"
   timeout 3600 python3 "$REPO/scripts/dev-linux/kernel-keyboard.py" serve \
      "$keyboard_dir/sock" "$keyboard_dir/ready" 9>&- &
   HOLD_PID=$!
   keyboard_end=$(($(date +%s) + 20))
   while [ ! -s "$keyboard_dir/ready" ]; do
      if ! kill -0 "$HOLD_PID" 2>/dev/null || [ "$(date +%s)" -ge "$keyboard_end" ]; then
         echo "The kernel keyboard did not start" >&2
         return 1
      fi
      sleep 0.1
   done
   read -r KEYBOARD_NODE KEYBOARD_PHYS <"$keyboard_dir/ready"
   [ "${VIMCORD_CHECK_TOUCHPAD:-0}" = 0 ] || check_touchpad_start || return 1
   PATH="$keyboard_dir:$PATH"
   export PATH
}

# With VIMCORD_CHECK_TOUCHPAD=1 a kernel touchpad (kernel-touchpad.py) comes
# beside the kernel keyboard, for check_swipe. Sets TOUCHPAD_PID and exports
# what the preload lets it in by.
check_touchpad_start() {
   timeout 3600 python3 "$REPO/scripts/dev-linux/kernel-touchpad.py" serve \
      "$keyboard_dir/touchpad-sock" "$keyboard_dir/touchpad-ready" 9>&- &
   TOUCHPAD_PID=$!
   keyboard_end=$(($(date +%s) + 20))
   while [ ! -s "$keyboard_dir/touchpad-ready" ]; do
      if ! kill -0 "$TOUCHPAD_PID" 2>/dev/null || [ "$(date +%s)" -ge "$keyboard_end" ]; then
         echo "The kernel touchpad did not start" >&2
         return 1
      fi
      sleep 0.1
   done
   read -r KERNEL_TOUCHPAD_NODE KERNEL_TOUCHPAD_PHYS <"$keyboard_dir/touchpad-ready"
   export KERNEL_TOUCHPAD_NODE KERNEL_TOUCHPAD_PHYS
}

# Two fingers scroll where the pointer is: $1 mm down the pad, or up when
# negative, in $2 ms, and again for each pair after.
check_swipe() {
   timeout 20 python3 "$REPO/scripts/dev-linux/kernel-touchpad.py" swipe \
      "$CHECK_DIR/keyboard/touchpad-sock" "$@"
}

# Says what the check's sway opened, from its log, and returns 1 unless that
# is the kernel keyboard, the kernel touchpad when asked for, and nothing else.
check_keyboard_opened() {
   grep '^kernel-keyboard-seat: ' "$CHECK_DIR/sway.log" | grep -v ': refused ' || true
   echo "kernel-keyboard-seat: refused $(grep -c '^kernel-keyboard-seat: refused ' "$CHECK_DIR/sway.log") other devices"
   keyboard_opened=$(sed -n 's/^kernel-keyboard-seat: opened and grabbed //p' "$CHECK_DIR/sway.log" | sort)
   keyboard_inputs=$(swaymsg -t get_inputs 2>/dev/null | jq -r '.[] | "\(.type) \(.name)"' | sort)
   echo "sway's input devices: ${keyboard_inputs:-none}"
   keyboard_nodes=$KEYBOARD_NODE
   keyboard_names="keyboard vimcord-check kernel keyboard"
   if [ -n "${TOUCHPAD_PID:-}" ]; then
      keyboard_nodes=$(printf '%s\n' "$KEYBOARD_NODE" "$KERNEL_TOUCHPAD_NODE" | sort)
      keyboard_names=$(printf '%s\n' "$keyboard_names" "touchpad vimcord-check kernel touchpad")
   fi
   [ "$keyboard_opened" = "$keyboard_nodes" ] && [ "$keyboard_inputs" = "$keyboard_names" ]
}

# The focused window's title in the headless sway.
check_title() {
   swaymsg -t get_tree 2>/dev/null \
      | jq -r '[.. | objects | select(.focused? == true) | .name // ""][0] // ""'
}

# A checksum of what the headless output shows now.
check_shot() {
   grim -o HEADLESS-1 - 2>/dev/null | cksum | cut -d ' ' -f 1
}

# Saves what the headless output shows after a step as NN-<what>.png in
# SHOT_DIR, to look at afterwards: the status bar's mode, the message box.
check_snap() {
   SHOT_N=$((SHOT_N + 1))
   name=$(printf '%02d-%s' "$SHOT_N" "$1" | tr -c 'A-Za-z0-9-' '_')
   grim -o HEADLESS-1 "$SHOT_DIR/$name.png" 2>/dev/null || true
}

check_fail() {
   echo "FAIL: $*" >&2
   CHECK_FAILED=1
}

# Discord's module bases: the lines of /proc/<pid>/maps for discord-phoenix,
# its libraries and libphoenix, taken once Discord's pid is known. Discord is
# stripped, so a panic's backtrace frames are bare addresses, read against
# these.
# Only the binary and its libraries: Discord's data files (its cache, named
# by the account's id) are in folders named discord-phoenix too.
check_keep_maps() {
   CHECK_MAPS=$(awk '$6 ~ /\/discord-phoenix$/ || $6 ~ /\/libphoenix[^\/]*$/ \
      || $6 ~ /\/lib\/discord-phoenix\/[^\/]*\.so[^\/]*$/' "/proc/$DISCORD_PID/maps" 2>/dev/null || true)
}

# Where check_keep_panic keeps what a panic needs to be read: the next check
# writes over the log, and Discord's maps go with its process.
CHECK_PANIC_DIR="${VIMCORD_CHECK_PANICS:-${XDG_STATE_HOME:-$HOME/.local/state}/sunbird/vimcord-check-panics}"

# Copies the log and the maps from check_keep_maps to two kept files in
# CHECK_PANIC_DIR, named by the time, and says their names. Once per check.
check_keep_panic() {
   [ -n "${CHECK_PANIC_KEPT:-}" ] && return 0
   CHECK_PANIC_KEPT=1
   # The backtrace's frames come after the 'panicked' line: wait for the log
   # to stop growing, half a second unchanged, for at most 5 s.
   panic_size=-1
   for _ in 1 2 3 4 5 6 7 8 9 10; do
      panic_now=$(wc -c <"$LOG" 2>/dev/null || echo 0)
      [ "$panic_now" = "$panic_size" ] && break
      panic_size=$panic_now
      sleep 0.5
   done
   panic_stamp=$(date +%Y%m%d-%H%M%S)
   if ! mkdir -p "$CHECK_PANIC_DIR" || ! cp "$LOG" "$CHECK_PANIC_DIR/$panic_stamp-log.txt"; then
      echo "   could not keep the log in $CHECK_PANIC_DIR" >&2
      return 0
   fi
   if [ -n "${CHECK_MAPS:-}" ]; then
      # How to read a frame, checked against a named libphoenix frame (T58).
      {
         echo "# A frame's address minus the start of its file's line with offset 00000000"
         echo "# is the address in that file: addr2line -f -C -e <file> 0x<address>."
         printf '%s\n' "$CHECK_MAPS"
      } >"$CHECK_PANIC_DIR/$panic_stamp-maps.txt"
   else
      echo "no maps: Discord's /proc/<pid>/maps was not read (pid '${DISCORD_PID:-}')" \
         >"$CHECK_PANIC_DIR/$panic_stamp-maps.txt"
   fi
   echo "   kept for reading the panic: $CHECK_PANIC_DIR/$panic_stamp-log.txt and $CHECK_PANIC_DIR/$panic_stamp-maps.txt" >&2
}

# Fails the check when the log has a panic or Discord is gone. Returns 1 then.
check_alive() {
   if grep -n 'panicked' "$LOG" >/dev/null 2>&1; then
      check_fail "panic after '$1':"
      grep -n 'panicked' "$LOG" | head -n 3 | cut -c 1-300 >&2
      check_keep_panic
      return 1
   fi
   if ! kill -0 "$DISCORD_PID" 2>/dev/null; then
      check_fail "Discord exited after '$1' (log: $LOG)"
      tail -n 20 "$LOG" >&2
      return 1
   fi
}

# Sends keys, waits for Discord to react, and checks it is still alive.
# Usage: check_step <what> <wtype commands...>
check_step() {
   what="$1"
   shift
   echo "-- $what"
   if ! check_keys "$@"; then
      check_fail "wtype could not send '$what'"
      return 1
   fi
   sleep 1.5
   check_snap "$what"
   check_alive "$what"
}

# Effect checks. A changed title or screen shows the key did something.
# Titles name the person's channels and servers, so they are never printed.
check_title_changes() {
   what="$1"
   shift
   before=$(check_title)
   check_step "$what" "$@" || return 1
   after=$(check_title)
   if [ "$before" = "$after" ]; then
      check_fail "'$what' left the window title as it was"
   else
      echo "   title changed"
   fi
}

# As check_title_changes, for a key whose effect depends on the account
# (an unread channel to go to): says what it saw and never fails on it.
check_title_note() {
   what="$1"
   shift
   before=$(check_title)
   check_step "$what" "$@" || return 1
   if [ "$before" = "$(check_title)" ]; then
      echo "   title unchanged (no unread channel?)"
   else
      echo "   title changed"
   fi
}

# The headless output's size, which check_bar's strip follows.
# VIMCORD_CHECK_W narrows the window, to see the status bar drop key hints.
CHECK_W="${VIMCORD_CHECK_W:-1280}"
# VIMCORD_CHECK_H sets the height, for the areas that follow it (status bar,
# double_click, the message box); CHECK_MAIN and the other fixed places below
# are measured at 800.
CHECK_H="${VIMCORD_CHECK_H:-800}"

# A checksum of the window's bottom 20 pixels, where vimcord's status bar lies.
check_bar() {
   # grim takes -o or -g, not both; HEADLESS-1 is the only output, at 0,0.
   grim -g "0,$((CHECK_H - 20)) ${CHECK_W}x20" - 2>/dev/null | cksum | cut -d ' ' -f 1
}

check_bar_changes() {
   what="$1"
   shift
   before=$(check_bar)
   check_step "$what" "$@" || return 1
   after=$(check_bar)
   if [ "$before" = "$after" ]; then
      check_fail "'$what' left the status bar as it was"
   else
      echo "   status bar changed"
   fi
}

check_screen_changes() {
   what="$1"
   shift
   before=$(check_shot)
   check_step "$what" "$@" || return 1
   after=$(check_shot)
   if [ "$before" = "$after" ]; then
      check_fail "'$what' changed nothing on screen"
   else
      echo "   screen changed"
   fi
}

# Everything left of the member list and above the status bar: the member
# list's activity timers tick every second, which no key causes.
CHECK_MAIN="0,0 1010x780"

# A checksum of the window without the member list and the status bar.
check_main() {
   grim -g "$CHECK_MAIN" - 2>/dev/null | cksum | cut -d ' ' -f 1
}

check_main_changes() {
   what="$1"
   shift
   before=$(check_main)
   check_step "$what" "$@" || return 1
   if [ "$before" = "$(check_main)" ]; then
      check_fail "'$what' changed nothing on screen"
   else
      echo "   screen changed"
   fi
}

# Checksums of the window without the member list, one every 0.2 s for
# 1.6 s, so a blinking cursor shows in both of its states.
check_shots() {
   for _ in 1 2 3 4 5 6 7 8; do
      check_main
      sleep 0.2
   done
}

# Fails when the keys change what the screen shows: no checksum after them
# matches one from before, blinking cursor or not.
check_screen_same() {
   what="$1"
   shift
   before=$(check_shots)
   check_step "$what" "$@" || return 1
   after=$(check_shots)
   for shot in $after; do
      case " $(echo $before) " in
         *" $shot "*)
            echo "   screen unchanged"
            return 0
            ;;
      esac
   done
   check_fail "'$what' changed the screen"
}

# The left part of the message box at the bottom of the message list, where
# typed text starts, inside its edge: none of the list above it (an animated
# emoji, a GIF), the focus ring and pane frame below it or the member list.
# It ends at x 792, as a DM's box is shorter than a channel's: from x 969 on
# is the DM's profile panel, which changes on its own (task T113). In a
# channel you cannot write in, a notice (a Follow bar, no permission) sits
# here instead of the box. Its y follows the window's bottom: at 800 high the
# box's inside is y 707 to 762 and its text y 726 to 743, in a channel and a
# DM alike, and the strip is y 710 to 759.
CHECK_BOX="392,$((CHECK_H - 90)) 400x50"

# Checksums of the message box, one every 0.2 s for 1.6 s, so its blinking
# cursor shows in both of its states.
check_box_shots() {
   for _ in 1 2 3 4 5 6 7 8; do
      grim -g "$CHECK_BOX" - 2>/dev/null | cksum | cut -d ' ' -f 1
      sleep 0.2
   done
}

# Returns 0 when one of the checksums in $2 is among those in $1.
check_shots_meet() {
   for shot in $2; do
      case " $(echo $1) " in
         *" $shot "*) return 0 ;;
      esac
   done
   return 1
}

# Fails when the keys change what the message box shows, blinking cursor or
# not. Whatever moves above the box does not count.
check_box_same() {
   what="$1"
   shift
   before=$(check_box_shots)
   check_step "$what" "$@" || return 1
   if check_shots_meet "$before" "$(check_box_shots)"; then
      echo "   message box unchanged"
   else
      check_fail "'$what' changed the message box"
   fi
}

# Fails when the keys leave the message box as it was.
check_box_changes() {
   what="$1"
   shift
   before=$(check_box_shots)
   check_step "$what" "$@" || return 1
   if check_shots_meet "$before" "$(check_box_shots)"; then
      check_fail "'$what' left the message box as it was"
   else
      echo "   message box changed"
   fi
}
