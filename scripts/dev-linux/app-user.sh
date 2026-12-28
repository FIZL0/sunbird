# shellcheck shell=sh
# vimcord in live Discord Phoenix in vimcord-check's headless sway, held open
# for agent-runner's app user (runner.toml's [app_user]): start it, press
# keys and click, look at screenshots, stop it. The setup, the lock and the
# cleanup are vimcord-check's own (vimcord-check.sh), so one check or one app
# user runs at a time and nothing reaches the person's desktop.
# Sourced by dev-linux.sh.

# Set for each checkout; git-ignored. agent-runner deletes app-use-shots
# after a pass too.
APP_USER_STATE="$REPO/.runner/app-use"
APP_USER_SHOTS="$REPO/.runner/app-use-shots"

app_user_usage() {
   cat <<HELP
Usage: $0 app-user <command>

  start [checkout]   Build vimcord from the checkout (default: this one) and
                     open it in Discord. Returns once it is up: minutes when
                     another vimcord-check runs or the build is cold
  key <key>...       Press keys one after the other: j, G, ?, Escape, Return,
                     Space, Tab, BackSpace, Down, ctrl+k, ctrl+shift+b
  type <text>        Type text as a person would
  click <x> <y>      Left click at that place of the screenshot
  double <x> <y>     Double click there
  wheel <x> <y> <n>  Turn the wheel n notches down there (wheelup: up)
  shot [name]        Save a screenshot and print its path
  stop               Close Discord, put the person's vimcord and settings
                     back and delete the screenshots

The window is 1280x800 (VIMCORD_CHECK_W, VIMCORD_CHECK_H). It is the
person's own account. While it is open, requests of Discord's own that would
change the account (a message, a reaction, a read mark, a setting) are dropped
before they leave, so an error Discord shows after one is this script's doing.
vimcord's own requests are not, so its keys for them (p x f + U, and Space r,
Space v m, Space v d) are refused in NORMAL, and so is typing text there:
press a key's prefix and the key in one call (key Space p). Joining voice or
a call is only noticed after it happened, and closes Discord: do not. So
does opening Discord's Voice & Video settings, which turns the microphone on.
Discord's session bus lets only the keyring through, so its Open File dialog
(Space a, Ctrl+Shift+U, the upload button), notifications and link opening
do nothing: they would open on the person's own desktop.
It closes by itself after APP_USER_MAX seconds (default 3600).
HELP
}

app_user_say() {
   echo "$*" >&2
}

# Drops the requests of Discord's own that would change the account. Prints ok
# once it is on. A plugin's requests skip these hooks: app_user_refuse has
# vimcord's keys for them.
APP_USER_GUARD_JS='(() => {
   globalThis.__appUserDropped = globalThis.__appUserDropped || 0;
   if (globalThis.__appUserGuard) return "ok";
   for (const method of ["POST", "PUT", "PATCH", "DELETE"]) {
      phoenix.discord.onRequest({ method }, req => {
         if (method === "POST" && /\/search(\/|$|\?)/.test(req.path)) return;
         globalThis.__appUserDropped++;
         return false;
      });
   }
   globalThis.__appUserGuard = true;
   return "ok";
})()'

app_user_guard() {
   case "$(check_big_eval "$APP_USER_GUARD_JS" 2>/dev/null)" in
      *ok*) return 0 ;;
   esac
   app_user_say "FAIL: could not block requests that change the account; closing"
   return 1
}

# Sets the guard as soon as the debug shell answers, so Discord's read mark
# for the channel it opens on is dropped too, not only those after sign-in.
app_user_guard_early() {
   while ! check_big_eval "$APP_USER_GUARD_JS" 2>/dev/null | grep -q ok; do
      sleep 0.3
   done
}

# Whether a program named $1 records sound now, as Discord does in a voice
# channel or a call: yes, no or unknown. Discord's API tells only bots whether
# an account is in voice, and joining does not go through the guard. Discord's
# Voice & Video settings page records too, for its mic meter.
# A program that records through PipeWire itself, as Discord does, is named
# only by its client; one that uses PulseAudio's interface has no client
# listed and its stream names it.
app_user_records() {
   app_user_streams=$(pactl -f json list source-outputs 2>/dev/null) || { echo unknown; return 0; }
   # After the streams, so the client of each one is there.
   app_user_clients=$(pactl -f json list clients 2>/dev/null) || { echo unknown; return 0; }
   printf '%s\n' "$app_user_streams" "$app_user_clients" | jq -rs --arg name "$1" \
      '(.[1] | map(select(.properties["application.process.binary"] == $name) | .index | tostring)) as $clients
      | if any(.[0][]; .properties["application.process.binary"] == $name
         or ((.client | tostring) as $client | any($clients[]; . == $client))) then "yes" else "no" end' \
      2>/dev/null || echo unknown
}

