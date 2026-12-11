# B91: two checks, one function name, the escape ladder's reply steps read the wrong strip

`scripts/dev-linux/check-keys-page.sh` and `scripts/dev-linux/check-double-click.sh` both define
a function called `check_reply_bar`. `vimcord-check.sh` sources `check-double-click.sh` after
`check-keys-page.sh`, so the later definition replaced the earlier one. The Escape ladder's
`r` and Escape steps then ran the double-click grab. This is the same kind of clash as B88.

## What I did

1. Reproduced the clash before the fix, two ways.
   - Sourced `check-keys-page.sh` then `check-double-click.sh` in sh and ran `type check_reply_bar`.
     It showed `check-double-click.sh`'s body, which grabs `$CHECK_REPLY_BAR`.
   - Live: `VIMCORD_CHECK_AREAS='dm look escape_ladder' sh scripts/dev-linux.sh vimcord-check release`
     on the unfixed branch. It failed with "FAIL: 'r' left the place above the message box as it
     was: no 'Replying to' bar" and "FAIL: the 'Replying to' bar still shows after 'Escape': the
     reply still waits".
   - Why it failed: `CHECK_REPLY_BAR` is empty until the double_click area sets it. So
     `grim -g ""` grabbed nothing. Every read was "no-grab", and the reads compared equal.
     The check passed nothing and proved nothing.
2. Fix: renamed the function in `check-double-click.sh` to `check_double_click_reply_bar`, and
   changed its three callers to match. Added a comment saying why the names must differ.
   `check-keys-page.sh` is unchanged, so the Escape ladder's `check_reply_bar` is the 300x24
   grab of the "Replying to" words at 400,704 again.
3. Checked after the fix: `bash -n` passes on both scripts. Running
   `grep -ho '^[a-z_]*()' scripts/dev-linux/*.sh | sort | uniq -d` prints nothing, so no
   function name is defined twice in that folder.
4. Tried a live run after the fix. It stopped at once with "Discord Phoenix is running; close it
   first". That came right after another slot's check released the lock. No discord-phoenix
   process was left when I looked a moment later, so it was the other check's instance still
   exiting. I ran it again.

## Result

The Escape ladder's `r` and Escape steps grab the "Replying to" strip again. The double-click
check runs under its own name. Only `check-double-click.sh` and its three callers changed.

## Live check after the fix

`VIMCORD_CHECK_AREAS='dm look escape_ladder double_click'` on headless sway at 1280x800, other
slots running. The escape ladder's reply steps passed: "r: a reply waits, INSERT" then "the
'Replying to' bar shows", and after Escape "the 'Replying to' bar is gone". These are the two
steps that failed before the fix.

The run as a whole failed, in the double_click area (added to the run beyond the brief, to
exercise the renamed function): "the plugin's handler ran", then "FAIL: the double click left the
strip above the message box as it was (no reply bar)", with the measured strip 280,676 64x26.
This is not from the rename: the function's body is the same, and that area already ran this
same body before the fix (its definition was the one that won). Filed as B92.

Screenshots of the runs were deleted unviewed.

## Not verified

- One run before and one after, not repeated.
- The brief's exact area list ('dm look escape_ladder') was not run again alone after the fix;
  the after run had the same areas in the same order, plus double_click at the end.
- Whether the double_click failure happens on main as well: not run there (B92 will).
