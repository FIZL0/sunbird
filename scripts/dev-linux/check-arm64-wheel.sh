#!/usr/bin/env bash
# Whether vimcord's wheel scroll moves the DM list on arm64 Linux, in an
# aarch64 QEMU guest against Microcord. See usage below.
set -euo pipefail

SELF=$(realpath "$0")
REPO=$(cd -- "$(dirname -- "$SELF")/../.." && pwd)
FILES=$REPO/scripts/microcord
WIDTH=1280 HEIGHT=800
VM_SSH_PORT=2222

usage() {
   cat <<HELP
Usage: $0

Runs the Discord Phoenix web/discord.json pins for linux-aarch64, with this
checkout's Sunbird and vimcord, in an emulated aarch64 Debian guest, signed in
to a disposable Microcord account (scripts/microcord). It then presses
vimcord's g g away from the top of a long DM list, which wheels the list to
its top where that works: once before any wheel event, and once after a real
(virtual pointer) wheel, which must move the list.

Discord only ever starts in a private user, network, mount and process
namespace with only loopback, in a guest whose one way out is Microcord's TLS
proxy there: no sudo, no real Discord, nothing of the person's account.
The guest's disk is prepared first, once, with the network and no Discord.

It prints what each step did to the list and what vimcord logged, and last
one RESULT line: whether vimcord's wheel scroll moved the list before and
after the first real wheel event. It exits 0 when both answers were taken,
whatever they are, and 1 when the check could not take them.

Needs the tools below, the cargo toolchain with the
aarch64-unknown-linux-gnu target, cargo-zigbuild, zig (on PATH or in ZIG),
QEMU's qemu-system-aarch64 and qemu-img (on PATH, or a folder with an
unpacked usr/ in QEMU_ROOT), its edk2 aarch64 firmware, and Microcord's dcb
and PostgreSQL as for check-microcord.sh. About 5 GB of memory and 8 GB of
disk. Preparing the disk took 15 minutes on a busy 16-core x86-64 machine.

Downloads and the prepared disk are kept in ARM64_GUEST_DIR (default
~/.cache/sunbird/arm64-guest). Screenshots and logs go to ARM64_CHECK_OUT
(default: a new folder in there) and show only the disposable account.
HELP
}

say() {
   echo "[$(date +%H:%M:%S)] $*"
}

die() {
   echo "check-arm64-wheel: $*" >&2
   exit 1
}

# ---------------------------------------------------------------- the host

IMAGE_URL=https://cloud.debian.org/images/cloud/trixie/latest

# The QEMU command shared by both boots; the caller adds the network.
qemu() {
   local disk=$1 log=$2
   shift 2
   LD_LIBRARY_PATH=${QEMU_ROOT:+$QEMU_ROOT/usr/lib} \
      "${QEMU_ROOT:+$QEMU_ROOT/usr/bin/}qemu-system-aarch64" \
      ${QEMU_ROOT:+-L "$QEMU_ROOT/usr/share/qemu"} \
      -M virt,gic-version=3 -cpu neoverse-n1 -accel tcg,thread=multi,tb-size=1024 \
      -smp "${ARM64_GUEST_CPUS:-8}" -m "${ARM64_GUEST_MB:-5120}" \
      -bios "${QEMU_ROOT:-}/usr/share/edk2/aarch64/QEMU_EFI.fd" \
      -display none -monitor none -serial "file:$log" -device virtio-rng-pci \
      -drive "file=$disk,if=virtio,format=qcow2,cache=unsafe" "$@"
}

qemu_img() {
   LD_LIBRARY_PATH=${QEMU_ROOT:+$QEMU_ROOT/usr/lib} "${QEMU_ROOT:+$QEMU_ROOT/usr/bin/}qemu-img" "$@"
}

