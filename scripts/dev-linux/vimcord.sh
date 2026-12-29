# shellcheck shell=sh
# '../dev-linux.sh vimcord': build, install and turn on vimcord. Sourced by
# dev-linux.sh, whose variables and launch/find_discord/api it uses.

vimcord_usage() {
   cat <<HELP
Usage: $0 vimcord [profile]

Builds the loader (default profile: dev-fast) and plugins/vimcord, copies
vimcord.wasm into
  $DATA/plugins
relaunches Discord Phoenix, and turns vimcord on through the debug shell.
It waits up to VIMCORD_SHELL_WAIT seconds (default 300) for that shell.
Then try the keys with plugins/vimcord/FEEL.md.

Needs Discord Phoenix on PATH as discord-phoenix, in ~/.local/opt/discord-phoenix
(where Sunbird's install-discord.sh puts it), an AppImage in a usual folder,
or DISCORD_APP=/path/to/Discord.AppImage.
HELP
}

# True while this user's Discord runs, but not for the crash screen it leaves
# after a panic ('discord-phoenix --ui-crashed'), which never answers.
discord_starting() {
   for start_pid in $(pgrep -u "$(id -u)" -x discord-phoenix 2>/dev/null); do
      tr '\0' '\n' 2>/dev/null <"/proc/$start_pid/cmdline" | grep -qx -- '--ui-crashed' || return 0
   done
   return 1
}

# Turns a plugin on once the debug shell answers. The choice is saved, so
# later launches keep it on.
#
# The shell starts only after the loader has read Discord's code, before
# Discord's own main: about 10 s of a first start on an idle machine, but 53
# to 106 s on two busy cores, where a fixed 60 s gave up on a Discord that was
# still starting (task B204). So it waits up to VIMCORD_SHELL_WAIT seconds
# (default 300), and gives up early once Discord has come up and gone.
enable_plugin() {
   name="$1"
   shell_s=${VIMCORD_SHELL_WAIT:-300}
   deadline=$(($(date +%s) + shell_s))
   shell_seen=0
   shell_gone=0
   while ! api /health >/dev/null 2>&1; do
      if discord_starting; then
         shell_seen=1
         shell_gone=0
      elif [ "$shell_seen" = 1 ]; then
         # Three looks in a row: a Discord that relaunches itself is away
         # for a moment.
         shell_gone=$((shell_gone + 1))
         if [ "$shell_gone" -ge 3 ]; then
            echo "Discord exited before its debug shell answered, so $name is not turned on (log: $LOG)" >&2
            return 1
         fi
      fi
      if [ "$(date +%s)" -ge "$deadline" ]; then
         echo "The debug shell did not answer in $shell_s s; turn $name on in Settings -> Sunbird (log: $LOG)" >&2
         return 1
      fi
      sleep 1
   done
   tok=$(cat "$DATA/debug-shell-token" 2>/dev/null || true)
   if ! curl -fsS -X POST -H "X-Sunbird-Token: $tok" "http://127.0.0.1:4242/plugins/$name/enable" >/dev/null; then
      echo "Could not turn $name on; turn it on in Settings -> Sunbird (log: $LOG)" >&2
      return 1
   fi
   # The shell answers OK even for a plugin that did not load, so check the
   # list it keeps.
   if api /plugins 2>/dev/null | tr -d ' \n' | grep -q "\"name\":\"$name\",\"enabled\":true"; then
      echo "Turned $name on"
   else
      echo "$name is not on after enabling; see '$0 logs' and Settings -> Sunbird (log: $LOG)" >&2
      return 1
   fi
}

vimcord() {
   case "${1:-}" in
      -h|--help|help)
         vimcord_usage
         return
         ;;
   esac
   if ! (find_discord >/dev/null); then
      vimcord_usage >&2
      exit 1
   fi
   profile="${1:-dev-fast}"
   if [ "$profile" = release ]; then
      (cd "$REPO" && cargo build --release -p phoenix-loader)
   else
      (cd "$REPO" && cargo build --profile "$profile" -p phoenix-loader)
   fi
   # Dev packing keeps panic messages, so a trap in the keymap names itself.
   (cd "$REPO" && cargo run --quiet --release -p plugin-pack -- --dev plugins/vimcord --out "$DATA/plugins" >/dev/null)
   echo "Copied vimcord.wasm to $DATA/plugins"
   launch "$profile"
   # Discord is up and vimcord installed either way; a failed enable only warns.
   enable_plugin vimcord || true
}

