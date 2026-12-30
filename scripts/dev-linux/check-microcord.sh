#!/usr/bin/env bash
# vimcord's checks that change an account, run against Microcord's
# disposable accounts and never the person's own. See usage below.
set -euo pipefail

REPO=$(cd -- "$(dirname -- "$0")/../.." && pwd)
FILES=$REPO/scripts/microcord

usage() {
   cat <<HELP
Usage: $0 [area ...]

Runs vimcord-check (scripts/dev-linux.sh vimcord-check) in a private user,
network, mount and process namespace with only loopback, against a local
Microcord seeded with disposable accounts (scripts/microcord): no sudo, no
real Discord, and nothing of the person's own account or desktop. Then it
runs these areas of scripts/microcord/vimcord-steps.sh (default: the first five),
prints each one's result and fails when one fails:

  mc_react        + on a message then Return adds the reaction, and + then
                  a mouse click on an emoji closes the picker (F38a1b), and
                  vimcord comes back to NORMAL, as after a click outside it,
                  but not after one on its category buttons (B184)
  mc_first_gg     with j j G, then g g, as the first keys in a long DM list,
                  g g goes by the wheel and rings Friends (B185)
  mc_dm_send      in a DM, i, a word, Escape, Return sends the draft with
                  no toast, and the numpad's Enter sends it too (B125)
  mc_look         vimcord-check's look area in a DM whose name holds ' | ',
                  and its member list step from a group DM named so (B157)
  mc_click_open   a click on a server icon outside any server folder, then
                  at once G k k k, leaves the cursor's bar on screen (B182)
  mc_hold         a k held for 2 s in a channel of 150 messages keeps up with
                  the key repeats until the oldest message loaded (B111);
                  not in the default run, as it measures time. For a loaded
                  machine: MICROCORD_HOLD_LOOPS=6 taskset -c 0,1 $0 mc_hold
  mc_tall         a held k, and single ones, get past messages taller than
                  the screen (B111); not in the default run either
  mc_wheel        j, k, L and Ctrl-y after a mouse wheel, and u, d and the Ctrl
                  scroll keys, keep the message cursor on a row that shows,
                  not one behind the message box or cut off at the top
                  (B194, B196 to B198, B201), and H, M and L do so as the first
                  key in a channel (B199); not in the default run either
  mc_ends         gg then j, and G then k, 10 times each in a channel opened
                  where a wheel left it, land next to the oldest and the
                  newest message (B200); not in the default run either
  mc_new_keyboard keys vimcord sends while virtual pointers and keyboards come
                  and go, so that Discord keeps replacing its wl_keyboard, do
                  not crash it (B202); not in the default run. Run it with
                  GLIBC_TUNABLES=glibc.malloc.perturb=165, which makes any use
                  of freed memory fail
  mc_touchpad     after a two-finger scroll up on a touchpad, k puts the
                  message cursor on a row that shows (T164); not in the
                  default run. It makes a kernel touchpad and keyboard, so it
                  needs what VIMCORD_CHECK_KEYBOARD=kernel does
  mc_touchpad_g   G after a long two-finger scroll up goes to the channel's
                  newest message, which Discord had dropped (B398); not in the
                  default run, and it needs what mc_touchpad does
  mc_voice        2, G or Ctrl-d, Return joins a voice channel of Microcord's
                  own voice server, and the check tools see Discord record
                  sound there, muted too (T159). Discord gets a silent
                  microphone, never the person's; not in the default run.
                  Needs pipewire, wireplumber, pipewire-pulse and pactl too

Needs: Discord Phoenix (as for '$0 vimcord'), the cargo toolchain, sway,
swaymsg, wtype, grim, jq, socat, openssl, curl, python3, dbus-daemon,
gnome-keyring-daemon, secret-tool, busctl, unshare and ip, and PostgreSQL's
initdb and postgres: on PATH, in SUNBIRD_PG_BIN, or unpacked under
~/.cache/sunbird/postgresql/usr/bin (scripts/microcord/README.md says how).
Microcord's dcb comes from MICROCORD_DCB, or is cloned at flake.lock's
revision and built under ~/.cache/sunbird the first time.

MICROCORD_LAG_MS=50 (needs tc) makes every packet between Discord and
Microcord take that long, as over a real network: a channel opened for the
first time then draws late (mc_click_open, B183), and a held k waits longer
for older messages (mc_hold, B111).

VIMCORD_CHECK_KEYBOARD=kernel sends the keys from a kernel keyboard in place
of wtype ('scripts/dev-linux.sh vimcord-check --help' says how and what it
needs), for a check that asks for a physical keyboard.

Screenshots and the logs go to MICROCORD_CHECK_OUT (default: a new
~/.cache/sunbird/microcord-check.* folder). They show only the disposable
accounts.
HELP
}

