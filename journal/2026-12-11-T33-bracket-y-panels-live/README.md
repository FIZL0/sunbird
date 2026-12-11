# T33: the ], [ and y which-key panels opened live (2026-12-11)

F36a made every which-key panel one narrow column docked to the bottom right. Its live check opened only Space, g, z, Space v and ?, so the ], [ and y panels were not checked live. T33 runs that check.

What I did:
- scripts/dev-linux/check-keys-page.sh: after the z step, I added these steps:
  - `]` shows its box, Escape hides it.
  - `[` shows its box, Escape hides it. The check fails if its corner looks the same as the `]` box, since they list next and previous.
  - `y` shows its box, Escape hides it.
  Each step uses check_corner_changes, so the window's bottom right must change.
- Ran `VIMCORD_CHECK_AREAS=keys_page scripts/dev-linux.sh vimcord-check` on the headless sway at 1280x800 with Discord 2.0.100825 (the installed one). It printed "vimcord-check passed: no panic, every key had its effect". Every new step reported "bottom right changed". The ? box still stayed clear of about 1000 px from the right edge.
- Looked at crops of the bottom right of the screenshots. `] +next` (u → unread, m → mention), `[ +previous` (u → unread, m → mention) and `y +copy` (y → text, l → link, i → ID) each show one narrow column docked bottom right, above the status bar, with `<esc> close <bs> back` in the bottom border. The screenshots were deleted afterwards, since they show chats.
- No Rust code changed. The task's listed files (the two which_key.rs) needed no change. The check script is outside the listed files; it was the only way to open these panels in the check.

What failed: nothing.

**Not verified**
- Window sizes other than 1280x800.
- Discord 2.0.1. Only 2.0.100825 was installed and run.
- Windows and macOS. The box is Linux only.
- What y y, y l, y i, ] u and the other keys do. Only that the panels show and Escape hides them was run here.