# Debian with what Discord and the check need, and no Discord: this boot has
# the network.
prepare_disk() {
   local dir=$1 base=$1/debian-13-genericcloud-arm64.qcow2
   [[ -f $dir/guest.qcow2 ]] && return
   if [[ ! -f $base ]]; then
      say "downloading Debian 13 for arm64"
      curl -fsSL --retry 3 -o "$dir/SHA512SUMS" "$IMAGE_URL/SHA512SUMS"
      curl -fsSL --retry 3 -o "$base.part" "$IMAGE_URL/${base##*/}"
      [[ $(sha512sum "$base.part" | cut -d' ' -f1) == "$(awk -v f="${base##*/}" '$2 == f { print $1 }' "$dir/SHA512SUMS")" ]] \
         || die "the Debian image does not match its SHA-512"
      mv "$base.part" "$base"
   fi
   [[ -f $dir/key ]] || ssh-keygen -q -t ed25519 -N '' -C arm64-guest -f "$dir/key"
   mkdir -p "$dir/seed"
   printf 'instance-id: arm64-wheel\nlocal-hostname: arm64-guest\n' >"$dir/seed/meta-data"
   cat >"$dir/seed/user-data" <<EOF
#cloud-config
users:
  - name: vim
    uid: 1000
    shell: /bin/bash
    sudo: "ALL=(ALL) NOPASSWD:ALL"
    ssh_authorized_keys: ["$(cat "$dir/key.pub")"]
package_update: true
packages: [sway, wtype, grim, jq, curl, python3, dbus-user-session, gnome-keyring, libsecret-tools,
  mesa-vulkan-drivers, libasound2t64, libpulse0, libxkbcommon0, libxkbcommon-x11-0, libwayland-client0,
  libgtk-3-0t64, fonts-dejavu-core, ca-certificates]
runcmd:
  - [systemctl, disable, --now, apt-daily.timer, apt-daily-upgrade.timer]
  - [touch, /etc/cloud/cloud-init.disabled]
  - [touch, /home/vim/prepared]
power_state: { mode: poweroff }
EOF
   say "preparing the guest's disk (first run only)"
   cp "$base" "$dir/guest.part"
   qemu_img resize -q "$dir/guest.part" 12G
   timeout "${ARM64_PREPARE_SECONDS:-5400}" bash "$SELF" --prepare-boot "$dir" \
      || die "the guest did not finish its setup (see $dir/prepare.log)"
   grep -q 'Power down' "$dir/prepare.log" || die "the guest stopped before its setup ended (see $dir/prepare.log)"
   mv "$dir/guest.part" "$dir/guest.qcow2"
   say "the guest's disk is ready"
}

# The pinned Discord Phoenix, unpacked into $1/discord.
fetch_discord() {
   local dir=$1 pin sha package
   pin=$(jq -c '.distros["linux-aarch64"]' "$REPO/web/discord.json")
   sha=$(jq -r .sha256 <<<"$pin")
   DISCORD_VERSION=$(jq -r .version <<<"$pin")
   package=$dir/$sha.distro
   [[ -f $dir/discord/$sha ]] && return
   if [[ ! -f $package ]]; then
      say "downloading Discord Phoenix $DISCORD_VERSION for linux-aarch64"
      curl -fsSL --proto =https --retry 3 -o "$package.part" "$(jq -r .url <<<"$pin")"
      mv "$package.part" "$package"
   fi
   [[ $(sha256sum "$package" | cut -d' ' -f1) == "$sha" ]] || die "$package does not match its pinned SHA-256"
   mkdir -p "$dir/discord"
   brotli -dc "$package" | tar -x -C "$dir/discord" files
   touch "$dir/discord/$sha"
}

# Sunbird's loader for arm64 Linux, as nix/release.nix links it: zig against
# glibc 2.35. sunhook-sys calls `clang` by name, so a wrapper hands that
# target's C to zig.
build_loader() {
   local dir=$1 zig
   zig=${ZIG:-$(command -v zig)} || die "needs zig: put it on PATH or set ZIG"
   mkdir -p "$dir/bin"
   ln -sfn "$zig" "$dir/bin/zig"
   cat >"$dir/bin/clang" <<EOF
#!/usr/bin/env bash
case " \$* " in
   *" --target=aarch64-unknown-linux-gnu "*) ;;
   *) exec "$(command -v clang)" "\$@" ;;
esac
args=()
for arg; do [[ \$arg == --target=* ]] || args+=("\$arg"); done
exec "$zig" cc -target aarch64-linux-gnu.2.35 "\${args[@]}"
EOF
   chmod +x "$dir/bin/clang"
   (cd "$REPO" && PATH="$dir/bin:$PATH" cargo zigbuild --quiet --locked --profile dev-fast \
      --target aarch64-unknown-linux-gnu.2.35 -p phoenix-loader)
}

outside() {
   local tool dir out dcb pg target payload
   for tool in jq curl brotli mke2fs ssh ssh-keygen socat openssl python3 unshare ip clang cargo-zigbuild; do
      command -v "$tool" >/dev/null || die "needs $tool"
   done
   dir=${ARM64_GUEST_DIR:-$HOME/.cache/sunbird/arm64-guest}
   mkdir -p "$dir"
   dir=$(realpath "$dir")
   out=${ARM64_CHECK_OUT:-$(mktemp -d "$dir/run.XXXXXX")}
   mkdir -p "$out"
   out=$(realpath "$out")
   dcb=$(realpath -e "${MICROCORD_DCB:-$HOME/.cache/sunbird/microcord-target/debug/dcb}") \
      || die "needs Microcord's dcb: run check-microcord.sh once, or set MICROCORD_DCB"
   pg=$(realpath -e "${SUNBIRD_PG_BIN:-$HOME/.cache/sunbird/postgresql/usr/bin}") \
      || die "needs PostgreSQL: see scripts/microcord/README.md, or set SUNBIRD_PG_BIN"

   say "building Sunbird for arm64 Linux, and vimcord"
   build_loader "$dir"
   (cd "$REPO" && cargo run --quiet --release -p plugin-pack -- --dev plugins/vimcord --out "$out/plugins" >/dev/null)
   fetch_discord "$dir"
   prepare_disk "$dir"

   # A read-only disk with everything the guest runs.
   target=${CARGO_TARGET_DIR:-$REPO/target}
   payload=$out/payload
   mkdir -p "$payload"
   cp -al "$dir/discord/files" "$payload/discord" 2>/dev/null || cp -a "$dir/discord/files" "$payload/discord"
   cp "$target/aarch64-unknown-linux-gnu/dev-fast/libphoenix.so" "$payload/"
   cp "$out/plugins/vimcord.wasm" "$SELF" "$REPO/scripts/dev-linux/virtual-pointer.py" \
      "$REPO/scripts/dev-linux/check-lib.sh" "$payload/"
   mke2fs -q -t ext4 -L payload -d "$payload" "$out/payload.img" 2G
   qemu_img create -q -f qcow2 -F qcow2 -b "$dir/guest.qcow2" "$out/disk.qcow2"

   say "Discord Phoenix $DISCORD_VERSION linux-aarch64; screenshots and logs: $out"
   local status=0
   unshare --user --map-root-user --net --mount --pid --fork --kill-child --mount-proc \
      bash "$SELF" --root "$(id -u)" "$(id -g)" "$dir" "$out" "$dcb" "$pg" || status=$?
   rm -f "$out/disk.qcow2" "$out/payload.img"
   rm -r "$out/payload" "$out/plugins"
   return "$status"
}

# ---------------------------------------------------------- the namespaces

# Root of the new namespaces only: a private /tmp and loopback.
as_root() {
   local uid=$1 gid=$2
   shift 2
   mount -t tmpfs -o mode=1777 tmpfs /tmp
   ip link set lo up
   sysctl -qw net.ipv4.ip_unprivileged_port_start=0
   # PostgreSQL refuses to run as root, and nothing of the person's session
   # reaches this side.
   exec unshare --user --map-user="$uid" --map-group="$gid" \
      env -i PATH="$PATH" LANG=C.UTF-8 HOME=/tmp/home TMPDIR=/tmp QEMU_ROOT="${QEMU_ROOT:-}" \
      ARM64_GUEST_CPUS="${ARM64_GUEST_CPUS:-8}" ARM64_GUEST_MB="${ARM64_GUEST_MB:-5120}" \
      bash "$SELF" --inside "$@"
}

# Microcord, its TLS proxy, and the guest, on loopback only.
inside() {
   local dir=$1 out=$2 dcb=$3 pg=$4
   [[ $(ip -o link show | wc -l) == 1 ]] || die "not in its own network namespace"
   umask 077
   mkdir -p "$HOME" /tmp/mc/data
   cd /tmp/mc
   export PATH="$pg:$PATH" PYTHONPATH=$FILES PYTHONDONTWRITEBYTECODE=1 MICROCORD_DATA=/tmp/mc/data
   # shellcheck source=../microcord/backend.sh
   source "$FILES/backend.sh"
   start_microcord "$dcb" /tmp/mc/data "$FILES" 18080
   python3 "$FILES/vimcord.py" seed /tmp/mc/data
   # More DMs than the window holds, so the list has somewhere to scroll.
   python3 "$FILES/vimcord.py" groups 40
   start_tls_proxy 18080
   say "Microcord ready, starting the guest"
   # restrict: the guest reaches only 10.0.2.100:443, the proxy above.
   qemu "$out/disk.qcow2" "$out/console.log" \
      -drive "file=$out/payload.img,if=virtio,format=raw,readonly=on" \
      -netdev "user,id=n,restrict=on,hostfwd=tcp:127.0.0.1:$VM_SSH_PORT-:22,guestfwd=tcp:10.0.2.100:443-cmd:$(command -v socat) - TCP:127.0.0.1:443" \
      -device virtio-net-pci,netdev=n >"$out/qemu.log" 2>&1 &
   local vm=$! deadline=$((SECONDS + 900))
   cp "$dir/key" /tmp/key
   guest() {
      ssh -q -F /dev/null -i /tmp/key -p "$VM_SSH_PORT" -o StrictHostKeyChecking=no -o UserKnownHostsFile=/dev/null \
         -o ConnectTimeout=30 -o ServerAliveInterval=30 -o ServerAliveCountMax=20 vim@127.0.0.1 "$@"
   }
   until guest true 2>/dev/null; do
      kill -0 "$vm" 2>/dev/null || die "QEMU ended (see $out/qemu.log)"
      ((SECONDS < deadline)) || die "the guest did not answer in 15 minutes (see $out/console.log)"
      sleep 5
   done
   say "the guest is up"
   guest 'sudo mkdir -p /payload && sudo mount -o ro /dev/disk/by-label/payload /payload && mkdir -p ~/data ~/shots'
   tar -C /tmp/mc -c ca.pem data | guest 'tar -x -C ~'
   local status=0
   guest bash /payload/check-arm64-wheel.sh --guest || status=$?
   guest 'tar -c -C ~ shots discord.log sway.log 2>/dev/null' | tar -x -C "$out" || true
   guest sudo poweroff || true
   timeout 60 tail --pid="$vm" -f /dev/null || kill "$vm" 2>/dev/null || true
   return "$status"
}

# --------------------------------------------------------------- the guest

api() {
   local path=$1
   shift
   curl -fsS -m 60 -H "X-Sunbird-Token: $(cat ~/data/sunbird/debug-shell-token)" "$@" "http://127.0.0.1:4242$path"
}

wait_for() {
   local seconds=$1 what=$2 deadline=$((SECONDS + $1))
   shift 2
   until "$@" >/dev/null 2>&1; do
      kill -0 "$DISCORD" 2>/dev/null || die "Discord ended before: $what"
      ((SECONDS < deadline)) || die "not in $seconds s: $what"
      sleep 3
   done
   say "$what"
}

signed_in() {
   [[ $(check_title) == *Discord* && -f $HOME/data/store/$ACCOUNT/cache.sqlite ]] \
      && python3 - "$HOME/data/store/$ACCOUNT/cache.sqlite" <<'PY'
import sqlite3, sys
db = sqlite3.connect(f"file:{sys.argv[1]}?mode=ro", uri=True)
sys.exit(not db.execute("SELECT 1 FROM guilds LIMIT 1").fetchone())
PY
}

# Waits for the DM list to stand still, keeps a picture of the window as
# shots/$1.png and sets LIST to a checksum of the list's rows.
look() {
   local was='' deadline=$((SECONDS + 60))
   LIST=
   until [[ -n $LIST && $LIST == "$was" ]]; do
      ((SECONDS < deadline)) || die "the DM list did not stand still: $1"
      was=$LIST
      sleep 2
      LIST=$(grim -t ppm -g '90,120 270x600' - | cksum)
   done
   grim -o HEADLESS-1 "shots/$1.png"
}

# A checksum of the rows between Friends and the first DM, which only stand
# there with the list at its top.
list_head() {
   grim -t ppm -g '90,155 270x130' - | cksum
}

# Whether the DM list is drawn: Discord's window is one flat color at first,
# and rows of text and icons have many.
list_drawn() {
   grim -t ppm -g '90,120 270x600' - | python3 -c '
import sys
pixels = sys.stdin.buffer.read()[-270 * 600 * 3:]
sys.exit(len({pixels[i:i + 3] for i in range(0, len(pixels), 3)}) < 50)'
}

# g g in the DM list, away from its top: sets MOVED and SAID, what vimcord
# logged about its wheel scroll.
gg() {
   local was=$LIST from
   from=$(($(wc -l <discord.log) + 1))
   check_keys -k g -k g
   sleep 10
   look "$1"
   SAID=$(tail -n "+$from" discord.log | grep -aoE '\[vimcord\] (scrolling the channel list|cannot scroll the channel list|cannot wheel the channel list|walked Up by the wheel).*' | cut -c11-200 | sort -u | paste -sd ';' || true)
   [[ -n $SAID ]] || die "vimcord logged nothing about its wheel scroll: $1"
   # What follows a refused wheel (the walk of Ups) can change the list too.
   MOVED=no
   [[ $LIST == "$was" || $SAID == *cannot* ]] || MOVED=yes
   say "g g $1: the wheel scroll moved the list: $MOVED; vimcord: $SAID"
}

# Ends the check with a picture of what was on screen.
lost() {
   grim -o HEADLESS-1 shots/lost.png || true
   [[ -z ${titles:-} ]] || echo "   j opened: $titles"
   die "$1 (the window's title: $(check_title))"
}

wheel_steps() {
   local top before before_said tries=0 titles=''
   wait_for 300 "the DM list is drawn" list_drawn
   check_keys -k 2
   sleep 4
   look top
   list_drawn && [[ $(check_title) == Friends* ]] || lost "Discord did not start on Friends"
   top=$(list_head)
   # j opens the next DM and Discord scrolls the list to it: away from the
   # top with no wheel event yet. Keys can get lost on a slow guest, so it
   # goes on until a group DM is open and the rows under Friends have moved.
   # With the list at its top, those look the same as with Friends open.
   until [[ $(check_title) == Group* && $(list_head) != "$top" ]]; do
      ((++tries <= 60)) || lost "60 j left the DM list at its top"
      check_keys -k j
      sleep 2
      titles+="$(check_title | cut -d' ' -f1,2), "
   done
   echo "   j opened: $titles"
   look walked-down
   [[ $(list_head) != "$top" ]] || lost "the DM list went back to its top"
   say "$tries j: the list left its top, with no wheel event yet"
   gg before-wheel
   before=$MOVED before_said=$SAID
   # From the top again when g g worked, else from where j left it. The
   # pointer goes there first, so a row lit under it is no scroll.
   python3 /payload/virtual-pointer.py "$WIDTH" "$HEIGHT" move 225 500 wait 500
   look pointer-there
   local was=$LIST
   python3 /payload/virtual-pointer.py "$WIDTH" "$HEIGHT" move 225 500 wait 500 wheel 5 wait 500
   look real-wheel
   [[ $LIST != "$was" ]] || lost "a real wheel did not move the DM list, so this check cannot tell"
   say "a real wheel, 5 notches down: the list moved"
   gg after-wheel
   kill -0 "$DISCORD" || die "Discord ended"
   echo "RESULT: does vimcord's wheel scroll move the DM list on arm64 Linux? before any wheel event: $before ($before_said); after a real one: $MOVED ($SAID)"
}

in_guest() {
   [[ $(uname -m) == aarch64 && -d /payload/discord ]] || die "--guest runs in the check's own guest only"
   say "guest: $(uname -srm), $(nproc) CPUs"
   cd ~
   # Discord's names all go to Microcord's proxy; restrict=on drops the rest.
   echo "10.0.2.100 discord.com gateway.discord.gg remote-auth-gateway.discord.gg cdn.discordapp.com media.discordapp.net status.discord.com latency.discord.media" \
      | sudo tee -a /etc/hosts >/dev/null
   sudo cp ca.pem /usr/local/share/ca-certificates/harness.crt
   sudo update-ca-certificates >/dev/null 2>&1
   export SSL_CERT_FILE=/etc/ssl/certs/ca-certificates.crt
   ! curl -s -m 10 -o /dev/null http://1.1.1.1/ || die "the guest reaches the internet"
   curl -fsS -m 60 -o /dev/null https://discord.com/readyz || die "the guest does not reach Microcord"

   export XDG_RUNTIME_DIR=/run/user/1000 DBUS_SESSION_BUS_ADDRESS=unix:path=/run/user/1000/bus
   head -c 16 /dev/urandom | base64 | tr -d '\n' \
      | gnome-keyring-daemon --replace --unlock --components=secrets >/dev/null 2>&1
   ACCOUNT=$(jq -r .user_id data/session.json)
   local service name
   for service in com.discord.libdiscord.storage com.discord.libdiscord.storage.integrated; do
      for name in "$ACCOUNT:token" "multi:$ACCOUNT:token"; do
         jq -jr .me data/microcord.json | timeout 60 secret-tool store --label=Microcord \
            application rust-keyring service "$service" target default username "$name"
      done
   done
   mkdir -p data/sunbird/plugins
   cp /payload/vimcord.wasm data/sunbird/plugins/
   echo onboarded=true >data/sunbird/launcher.conf

   printf 'output HEADLESS-1 resolution %sx%s\n' "$WIDTH" "$HEIGHT" >sway.conf
   WLR_BACKENDS=headless WLR_LIBINPUT_NO_DEVICES=1 WLR_RENDERER=pixman sway -c sway.conf >sway.log 2>&1 &
   local deadline=$((SECONDS + 120))
   until compgen -G "$XDG_RUNTIME_DIR/sway-ipc.*.sock" >/dev/null && compgen -G "$XDG_RUNTIME_DIR/wayland-*.lock" >/dev/null; do
      ((SECONDS < deadline)) || die "sway did not start"
      sleep 1
   done
   SWAYSOCK=$(compgen -G "$XDG_RUNTIME_DIR/sway-ipc.*.sock" | head -n 1)
   WAYLAND_DISPLAY=$(basename "$(compgen -G "$XDG_RUNTIME_DIR/wayland-*.lock" | head -n 1)" .lock)
   export SWAYSOCK WAYLAND_DISPLAY
   # check_keys and check_title, and the US keymap they need.
   # shellcheck source=check-lib.sh
   source /payload/check-lib.sh
   # shellcheck disable=SC2086 # WTYPE_US is a word list on purpose.
   wtype $WTYPE_US -s 36000000 >/dev/null 2>&1 &

   say "starting Discord"
   LIBDISCORD_DATA_DIR=$HOME/data SUNBIRD_DEVTOOLS=1 RUST_BACKTRACE=full LD_PRELOAD=/payload/libphoenix.so \
      /payload/discord/bin/discord-phoenix >discord.log 2>&1 &
   DISCORD=$!
   wait_for 3600 "Sunbird's debug shell answers" api /health
   wait_for 1800 "Discord is signed in" signed_in
   api /plugins/vimcord/enable -X POST >/dev/null
   vimcord_on() { api /plugins | jq -e 'any(.. | objects; .name? == "vimcord" and .enabled == true and .error == null)'; }
   wait_for 120 "vimcord is on" vimcord_on
   sleep 5
   wheel_steps
}

case "${1:-}" in
   -h | --help | help) usage ;;
   --prepare-boot)
      qemu "$2/guest.part" "$2/prepare.log" -no-reboot \
         -drive "driver=vvfat,dir=$2/seed,label=cidata,if=virtio,read-only=on" \
         -netdev user,id=n -device virtio-net-pci,netdev=n
      ;;
   --root) shift && as_root "$@" ;;
   --inside) shift && inside "$@" ;;
   --guest) in_guest ;;
   '') outside ;;
   *) usage >&2 && exit 2 ;;
esac