# Microcord's dcb at the revision flake.lock pins, built once.
microcord_dcb() {
   if [[ -n ${MICROCORD_DCB:-} ]]; then
      realpath -e "$MICROCORD_DCB"
      return
   fi
   local cache=$HOME/.cache/sunbird rev
   rev=$(jq -r '.nodes.microcord.locked.rev' "$REPO/flake.lock")
   local src=$cache/microcord-server dcb=$cache/microcord-target/debug/dcb
   if [[ ! -d $src/.git ]]; then
      mkdir -p "$cache"
      git clone -q https://github.com/microcord/server "$src" >&2
   fi
   if [[ $(git -C "$src" rev-parse HEAD) != "$rev" ]]; then
      git -C "$src" fetch -q origin >&2
      git -C "$src" checkout -q "$rev" >&2
   fi
   (cd "$src" && cargo build --locked --quiet --bin dcb --target-dir "$cache/microcord-target" >&2)
   echo "$dcb"
}

# The folder with PostgreSQL's initdb and postgres.
pg_bin() {
   local dir
   for dir in "${SUNBIRD_PG_BIN:-}" "$(pg_config --bindir 2>/dev/null || true)" \
      "$HOME/.cache/sunbird/postgresql/usr/bin"; do
      if [[ -n $dir && -x $dir/initdb && -x $dir/postgres ]]; then
         echo "$dir"
         return
      fi
   done
   echo "check-microcord needs PostgreSQL's initdb and postgres (see scripts/microcord/README.md)" >&2
   return 1
}