# '../dev-linux.sh vimcord-install': the everyday launcher. The site's
# launcher (~/.local/share/sunbird/sunbird) downloads the upstream loader,
# which refuses vimcord's sunbird:plugin/ui import, so this installs the
# loader built here in a folder of its own, which no auto-update writes over.
VIMCORD_DATA="${XDG_DATA_HOME:-$HOME/.local/share}"
VIMCORD_HOME="$VIMCORD_DATA/sunbird-vimcord"
VIMCORD_ENTRY="$VIMCORD_DATA/applications/sunbird-vimcord.desktop"

vimcord_install_usage() {
   cat <<HELP
Usage: $0 vimcord-install
       $0 vimcord-uninstall

vimcord-install builds the release loader and vimcord from this checkout,
copies the loader and a launcher into
  $VIMCORD_HOME
vimcord.wasm into
  $DATA/plugins
and adds the menu entry "Sunbird (vimcord)" at
  $VIMCORD_ENTRY
It does not start or close Discord. Run it again after pulling to update.

vimcord-uninstall removes that folder, the menu entry and vimcord.wasm.
The site's Sunbird launcher is left as it is.

Needs Discord Phoenix on PATH as discord-phoenix, in ~/.local/opt/discord-phoenix
(where Sunbird's install-discord.sh puts it), an AppImage in a usual folder,
or DISCORD_APP=/path/to/Discord.AppImage.
HELP
}

vimcord_install() {
   case "${1:-}" in
      -h|--help|help)
         vimcord_install_usage
         return
         ;;
   esac
   # LD_PRELOAD splits on spaces and colons, and Exec= would need escaping.
   case "$VIMCORD_HOME" in
      *[[:space:]:\"\$\`\\\']*)
         echo "Can't install under $VIMCORD_HOME: set XDG_DATA_HOME to a path without spaces, colons or quotes." >&2
         exit 1
         ;;
   esac
   if ! (find_discord >/dev/null); then
      vimcord_install_usage >&2
      exit 1
   fi
   app=$(realpath "$(find_discord)")
   (cd "$REPO" && cargo build --release --locked -p phoenix-loader)
   (cd "$REPO" && cargo run --quiet --release --locked -p plugin-pack -- plugins/vimcord --out "$DATA/plugins" >/dev/null)
   mkdir -p "$VIMCORD_HOME" "$VIMCORD_DATA/applications"
   # A running Discord maps the old loader: copy beside it and rename, so the
   # file it has open is never written over.
   cp "$TARGET/release/libphoenix.so" "$VIMCORD_HOME/libphoenix.so.new"
   mv -f "$VIMCORD_HOME/libphoenix.so.new" "$VIMCORD_HOME/libphoenix.so"
   {
      echo '#!/bin/sh'
      echo '# Starts Discord Phoenix with the loader built from the vimcord fork.'
      echo '# Written by scripts/dev-linux.sh vimcord-install.'
      printf "home='%s'\n" "$VIMCORD_HOME"
      printf "discord='%s'\n" "$(printf %s "$app" | sed "s/'/'\\\\''/g")"
      if [ -n "${LIBDISCORD_DATA_DIR:-}" ]; then
         printf "export LIBDISCORD_DATA_DIR='%s'\n" "$(printf %s "$LIBDISCORD_DATA_DIR" | sed "s/'/'\\\\''/g")"
      fi
      vimcord_launcher_body
   } >"$VIMCORD_HOME/sunbird-vimcord.new"
   chmod +x "$VIMCORD_HOME/sunbird-vimcord.new"
   mv -f "$VIMCORD_HOME/sunbird-vimcord.new" "$VIMCORD_HOME/sunbird-vimcord"
   # No MimeType or StartupWMClass: discord:// links and the dock's window
   # match stay with the site's Sunbird entry.
   cat >"$VIMCORD_ENTRY" <<ENTRY
[Desktop Entry]
Type=Application
Name=Sunbird (vimcord)
Comment=Discord with Sunbird and vimcord, built from the vimcord fork
Exec="$VIMCORD_HOME/sunbird-vimcord" %U
Icon=com.discord.libdiscord
Terminal=false
Categories=Network;InstantMessaging;
ENTRY
   command -v update-desktop-database >/dev/null && update-desktop-database "$VIMCORD_DATA/applications" || true
   echo "Installed the loader and launcher in $VIMCORD_HOME"
   echo "Copied vimcord.wasm to $DATA/plugins"
   echo "Open \"Sunbird (vimcord)\" from your app menu. The first time, turn vimcord on"
   echo "in User Settings -> Sunbird; Sunbird remembers it."
}

# The launcher after its settings. Quoted, so nothing here is expanded now.
vimcord_launcher_body() {
   cat <<'BODY'
if [ ! -f "$home/libphoenix.so" ]; then
   msg="Sunbird (vimcord) is not installed: run scripts/dev-linux.sh vimcord-install again."
   command -v notify-send >/dev/null 2>&1 && notify-send -a Sunbird Sunbird "$msg"
   echo "$msg" >&2
   exit 1
fi
# A second Discord hands off to the running one and exits, so one running
# without this loader (the site's Sunbird, or plain Discord) is restarted.
pids= ours=
exes=$(QUOTING_STYLE=literal ls -l /proc/[0-9]*/exe 2>/dev/null | D=" -> $discord" awk '
   substr($0, index($0, " -> ")) == ENVIRON["D"] {
      match($0, /\/proc\/[0-9]+\/exe/); print substr($0, RSTART, RLENGTH - 4) }')
envs=$(grep -lxzF "APPIMAGE=$discord" /proc/[0-9]*/environ 2>/dev/null | sed 's|/environ$||')
for p in $(printf '%s\n' $exes $envs | sort -u); do
   pids="$pids ${p#/proc/}"
   grep -qF "$home/libphoenix.so" "$p/maps" 2>/dev/null && ours=1
done
if [ -n "$pids" ] && [ -z "$ours" ]; then
   kill $pids 2>/dev/null
   for _ in 1 2 3 4 5 6 7 8 9 10; do
      alive=
      for pid in $pids; do kill -0 "$pid" 2>/dev/null && alive=1; done
      [ -z "$alive" ] && break
      sleep 0.5
   done
fi
export LD_PRELOAD="$home/libphoenix.so${LD_PRELOAD:+:$LD_PRELOAD}"
exec "$discord" "$@"
BODY
}

vimcord_uninstall() {
   rm -f "$VIMCORD_HOME/libphoenix.so" "$VIMCORD_HOME/libphoenix.so.new" \
      "$VIMCORD_HOME/sunbird-vimcord" "$VIMCORD_HOME/sunbird-vimcord.new" \
      "$VIMCORD_ENTRY" "$DATA/plugins/vimcord.wasm"
   rmdir "$VIMCORD_HOME" 2>/dev/null || true
   command -v update-desktop-database >/dev/null && update-desktop-database "$VIMCORD_DATA/applications" || true
   echo "Removed $VIMCORD_HOME, the \"Sunbird (vimcord)\" menu entry and vimcord.wasm."
   echo "Discord and the site's Sunbird launcher were not changed."
}
