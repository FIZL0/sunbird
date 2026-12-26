# Setup outside the repo

What Sunbird's scripts and tasks keep or change outside this checkout, and why.

## ~/.cache/sunbird (check-microcord.sh)

- `~/.cache/sunbird/microcord-server` and `~/.cache/sunbird/microcord-target`: a clone of
  microcord/server at the revision `flake.lock` pins, and its debug build of `dcb`.
  `scripts/dev-linux/check-microcord.sh` clones and builds them the first time (or set
  `MICROCORD_DCB`). Without them the script makes them again, which takes a few minutes.
- `~/.cache/sunbird/postgresql/usr/bin` (from `~/.cache/sunbird/pkgs`): PostgreSQL's
  `initdb` and `postgres`, unpacked from Arch's signed `postgresql-<version>` package
  (checked with `pacman-key --verify`) on a machine without the postgresql package.
  Without them, and with no PostgreSQL on PATH or in `SUNBIRD_PG_BIN`, check-microcord.sh
  stops and says it needs them. See `scripts/microcord/README.md`.
- `~/.cache/sunbird/microcord-check.*`: each run's screenshots and Discord log
  (`MICROCORD_CHECK_OUT` picks another folder). They show only disposable Microcord accounts.
  Delete them when done.

Nothing else outside the checkout is changed. The check runs in its own user, network,
mount and process namespaces with a private /tmp, HOME and XDG folders, and its keyring
step refuses to run anywhere else.

## ~/.cache/sunbird/arm64-guest (check-arm64-wheel.sh)

- `~/.cache/sunbird/arm64-guest` holds the Debian arm64 image, the pinned Discord package
  and its unpacked copy, the prepared guest disk `guest.qcow2`, a throwaway ssh key for the
  guest only, and one `run.*` folder per run with screenshots and logs. `ARM64_GUEST_DIR`
  and `ARM64_CHECK_OUT` choose other folders.
- About 8 GB. Delete it when done. The script makes it again, which takes about 15 minutes.
- The script also needs `rustup target add aarch64-unknown-linux-gnu`, cargo-zigbuild, zig
  and QEMU for aarch64. Without them the script stops and says what is missing.