# Gives Discord a session bus of its own: the person's, through
# xdg-dbus-proxy, with only the keyring (where Discord keeps its sign-in) let
# through. Discord's Open File dialog (Space a, Ctrl+Shift+U, its upload
# button), its notifications and its link opening go to portals and services
# drawn on the person's desktop, not in the headless sway, so they are hidden
# from it (T140). Sets APP_USER_PROXY to the proxy's pid.
app_user_private_bus() {
   if ! command -v xdg-dbus-proxy >/dev/null 2>&1; then
      app_user_say "Needs xdg-dbus-proxy (Arch: pacman -S xdg-dbus-proxy), so Discord's Open File dialog stays off the person's desktop"
      return 1
   fi
   XDG_RUNTIME_DIR="${XDG_RUNTIME_DIR:-/run/user/$(id -u)}"
   app_user_bus_from="${DBUS_SESSION_BUS_ADDRESS:-unix:path=$XDG_RUNTIME_DIR/bus}"
   # In the runtime folder: a socket's path has at most 107 bytes.
   app_user_bus="$XDG_RUNTIME_DIR/sunbird-app-user-bus.$$"
   rm -f "$app_user_bus"
   xdg-dbus-proxy "$app_user_bus_from" "$app_user_bus" --filter \
      --talk=org.freedesktop.secrets >"$APP_USER_STATE/bus.log" 2>&1 </dev/null 9>&- &
   APP_USER_PROXY=$!
   tries=0
   while [ ! -S "$app_user_bus" ]; do
      if [ "$tries" -ge 50 ] || ! kill -0 "$APP_USER_PROXY" 2>/dev/null; then
         app_user_say "xdg-dbus-proxy did not start:"
         cat "$APP_USER_STATE/bus.log" >&2
         return 1
      fi
      sleep 0.1
      tries=$((tries + 1))
   done
   DBUS_SESSION_BUS_ADDRESS="unix:path=$app_user_bus"
   export DBUS_SESSION_BUS_ADDRESS
}

app_user_private_bus_end() {
   kill "$APP_USER_PROXY" 2>/dev/null || true
   wait "$APP_USER_PROXY" 2>/dev/null || true
   rm -f "$app_user_bus"
}

# The background half: holds the lock and Discord until stop.
app_user_serve() {
   vimcord_check_lock || exit 1
   # Held from here until the person's files are back, not only until
   # vimcord_check's own shell ends.
   vimcord_check_lock() { :; }
   vimcord_check_await_previous
   if vimcord_check_discord_up; then
      app_user_say "Discord Phoenix is running; close it first"
      exit 1
   fi
   # Before the person's files are kept aside, so a failure leaves none there.
   app_user_private_bus || exit 1
   # Built from another checkout into this one's target folder: warm.
   CARGO_TARGET_DIR="$TARGET"
   export CARGO_TARGET_DIR
   REPO="$1"
   for kept in plugins.json plugins/vimcord.wasm; do
      [ -f "$DATA/$kept" ] && cp -p "$DATA/$kept" "$APP_USER_STATE/${kept##*/}"
   done
   # In place of vimcord-check's Ctrl+K Return and its steps: Discord stays
   # as it came up, for the app user.
   check_open_channel() { app_user_guard; }
   check_honeypot_leave() { :; }
   check_app_user_steps() {
      printf '%s %s\n' "$WAYLAND_DISPLAY" "$SWAYSOCK" >"$APP_USER_STATE/ready"
      app_user_end=$(($(date +%s) + ${APP_USER_MAX:-3600}))
      while [ ! -e "$APP_USER_STATE/stop" ] && [ "$(date +%s)" -lt "$app_user_end" ]; do
         check_alive "the app user's last key" || break
         case "$(app_user_records discord-phoenix)" in
            no) ;;
            yes)
               app_user_say "Discord records sound: a voice channel or a call was joined, or its Voice & Video settings opened, so it is closed"
               break
               ;;
            *)
               app_user_say "Cannot tell whether Discord is in a voice channel (pactl), so it is closed"
               break
               ;;
         esac
         sleep 1
      done
      rm -f "$APP_USER_STATE/ready"
   }
   VIMCORD_CHECK_AREAS=app_user
   VIMCORD_CHECK_SHOTS="$APP_USER_SHOTS"
   # Not '|| status': that would turn set -e off inside, and a failed build
   # would open the plugin built before.
   app_user_guard_early 9>&- &
   app_user_early=$!
   set +e
   (set -e; vimcord_check "${APP_USER_PROFILE:-dev-fast}")
   app_user_status=$?
   kill "$app_user_early" 2>/dev/null
   app_user_private_bus_end
   set -e
   # Also after a timeout or a crash, when nobody runs stop.
   app_user_drop_shots
   for kept in plugins.json plugins/vimcord.wasm; do
      if [ -f "$APP_USER_STATE/${kept##*/}" ]; then
         # Renamed over, so a kill midway leaves a whole file.
         cp -p "$APP_USER_STATE/${kept##*/}" "$DATA/$kept.app-user"
         mv -f "$DATA/$kept.app-user" "$DATA/$kept"
         rm -f "$APP_USER_STATE/${kept##*/}"
      fi
   done
   echo "The person's vimcord and settings are back"
   exit "$app_user_status"
}

