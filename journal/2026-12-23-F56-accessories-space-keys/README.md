# F56: accessories and Space-prefixed keys in a channel with accessories

## Result

- Every Space key tried worked on messages with accessories (pictures, link embeds, invite cards, reactions, @everyone highlights). One cursor issue seen twice but not reproduced; filed as a low-priority bug (B182); a test-tool gap was filed as T140. Nothing sent or changed on the account.

## How

- `scripts/dev-linux.sh app-user` (vimcord in a headless sway, 1280x800, the person's account with Discord's own account writes dropped). Screenshots deleted at stop. Pixel colours sampled with ImageMagick to find the cursor's 3-pixel bar (#61AFEF) at x=377.
- The second session watched the session bus with `dbus-monitor` for `org.freedesktop.portal.FileChooser` and listed the person's windows with `hyprctl clients`.
- "Accessories" read as what Discord draws under a message (attachments, embeds, invite cards, reactions); the runtime's message accessory detour (crates/runtime-desktop/src/accessories.rs) is also what draws vimcord's cursor on those rows. The only plugin installed is vimcord, so no plugin-drawn accessory lines were on screen.

## Tried and seen

- A server channel with a picture message, the cursor on it: Space shows the leader box; Space p opens pins and Escape closes; Space i opens the inbox, Escape closes; Space m hides and shows the member list and the cursor's tint resizes with the layout; Space s shows the +search box, Backspace goes back to the Space box, s s opens search in this channel (INSERT), one Escape closes it back to NORMAL with the cursor still on the picture; Space Space opens the quick switcher, Escape closes; Space , opens Discord's settings, Escape closes; Space ` goes to DMs and back, cursor restored on the same message.
- An announcements channel with link embeds, many reactions and @everyone messages: vimcord's blue cursor bar draws beside Discord's orange mention bar, both visible. Space s g opens search everywhere, Escape closes, cursor kept.
- Everyday task: switch channel by name through the quick switcher (type a name, Return) and read back with k and j, one press at a time: the cursor's row stayed on screen in every shot, in channels of tall rows (invite cards, a video).
- Space a (attach), in a second app-user session: on the Friends page and in an announcements channel (no message box) nothing happens; in a channel with a message box Discord asks the desktop for its Open File dialog (the session bus showed the file chooser portal's OpenFile call). The dialog opened on the person's own desktop, not in the headless sway; it was not touched and closed when app-user stop closed Discord. Nothing was attached.

## Seen and not filed

- Once, after Space s g, Escape, then the quick switcher into another channel and k k Space, Discord's search filter popup was open in the new channel while vimcord showed NORMAL. Not seen again in 3 tries of the same order.
- After leaving a channel for Friends with Space `, the status bar's right end named the old channel for about 2 s, then cleared (the README says it follows within a second; close enough, not filed).
- k k sent at once in a channel whose newest row is a tall video: the second k was dropped (the README says presses during a nudge are dropped).

## Filed

- B182: twice (right after opening a channel by click, G k k k; and right after the quick switcher into a channel of invite cards, k k), the cursor ended on a message entirely above the view, with no blue bar anywhere; the next k put it on the top row. Not reproduced in 5 more tries (single and paired presses, after opening a channel).
- T140: app-user's Space a opens the desktop's Open File dialog on the person's own screen (shared session bus); refuse it there or give app-user a private bus.

## Not verified

- Space r (mark read), Space v m / Space v d (mute, deafen), + reactions, p, x, f, U: the app user refuses them, they change the account.
- Plugin-drawn accessory lines (`addMessageAccessory`) under messages: no plugin that draws them is installed in the person's Discord, and installing one there was out of scope.