# Outside the namespaces: everything that needs the network or the person's
# own folders, then the namespaces.
outside() {
   case "${1:-}" in
      -h|--help|help)
         usage
         return
         ;;
   esac
   local tool
   for tool in sway swaymsg wtype grim jq socat openssl curl python3 dbus-daemon \
      gnome-keyring-daemon secret-tool busctl unshare ip; do
      if ! command -v "$tool" >/dev/null 2>&1; then
         echo "check-microcord needs $tool" >&2
         return 1
      fi
   done
   if [[ " $* " == *" mc_voice "* ]]; then
      for tool in pipewire wireplumber pipewire-pulse pactl; do
         if ! command -v "$tool" >/dev/null 2>&1; then
            echo "check-microcord's mc_voice needs $tool" >&2
            return 1
         fi
      done
   fi
   if [[ " $* " == *" mc_touchpad"* ]]; then
      export VIMCORD_CHECK_KEYBOARD=kernel VIMCORD_CHECK_TOUCHPAD=1
   fi
   local dcb pg out
   dcb=$(microcord_dcb)
   pg=$(pg_bin)
   out=${MICROCORD_CHECK_OUT:-$(mkdir -p "$HOME/.cache/sunbird" && mktemp -d "$HOME/.cache/sunbird/microcord-check.XXXXXX")}
   mkdir -p "$out"
   out=$(realpath "$out")
   # Found here: the guest's HOME is a stand-in, where dev-linux.sh's search
   # for an install under the home folder finds nothing.
   if [[ -z ${DISCORD_APP:-} ]]; then
      DISCORD_APP=$(command -v discord-phoenix 2>/dev/null || echo "$HOME/.local/opt/discord-phoenix/bin/discord-phoenix")
   fi
   if [[ ! -f $DISCORD_APP ]]; then
      echo "check-microcord needs Discord Phoenix: set DISCORD_APP=/path/to/discord-phoenix" >&2
      return 1
   fi
   export DISCORD_APP
   # What vimcord-check builds in the guest, built here where crates can be
   # fetched: inside, cargo runs offline and finds nothing to do.
   (cd "$REPO" && cargo build --quiet --profile dev-fast -p phoenix-loader)
   (cd "$REPO" && cargo run --quiet --release -p plugin-pack -- --dev plugins/vimcord --out "$out/plugins" >/dev/null)
   rm -f "$out/plugins/vimcord.wasm"
   rmdir "$out/plugins"
   echo "Microcord: $dcb; PostgreSQL: $pg; screenshots and logs: $out"
   # The user namespace maps the person to root, which may mount and bring
   # the loopback up; the guest maps them back to their own id below.
   exec unshare --user --map-root-user --net --mount --pid --fork --kill-child --mount-proc \
      bash "$0" --root "$(id -u)" "$(id -g)" "$dcb" "$pg" "$out" \
      "${CARGO_HOME:-$HOME/.cargo}" "${RUSTUP_HOME:-$HOME/.rustup}" "$@"
}

# Root of the new namespaces only: a private /tmp and hosts file, loopback.
as_root() {
   local uid=$1 gid=$2
   shift 2
   mount -t tmpfs -o mode=1777 tmpfs /tmp
   ip link set lo up
   if [[ -n ${MICROCORD_LAG_MS:-} ]]; then
      # Only Discord's own traffic, port 443: a delay on all of loopback
      # held up the client itself, and a held key with it.
      local port
      tc qdisc add dev lo root handle 1: prio bands 4
      tc qdisc add dev lo parent 1:4 netem delay "${MICROCORD_LAG_MS}ms"
      for port in dport sport; do
         tc filter add dev lo parent 1: protocol ip u32 match ip "$port" 443 0xffff flowid 1:4
      done
   fi
   sysctl -qw net.ipv4.ip_unprivileged_port_start=0
   echo "127.0.0.1 localhost discord.com gateway.discord.gg remote-auth-gateway.discord.gg cdn.discordapp.com media.discordapp.net voice.discord.gg" >/tmp/hosts
   mount --bind /tmp/hosts /etc/hosts
   # nsswitch's resolve module asks the host's systemd-resolved, which reads
   # the host's hosts file and answers discord.com's real address: with its
   # socket gone, names fall through to the files module and the file above.
   if [[ -d /run/systemd/resolve ]]; then
      mount -t tmpfs -o mode=755 tmpfs /run/systemd/resolve
   fi
   # mc_voice records: never from the person's microphone.
   if [[ " $* " == *" mc_voice "* ]]; then
      mount -t tmpfs -o mode=755 tmpfs /dev/snd
   fi
   # PostgreSQL refuses to run as root. env -i: nothing of the person's
   # session reaches the guest. An inherited XDG_DATA_HOME once pointed the
   # guest's gnome-keyring-daemon at the person's own ~/.local/share/keyrings,
   # where it wrote a new login keyring over theirs (task T143).
   exec unshare --user --map-user="$uid" --map-group="$gid" \
      env -i PATH="$PATH" LANG=C.UTF-8 DISCORD_APP="$DISCORD_APP" \
      ${MICROCORD_HOLD_LOOPS:+MICROCORD_HOLD_LOOPS="$MICROCORD_HOLD_LOOPS"} \
      ${VIMCORD_CHECK_KEYBOARD:+VIMCORD_CHECK_KEYBOARD="$VIMCORD_CHECK_KEYBOARD"} \
      ${VIMCORD_CHECK_TOUCHPAD:+VIMCORD_CHECK_TOUCHPAD="$VIMCORD_CHECK_TOUCHPAD"} \
      ${VIMCORD_SHELL_WAIT:+VIMCORD_SHELL_WAIT="$VIMCORD_SHELL_WAIT"} \
      ${GLIBC_TUNABLES:+GLIBC_TUNABLES="$GLIBC_TUNABLES"} \
      ${VIMCORD_CHECK_W:+VIMCORD_CHECK_W="$VIMCORD_CHECK_W"} \
      ${VIMCORD_CHECK_H:+VIMCORD_CHECK_H="$VIMCORD_CHECK_H"} \
      bash "$0" --guest "$@"
}

