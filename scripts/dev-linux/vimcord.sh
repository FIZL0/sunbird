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
Then try the keys with plugins/vimcord/FEEL.md.

Needs Discord Phoenix on PATH as discord-phoenix, an AppImage in a usual
folder, or DISCORD_APP=/path/to/Discord.AppImage.
HELP
}

# Turns a plugin on once the debug shell answers. The choice is saved, so
# later launches keep it on.
enable_plugin() {
   name="$1"
   deadline=$(($(date +%s) + 60))
   while ! api /health >/dev/null 2>&1; do
      if [ "$(date +%s)" -ge "$deadline" ]; then
         echo "The debug shell did not answer in 60 s; turn $name on in Settings -> Sunbird (log: $LOG)" >&2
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
