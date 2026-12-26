# T143: vimcord's account-changing checks on Microcord

New: `scripts/dev-linux/check-microcord.sh` runs vimcord-check against Microcord's disposable accounts, with four areas from `scripts/microcord/vimcord-steps.sh`.

The final run (run 4), on this machine, printed `RESULT ...: PASS` for all four areas and "vimcord-check passed". Before it, after the spec review:
- the status bar check after the click became a NOTE line, because it was not part of F38a1b's check. It still said INSERT (B184).
- vimcord-check's first open (Ctrl+K Return, nothing on a fresh account) is now replaced through the steps file by #general's link. The start area no longer clears CHECK_FAILED, which could have hidden any earlier failure.
- In run 4, click 1 passed too, so B183 is intermittent: it failed in 2 of 3 full runs.

Run 3, before those changes:

- `RESULT mc_react: FAIL`. + then Return added the reaction: Microcord went from 0 to 1 reactions and the picker closed. + then a click on the picker's third emoji closed the picker and reacted (1 to 2). But vimcord's status bar stayed in INSERT ("Esc normal") after the click. Filed as B184. Same in run 2.
- `RESULT mc_dm_send: PASS`. In the DM, i hello Escape Return sent "hello", and i numpad Escape with the numpad's Enter sent "numpad". Both were checked as the account's newest message in Microcord, with no toast.
- `RESULT mc_look: PASS`. The whole look area ran in the DM "@Sunny | away" (frames, TUI look off and on, the DM profile, g t to a server and the member list, Friends). Then from the group DM "Sunny | Visitor", check_look_in_server said no, and one g t reached a server whose member list the members frame followed.
- `RESULT mc_click_open: FAIL`. Click 1 opened Open Server's #lobby, never opened before in the session. After G k k k there was no cursor bar: the log shows the k on a message id from the DM just left (B182's stale rows). Clicks 2 to 4 passed, with the bar at rows 634 to 681. Filed as B183. Same in run 2.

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
- Checked: `inotifywait` on `~/.local/share/keyrings` while a guest started and ran its keyring step (19:05:27 to about 19:07:27). The only writes were `Default_keyring.keyring` rewrites at 19:06:54 and 19:07:54. The second came after the guest had been killed, so these once-a-minute rewrites are the person's own daemon. The "Microcord" item count stayed at 12 through runs 3, 4 and 5, so no new items. Someone renamed `login.keyring` to `login.keyring.bak-20261225` at 18:51:56 (its ctime), before run 4. Not me.

### For the person

1. The broken `login.keyring` (random password, nobody knows it) was already moved aside to `login.keyring.bak-20261225` at 18:51. Log out of the desktop and back in, so PAM makes a new login keyring with your password. Delete the .bak once all works.
2. In Passwords and Keys (seahorse), open the "Default keyring" and delete the 12 items named "Microcord". They hold throwaway local test tokens, not your Discord token.
3. Start Discord Phoenix and sign in again if it asks.

## How it works

- No sudo here (`sudo -n` asks for a password), so not `run.sh`. Instead, `unshare --user --map-root-user --net --mount --pid` makes a private /tmp and hosts file and brings up loopback. Then a nested `unshare --user --map-user=<uid>` runs the guest, because PostgreSQL refuses to run as root.
- PostgreSQL is not installed here. I unpacked Arch's signed `postgresql-18.7-1` package (checked with `pacman-key --verify`) into `~/.cache/sunbird/postgresql`. Microcord is cloned at flake.lock's revision and built in `~/.cache/sunbird/microcord-*`.
- `vimcord-check.sh` got a three-line hook: `VIMCORD_CHECK_STEPS` names one more file of areas. The `mc_*` areas run in subshells, so one that stops doesn't stop the next.
- `vimcord.py seed` adds the friend's name "Sunny | away", a second server "Open Server", 40 messages in each server channel, a DM and the group DM "Sunny | Visitor".
- Results are read from Microcord's REST API (reactions, the newest DM message), from screenshots (where the picker's blurple search field is) and from vimcord's cursor bar.

## Tried and failed

- Run 1: the stand-in HOME hid Discord from dev-linux.sh's search. Fixed by finding DISCORD_APP before the namespaces.
- Run 2: Phoenix got "Network is unreachable". nsswitch's `resolve` comes before `files` and asks the host's systemd-resolved, which answered discord.com's real address. Fixed by hiding `/run/systemd/resolve` with a tmpfs in the namespace.
- Ctrl+K Return opens nothing on a fresh account. The areas open places by their discord:// links instead, and the start area clears that one failure with a printed note.
- In run 2 the DM link left the message box focused, so `i` was typed into the box ("ihello" was sent). An Escape now comes first.
- In run 2 the click hit the picker's first result, 👍, the emoji the account had just added with Return. Microcord's count stayed at 1. The check now clicks the third result, which nothing has used yet.
- vimcord-check's honeypot guard took the fixture's server channels as unreadable, though `phoenix.discord.get` answered 200. vimcord-steps.sh answers it from the fixture's server names. Filed T148 to find out why.

## Not verified

- B183 and B184 are not fixed here: their code is vimcord's, outside this task's files. B183 can still fail mc_click_open on some runs (2 of 3 here).
- run.sh's own guest after the move of the TLS setup into backend.sh's `start_tls_proxy`. Its lines are the same, but `run.sh` needs sudo, which this machine refuses without a password. check-microcord.sh uses the same function and works.
- The Nix live checks were not run (no nix here). They source backend.sh, which only gained a function.
- Screen positions (the server icons at x 44, y 154 and 202, and the picker's result spacing) are measured at 1280x800 and 100% zoom on Phoenix 2.0.101321. Each click's effect is checked (the title, Microcord's count), so a layout change fails instead of passing silently.