app_user_drop_shots() {
   find "$APP_USER_SHOTS" -type f -name '*.png' -delete 2>/dev/null || true
}

app_user_running() {
   [ -s "$APP_USER_STATE/pid" ] && kill -0 "$(cat "$APP_USER_STATE/pid")" 2>/dev/null
}

app_user_start() {
   from=$(CDPATH='' cd -- "${1:-$REPO}" && pwd)
   if [ ! -d "$from/plugins/vimcord" ]; then
      app_user_say "No vimcord in $from"
      exit 1
   fi
   if app_user_running; then
      app_user_say "Already started; stop it first"
      exit 1
   fi
   mkdir -p "$APP_USER_STATE" "$APP_USER_SHOTS"
   if [ -e "$APP_USER_STATE/plugins.json" ] || [ -e "$APP_USER_STATE/vimcord.wasm" ]; then
      app_user_say "A pass that was killed left the person's files in $APP_USER_STATE: put them back in Discord's sunbird folder first"
      exit 1
   fi
   rm -f "$APP_USER_STATE/ready" "$APP_USER_STATE/stop"
   setsid sh "$REPO/scripts/dev-linux.sh" app-user _serve "$from" >"$APP_USER_STATE/serve.log" 2>&1 </dev/null &
   echo $! >"$APP_USER_STATE/pid"
   while [ ! -s "$APP_USER_STATE/ready" ]; do
      if ! app_user_running; then
         app_user_say "It did not start:"
         tail -n 15 "$APP_USER_STATE/serve.log" >&2
         exit 1
      fi
      sleep 1
   done
   echo "vimcord is up in Discord. Look at it with: $0 app-user shot"
}

# The lines a client command needs: dev-linux.sh's functions and the
# headless sway.
app_user_client() {
   if ! app_user_running || [ ! -s "$APP_USER_STATE/ready" ]; then
      app_user_say "vimcord is not running: run stop, then start (why it ended is in $APP_USER_STATE/serve.log)"
      exit 1
   fi
   read -r WAYLAND_DISPLAY SWAYSOCK <"$APP_USER_STATE/ready"
   export WAYLAND_DISPLAY SWAYSOCK
}

# Whether vimcord's status bar says INSERT: its mode block is green (NORMAL's
# is blue) in system24, which vimcord-check's setup saves as Colors.
app_user_insert() {
   app_user_rgb=$(grim -t ppm -g "4,$((CHECK_H - 12)) 1x1" - 2>/dev/null | tail -c 3 | od -An -tu1)
   # shellcheck disable=SC2086 # Three numbers.
   set -- $app_user_rgb
   [ $# -eq 3 ] && [ "$2" -gt "$1" ] && [ "$2" -gt "$3" ]
}

# Why these keys may not be pressed, before any of them is: in NORMAL,
# vimcord's keys that change the account. Prints nothing when they may.
app_user_refuse() {
   app_user_insert && return 0
   app_user_two=""
   app_user_one=""
   for each in "$@"; do
      case "$app_user_two $app_user_one $each" in
         *" Space r"|*"Space v m"|*"Space v d")
            echo "$app_user_one $each changes the account"
            return 0
            ;;
      esac
      case "$each" in
         p|x|f|+|U|plus|shift+u|shift+equal|shift+plus)
            case "$app_user_one" in
               Space|space) ;;
               *)
                  echo "$each changes the account (pin, delete, forward, react, mark unread)"
                  return 0
                  ;;
            esac
            ;;
      esac
      app_user_two=$app_user_one
      app_user_one=$each
   done
}