# The guest: Microcord, its fixture and vimcord-check, on loopback only.
guest() {
   local dcb=$1 pg=$2 out=$3
   export CARGO_HOME=$4 RUSTUP_HOME=$5
   shift 5
   # The checks write to accounts: never on the host's network.
   if [[ $(ip -o link show | wc -l) != 1 || ! -e /tmp/hosts ]]; then
      echo "check-microcord: not in its own network namespace" >&2
      return 1
   fi
   umask 077
   # Every XDG folder in the private /tmp, so no tool started here (the
   # keyring, sway, Discord) writes to the person's own.
   export HOME=/tmp/mc/home XDG_RUNTIME_DIR=/tmp/mc/run TMPDIR=/tmp
   export XDG_DATA_HOME=$HOME/.local/share XDG_CONFIG_HOME=$HOME/.config \
      XDG_CACHE_HOME=$HOME/.cache XDG_STATE_HOME=$HOME/.local/state
   mkdir -p "$HOME" "$XDG_RUNTIME_DIR" /tmp/mc/data/sunbird/plugins
   cd /tmp/mc
   export PATH="$pg:$CARGO_HOME/bin:$PATH" PYTHONPATH=$FILES PYTHONDONTWRITEBYTECODE=1
   # shellcheck source=../microcord/backend.sh
   source "$FILES/backend.sh"
   export DBUS_SESSION_BUS_ADDRESS=unix:path=$XDG_RUNTIME_DIR/bus
   dbus-daemon --session --fork --address="$DBUS_SESSION_BUS_ADDRESS" 2>/dev/null
   if [[ " $* " == *" mc_voice "* ]]; then
      # shellcheck source=../microcord/voice.sh
      source "$FILES/voice.sh"
      voice_backend
   fi
   start_microcord "$dcb" /tmp/mc/data "$FILES" 18080
   export MICROCORD_DATA=/tmp/mc/data
   python3 "$FILES/vimcord.py" seed /tmp/mc/data
   start_tls_proxy 18080
   python3 "$FILES/fixture.py" keyring /tmp/mc/data
   echo onboarded=true >/tmp/mc/data/sunbird/launcher.conf
   local areas="$*"
   [[ -n $areas ]] || areas="mc_react mc_dm_send mc_look mc_click_open mc_first_gg"
   echo "Microcord ready; vimcord-check runs: $areas"
   LIBDISCORD_DATA_DIR=/tmp/mc/data CARGO_NET_OFFLINE=true \
      VIMCORD_CHECK_STEPS="$FILES/vimcord-steps.sh" VIMCORD_CHECK_AREAS="mc_start $areas mc_end" \
      VIMCORD_CHECK_SHOTS="$out/shots" SUNBIRD_LOG="$out/discord.log" \
      VIMCORD_CHECK_PANICS="$out/panics" VIMCORD_CHECK_WAIT=0 \
      sh "$REPO/scripts/dev-linux.sh" vimcord-check
}

case "${1:-}" in
   --root)
      shift
      as_root "$@"
      ;;
   --guest)
      shift
      guest "$@"
      ;;
   *)
      outside "$@"
      ;;
esac
