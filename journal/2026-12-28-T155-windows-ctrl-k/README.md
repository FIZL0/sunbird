# T155: Ctrl+K on Windows with vimcord on

Result: PASS. On Windows with vimcord on, Ctrl+K opens Discord's quick switcher. This was the check B186 skipped. No code changed.

## Results

| # | Case | Result | Shot |
|---|------|--------|------|
| 1 | vimcord off (comparison) | Ctrl+K opened the switcher. Escape closed it. | shots/off-ctrlk.png |
| 2 | vimcord turned on while Discord ran (debug shell's /plugins/vimcord/enable) | Ctrl+K opened it. Escape closed it. | |
| 3 | Discord restarted with vimcord on from the start (log: plugins: ["vimcord"]), on the Friends page | Ctrl+K opened it. Typing "general" and Return went to #general. | shots/re-ctrlk.png |
| 4 | In #general, message box focused, "jk" typed in it | Ctrl+K opened it, listing unread channels. j and k landed in the box as plain text. | shots/re-ctrlk2.png |

Case 4 is expected. vimcord holds no keys at all on Windows, so j and k reach the message box as plain text.

## Log

Once per start of the plugin:

    [WARN] [vimcord] vimcord's keys are off: it needs Linux desktop (invalid)

No other vimcord line at WARN, and no "cannot send" or "cannot hold" lines. vimcord's system24 colors apply.

## Before

T145 saw Ctrl+K open nothing in the same VM, with vimcord from before B186. That was not rerun here. Case 1 is the comparison with vimcord off, not with the old build.

## How it was run

- VM: windows-vm, Server 2025, 1280x800.
- Discord Phoenix 2.0.101652 windows-x86_64, the pin. SHA-256 checked.
- Loader and injector cross-built from db9a7721 (dev-fast, x86_64-pc-windows-gnu, `-p phoenix-loader -p phoenix-inject`). vimcord packed from the same commit.
- Microcord on this machine, with a socat TLS proxy on loopback (18080, 18443), reached with `ssh -R 443`. Disposable account seeded by scripts/microcord/fixture.py and vimcord.py.
- hosts lines, a throwaway CA and credentials set by nix/live-windows/setup.ps1, with its address changed to 127.0.0.1 in a scratch copy.
- Keys were real input through SendInput, from a Python helper started by an interactive scheduled task.

## Tried and failed

- Writing the credentials over ssh fails with CredWriteW error 1312. ssh's session has no credential store. That part ran from the interactive scheduled task.
- The first start had plugins: []. A copied-in plugin is off until enabled. That start is the comparison in case 1.
- launcher.conf has auto_update=false. Sunbird asked before downloading the newer Discord 2.0.101989 (dialog, answered Later) instead of fetching it by itself.

## Cleanup

The VM was stopped before and is stopped now. Removed and checked: scheduled tasks, 4 credentials, the CA, hosts lines, C:\t155, Discord's and Sunbird's folders in AppData and Temp. A search of HKCU\Software for discord and t155 finds 0. Microcord is stopped and its data deleted.

This VM setup is useful for T158, which uses the same one.

## Not verified

- macOS. vimcord takes the same path there; only the host test covers it.
- Windows arm64.
- vimcord's other Ctrl keys (Ctrl+D, Ctrl+U and so on) were not pressed one by one.
- Discord 2.0.101989.