# One key as wtype arguments, its Shift added for a key typed with it.
app_user_key() {
   key=$1
   mods=""
   while :; do
      case "$key" in
         ctrl+?*) mods="$mods ctrl" ;;
         shift+?*) mods="$mods shift" ;;
         alt+?*) mods="$mods alt" ;;
         *) break ;;
      esac
      key=${key#*+}
   done
   case "$key" in
      [A-Z])
         mods="$mods shift"
         key=$(printf %s "$key" | tr 'A-Z' 'a-z')
         ;;
      '?') mods="$mods shift" key=slash ;;
      ':') mods="$mods shift" key=semicolon ;;
      '+') mods="$mods shift" key=equal ;;
      '"') mods="$mods shift" key=apostrophe ;;
      '<') mods="$mods shift" key=comma ;;
      '>') mods="$mods shift" key=period ;;
      '{') mods="$mods shift" key=bracketleft ;;
      '}') mods="$mods shift" key=bracketright ;;
      '/') key=slash ;;
      ';') key=semicolon ;;
      ',') key=comma ;;
      '.') key=period ;;
      '=') key=equal ;;
      '-') key=minus ;;
      '[') key=bracketleft ;;
      ']') key=bracketright ;;
      "'") key=apostrophe ;;
      '`') key=grave ;;
      Space) key=space ;;
      Enter) key=Return ;;
      Esc) key=Escape ;;
      Backspace) key=BackSpace ;;
   esac
   set --
   for mod in $mods; do set -- "$@" -M "$mod"; done
   set -- "$@" -k "$key"
   for mod in $mods; do set -- "$@" -m "$mod"; done
   check_keys "$@"
}

# Usage: app_user <command> [arguments]
app_user() {
   app_user_cmd=${1:-help}
   [ $# -eq 0 ] || shift
   case "$app_user_cmd" in
      _serve)
         app_user_serve "$1"
         ;;
      start)
         app_user_start "${1:-}"
         ;;
      key)
         app_user_client
         app_user_why=$(app_user_refuse "$@")
         if [ -n "$app_user_why" ]; then
            app_user_say "Not pressed: $app_user_why"
            exit 1
         fi
         for each in "$@"; do
            app_user_key "$each"
         done
         ;;
      type)
         app_user_client
         if ! app_user_insert; then
            app_user_say "Not typed: vimcord is not in INSERT, so its keys would act on the text"
            exit 1
         fi
         check_keys -- "$(printf %s "$*" | tr -d '\n\r')"
         ;;
      click|double)
         app_user_client
         check_pointer move "$1" "$2" wait 200 "$app_user_cmd" wait 200
         ;;
      wheel|wheelup)
         app_user_client
         check_pointer move "$1" "$2" wait 200 "$app_user_cmd" "$3" wait 200
         ;;
      shot)
         app_user_client
         n=$(find "$APP_USER_SHOTS" -name '*.png' | wc -l)
         out="$APP_USER_SHOTS/$(printf '%03d' $((n + 1)))-$(printf %s "${1:-shot}" | tr -c 'A-Za-z0-9-' _).png"
         grim -o HEADLESS-1 "$out"
         echo "$out"
         ;;
      stop)
         if app_user_running; then
            : >"$APP_USER_STATE/stop"
            # Discord gets 30 s to exit, before it is killed.
            tries=0
            while app_user_running && [ "$tries" -lt 120 ]; do
               sleep 1
               tries=$((tries + 1))
            done
            if app_user_running; then
               app_user_say "It still runs after 2 minutes (pid $(cat "$APP_USER_STATE/pid"), log: $APP_USER_STATE/serve.log)"
               exit 1
            fi
         fi
         rm -f "$APP_USER_STATE/pid" "$APP_USER_STATE/stop" "$APP_USER_STATE/ready"
         app_user_drop_shots
         tail -n 4 "$APP_USER_STATE/serve.log" 2>/dev/null || true
         echo "Stopped; the screenshots are deleted"
         ;;
      *)
         app_user_usage
         ;;
   esac
}
