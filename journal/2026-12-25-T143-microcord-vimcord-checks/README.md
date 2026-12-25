# T143: vimcord's account-changing checks on Microcord

## Incident: my early test runs wrote into the person's keyring (fixed, needs the person)

- The person's shell exports `XDG_DATA_HOME=~/.local/share`. My first versions of `scripts/dev-linux/check-microcord.sh` kept the person's environment in the guest. They set a stand-in HOME but not the XDG folders.
- So the guest's private `gnome-keyring-daemon --unlock` (in `fixture.py keyring()`) used the person's own `~/.local/share/keyrings`.
- At 17:59:35 on 2026-12-25 the first run wrote a new `login.keyring` (105 bytes, random password) and `user.keystore` there. That matches T142's finding: the login collection does not resolve, and Discord Phoenix starts signed out with "OS keychain is unavailable".
- The person's `Default_keyring.keyring` is an unencrypted keyring. My three trial runs (17:59 to 18:11) added 12 items to it, labelled "Microcord": a throwaway local Microcord test account's token, under Discord's own service names (`com.discord.libdiscord.storage`, `...storage.integrated`), as `<id>:token` and `multi:<id>:token`.
- The same runs' Discord wrote its lock and state files (app.lock, app.port, modules, hw-caps, perf-run, sunbird/) into `~/.local/share/discord-phoenix`. Its account data went to the private folder.
- The session bus was always the private one, so nothing was sent to the person's own keyring daemon over D-Bus. The damage was all file writes, through XDG_DATA_HOME.
- I did not touch the person's keyring files: their daemon is running in a broken state, and there are no snapshots of /home. What the person can do is under "For the person" below.

### Fix

- `check-microcord.sh` starts the guest with `env -i`, and sets HOME and every XDG folder under the private /tmp.
- `fixture.py` now has `private_session()`. `keyring()` refuses unless the network is loopback only, `/tmp/hosts` exists, and HOME, XDG_RUNTIME_DIR, XDG_DATA_HOME and the session bus are all under /tmp. It hands the daemon only those variables.
- Checked: `python3 scripts/microcord/fixture.py keyring <dir>`, run from the person's session, refuses on all four counts and starts nothing. The keyring files' times did not change.

### For the person

1. Log out of the desktop. Moving `~/.local/share/keyrings/login.keyring` aside (keep a copy) and logging in again lets PAM make a new login keyring with your password. The current file has a random password nobody knows.
2. In Passwords and Keys (seahorse), open the "Default keyring" and delete the 12 items named "Microcord". They hold throwaway local test tokens, not your Discord token.
3. Start Discord Phoenix and sign in again if it asks.
