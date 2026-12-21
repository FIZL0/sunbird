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
person's own account. While it is open every request that would change the
account (a message, a reaction, a read mark, a setting on Discord's servers)
is dropped before it leaves, so an error Discord shows after one is this
script's doing. Joining voice does not go through those requests: do not.
It closes by itself after APP_USER_MAX seconds (default 3600).
HELP
}

app_user_say() {
   echo "$*" >&2
}

# Drops every request that would change the account. Prints ok once it is on.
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
         sleep 1
      done
      rm -f "$APP_USER_STATE/ready"
   }
   VIMCORD_CHECK_AREAS=app_user
   VIMCORD_CHECK_SHOTS="$APP_USER_SHOTS"
   # Not '|| status': that would turn set -e off inside, and a failed build
   # would open the plugin built before.
   set +e
   (set -e; vimcord_check "${APP_USER_PROFILE:-dev-fast}")
   app_user_status=$?
   set -e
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
      app_user_say "vimcord is not running: start it first (its log: $APP_USER_STATE/serve.log)"
      exit 1
   fi
   read -r WAYLAND_DISPLAY SWAYSOCK <"$APP_USER_STATE/ready"
   export WAYLAND_DISPLAY SWAYSOCK
}

# After what can join a voice channel (a click, Return): asks Discord whether
# the account is in one of the open server's, and closes Discord when it is,
# which leaves it. Joining does not go through the requests the guard drops.
app_user_after() {
   app_user_title=$(check_title)
   case "$app_user_title" in
      *" | "*" - Discord") ;;
      *) return 0 ;;
   esac
   app_user_guild=${app_user_title#*" | "}
   if [ "$(check_big_in_voice "${app_user_guild%" - Discord"}" 2>/dev/null)" = yes ]; then
      : >"$APP_USER_STATE/stop"
      app_user_say "That joined a voice channel, so Discord is closed. Run stop, then start again, and do not do that"
      exit 1
   fi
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
         for each in "$@"; do
            app_user_key "$each"
            [ "$each" != Return ] && [ "$each" != Enter ] || app_user_after
         done
         ;;
      type)
         app_user_client
         check_keys -- "$*"
         ;;
      click|double)
         app_user_client
         check_pointer move "$1" "$2" wait 200 "$app_user_cmd" wait 200
         app_user_after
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
         find "$APP_USER_SHOTS" -type f -name '*.png' -delete 2>/dev/null || true
         tail -n 4 "$APP_USER_STATE/serve.log" 2>/dev/null || true
         echo "Stopped; the screenshots are deleted"
         ;;
      *)
         app_user_usage
         ;;
   esac
}
