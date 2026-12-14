# T72: the panic check on a real, signed-in Discord run

T70 could not run vimcord-check signed in. The person answered that Discord Phoenix is signed in on omarchy-desktop. T72 runs the full check signed in, to see whether check_alive catches a real Discord panic.

## What I did

1. Ran the full `scripts/dev-linux.sh vimcord-check`. Discord came up on its login screen ("first screen (login)", "fully loaded ... (signed out)"). The check failed at 'open a channel (Ctrl+K Return)'.

2. Found why. Since 2026-12-14 00:09, the installed Discord Phoenix keeps its data in `~/.config/discord-phoenix`. That folder holds no saved account. All 28 starts logged there are signed out. The installed copy in `~/.local/opt/discord-phoenix` is unchanged since Dec 7.
   The signed-in account is still in `~/.local/share/discord-phoenix` (accounts.json, session.json, last used Dec 13). Its token is still in the keyring.
   An Electron Discord was installed at about 00:03 the same night (`~/.config/discord`). Discord's log says "an Electron client is installed". That install looks like what moved the data folder. This is likely, not proven.

3. Set `LIBDISCORD_DATA_DIR=~/.local/share/discord-phoenix`. Discord then started signed in ("first screen (home)"). A run with no areas passed.

4. Ran the full check signed in that way. Every area ran. The log has no 'panicked' line, and check_alive kept nothing. So no real Discord panic came up.
   Three keys failed on their effect. These are not panics:
   - 'H: the cursor to the top row on screen'
   - 'Space i: the inbox opens'
   - '/' showing no 'in: <channel>' scope
   Filed as B96.

5. Added `check_signed_in` to `scripts/dev-linux/vimcord-check.sh`. It runs right after the 'start' check_alive. It fails at once when the log shows Discord's login screen. The failure says to sign in, or to set LIBDISCORD_DATA_DIR to the folder with the signed-in account. The help text says so too.
   Before this, a signed-out Discord only showed up later, as "left the window title as it was". That is why several tasks were blocked asking for a sign-in.
   Checked: a run on the default (signed-out) folder now stops with that FAIL line.

6. Deleted all screenshots and check logs from the scratch folder. They show private chats.

## Not verified

- A real panic from Discord's own code (for example the ArenaRef one) caught by check_alive. No such panic came up in a full signed-in run, and none can be caused on demand.
- That the Electron install moved the data folder. This is inferred from the timestamps and one log line only.
- shellcheck: not installed here. `sh -n` passed.
