# Vimcord

Vim keys for Discord, as a Sunbird plugin. Linux desktop only: it needs plain-key
shortcuts (`add-shortcut-with-repeats`) and sending keys (`send-key`), which macOS and Windows
refuse. On macOS and Windows vimcord tries one plain key at start, sees it refused, and holds no
keys: no mode, message cursor or status bar. It logs `vimcord's keys are off: it needs Linux
desktop (invalid)`.
Discord keeps all its own keys. The TUI look's colors and font still apply there. `?` is typed as
text and opens no keys page, and `+` opens no picker.

The plugin ships disabled and unlisted. Enable it in the plugin settings.

## Modes

- **NORMAL** (the start): vimcord holds the keys below, so Discord never sees them,
  and turns them into Discord's own shortcuts. It also holds every other printable key and
  drops it, so nothing typed in NORMAL reaches the message box. Escape is not held, so it
  still closes popups. Enter is held too: in the messages pane it opens the message under the
  cursor (see the message keys), in a list pane the ringed row. With no message cursor on screen it goes on to Discord,
  which sends what is in the message box. The arrows and Ctrl or Alt
  chords still pass through,
  except Ctrl+o, Ctrl+i, Ctrl+e, Ctrl+y, Ctrl+d, Ctrl+u, Ctrl+f, Ctrl+b, Ctrl+h, Ctrl+l and Ctrl+k,
  which NORMAL holds. Tab and Shift+Tab are always held in NORMAL, to move between panes
  (see Panes). The message cursor (below) shows only in NORMAL.
- **INSERT**: only Escape is held, so you can type. After `i`, Escape only returns to
  NORMAL and is not sent to Discord, so the draft, a reply and your place in the messages
  stay. Discord's own Escape marks the channel read and jumps the messages to the newest one.
  After Space Space, Ctrl+K or Space `f`, and after `/`, Space `s` `s` or Space `s` `g`, one Escape sends Ctrl+F, a period, Escape and Escape.
  Discord's Escape only empties a box that holds text and closes an empty one; the period keeps the box from being empty, so the two Escapes
  close the quick switcher or search whole, with or without typed text. Ctrl+F puts the focus in Discord's search box (while the quick switcher is open, it does nothing).
  With no channel open (the Friends page), where there is no search, the `/` keys send one Escape, once Discord no longer names the last channel as open; the quick switcher sends the four keys. Return is sent on too, so it picks the
  result, and vimcord goes back to NORMAL. After `i`, a reply or an edit, Return is not held: it types or
  sends, and vimcord stays in INSERT. INSERT hides the message cursor; Escape brings it back.

The plugin does not see where focus is, so press `i` before you type. If Escape cannot be
held, INSERT falls back to NORMAL, so you are never locked out of the keyboard.

Keys follow their place on a US QWERTY keyboard, whatever the layout.

## Status bar

The mode shows in a status bar along the very bottom of the Discord Phoenix window, like
Neovim's lualine. It is a full-width strip, 20 pixels tall. The mode is a colored block at
the left end: `-- NORMAL --` on a blue fill, or `-- INSERT --` on a green fill. A pending
`g`, `y`, `z`, `Space`, `]`, `[`, `Space v` or `Space s` shows as separate text right after the block,
as in `-- NORMAL --` then `g`.
It is redrawn on every mode or prefix change.

With the TUI look and a Nerd Font, the block ends in a powerline arrow (see TUI look).

The pane shows as its own text after the mode block, as `1 servers`, `2 channels`,
`3 messages` or `4 members` (see Panes).

The right end shows the open channel and its server as `#channel  server`, or a DM's people
when the chat has no name. It follows a channel opened with the mouse within a second.
Clicking the bar does nothing. The bar lies over the window's last 20 pixels and does not push Discord's layout
up. Sunbird's own dialogs draw over it.

This works on Linux desktop only. On a Linux desktop Discord build where Sunbird cannot draw it,
vimcord works without it and logs `no status bar`.

## TUI look

vimcord draws Discord like a terminal app, after the original vimcord's look (refact0r's system24 theme, MIT). It is on by default.

A frame goes around each of the four panes: the server rail, the channel list, the messages and the member list (or a DM's profile), while one is shown. The pane's key and name sit in its top border, as lazygit sets them: `[1]` (the rail is too narrow for its name), `[2] channels`, `[3] messages` and `[4] members`. The frames look like system24's panels: square, 2 px thick, each 4 px in from its pane's edges, so neighbouring frames stand 8 px apart. Their labels are in 16 px medium-weight text in the dimmest text color, the muted text color sunk toward the background. The pane picked with 1-4, Tab, Shift-Tab or Ctrl-h and Ctrl-l has its frame lit: its border and label are both in the accent color. The other frames' borders are in the border color.

Frames take no clicks, so clicks reach Discord under them. They start under Discord's title bar and end at the status bar.

Discord's text is drawn in the terminal's font. A plugin cannot read the terminal's settings, so vimcord uses the "Terminal font" setting or, when that is empty, the first installed of JetBrainsMono Nerd Font (Omarchy's), CaskaydiaMono Nerd Font, FiraCode Nerd Font, Hack Nerd Font, then any installed font with "Nerd Font" in its name. With no such font, Discord keeps its own fonts.

When that font is a Nerd Font, the status bar's mode block ends in a powerline arrow (U+E0B0) in the mode's color, as lualine's does, and a thin separator (U+E0B1) follows the pane.

The "Colors" setting picks the palette the TUI look draws Discord in. The choices, in order:

- **Discord**: Discord's own colors, or a theme you applied from the themes folder.
- **system24** (the default): one dark flat background on every pane (#141414), raised things a step up (#1d1d1d), normal text #aeaeae with headings #cecece, channels and muted text #808080, faint grey borders (#262626), a soft purple accent (#b589d6), and square corners on buttons, rows and boxes (system24's unrounding; avatars and server icons keep their round masks, unlike system24's square avatars). These are system24 2.1.0's oklch values in sRGB.
- **Omarchy**: your current Omarchy theme's colors: its background on every pane, its text, its accent (or else its blue), and its brightest white for headings. Raised things, borders, muted and dimmest text are the text mixed into the background, so light themes work too. The colors come from `colors.toml` in `~/.config/omarchy/current/theme`, or else from its `alacritty.toml`. vimcord reads the file again at start, when a vimcord setting changes and when you pick another pane, so a new Omarchy theme shows from then. With no such file, or one with no background and text color, Omarchy draws system24's palette.
- **Tokyo Night**: the "night" style, with a #1a1b26 background and a blue #7aa2f7 accent.
- **Catppuccin Mocha**, **Catppuccin Macchiato**, **Catppuccin Frappe** and **Catppuccin Latte**: the four flavors, with a mauve accent. Latte is the light flavor.

Every palette other than Discord uses the same places as system24: one flat background on every pane, and square corners. The pane frames take the picked palette's colors: the border color, the accent for the lit frame, and the dimmest text for labels.

A palette takes the place of a theme you applied from the themes folder, and Sunbird then forgets that saved theme. To keep your theme, pick Discord and apply your theme again.

Settings (Settings -> Sunbird -> vimcord): "TUI look" (on by default) turns all of this off, and brings back Discord's own layout, fonts and colors at once. "Colors" (key `colors`) picks one of the palettes above, system24 by default; Discord keeps Discord's colors or your theme while the rest of the TUI look stays. Someone who had the old "system24 colors" switch off gets Discord's colors, and the settings page shows system24 picked for them until they pick a choice, since the plugin cannot change what the page shows. "Terminal font" names the font family, in any case; a family that is not installed keeps Discord's fonts.

This works on Linux desktop only, like the status bar. On Windows and macOS there are no pane frames, only the colors and font. On a Linux desktop Discord build where Sunbird cannot draw the frames, vimcord logs `no pane frames on this build` and works without them.

## Which-key box

While a prefix waits (`g`, `y`, `z`, `Space`, `]`, `[`, `Space` `v` or `Space` `s`), a box shows
in the window's bottom right corner, just above the status bar, like the helix preset of LazyVim's
which-key. It is a rounded box with a thin border and a dark background. Its title sits centred in the top border:
the keys typed so far and their group name, with one space between, such as `Space +leader`,
`g +go` or `y +copy`.

The keys sit in one column, and the box is only as wide as its widest line needs, from 30 to 50
characters; a longer line is cut short with `…`. Each line reads `key → what it does`:
the key in bold cyan, a dim arrow, then what the key does. A key that starts a longer sequence
shows `+name` in purple instead: after Space, `s` shows `+search` and `v` shows `+voice`.

A row can be a pair of keys that do opposite things, shown as `keyA/B → wordA/wordB`, such as
`Ctrl-i/o → forward/back` or `j/k → down/up`. Each row's words are short, one to three words, and
never repeat the group's name; FEEL.md's "Hint rule" has the rule. The rows, and the status bar's
hints, come from one table in `hints.rs`.

The box takes at most 80% of the window's height, and stops short of Discord's title bar, channel
header and banners at the top. Lines that don't fit are left out of view, and the bottom border
counts them (`↓ 12 more`). That border also holds the hints `<esc> close` and `<bs> back`, centred.

The box lets clicks through. It goes away when the sequence finishes, when a key the prefix does
not take is pressed, or on Escape. While a prefix waits, vimcord holds Escape, so Escape only
cancels the prefix and hides the box; it does not reach Discord. The same goes for Enter, Tab and
the four arrow keys, plain and with Shift: while a prefix waits, each of them only cancels the
prefix and hides the box, and none reaches Discord. Ctrl or Alt chords of them still pass.

Backspace takes back the last key typed while a prefix waits, as LazyVim's which-key does. After
`Space` `v` or `Space` `s` it goes back to `Space`, and the box for `Space` shows again. After a
one-key prefix (`g`, `Space`, `y`, `z`, `]`, `[`) nothing waits any more, so the box hides. vimcord
holds Backspace only while a prefix waits, so it never reaches Discord then. With nothing waiting,
Backspace passes to Discord as usual.

The rows come from the same table as the status bar's hints, and tests check them against the
keymap, so they cannot drift from the keys. After a prefix, the status bar shows the same rows as
the box, with groups as `+name` (`v +voice`). In NORMAL it shows `i type`, `j/k down/up`,
`Space keys` and `? all keys`.

This works on Linux desktop only. Where Sunbird cannot draw the box, vimcord logs
`no which-key box` once, and the status bar hints still show.

### The `?` box

`?` in NORMAL opens the same box with the top level only, titled `NORMAL`. It has no group
headings. It lists single keys and `+groups` (`g +go`, `y +copy`, `z +align`, `] +next`,
`[ +previous`, `Space +leader`), and nothing else. A group's keys show in its own box once its
prefix is typed. In the box, the `?` row reads `all keys`.

Its bottom border shows `<esc> close`, `? close` and `<c-d>/<c-u> scroll`. When not every line fits,
Ctrl+d and Ctrl+u scroll the column by half the lines in view. Escape or `?` again closes it. While the box
is open, vimcord holds Escape, so Escape only closes the box. Other keys still work, and no prefix
box shows then, since this box already lists the top level. Going to INSERT (`i`, `r`, `R`, `e`,
search and so on) closes it.

Where Sunbird cannot draw the box on a Linux desktop Discord build, `?` opens the old keys page
instead: one page with every binding in one code block, closed by Escape or its Close button.
vimcord logs `no which-key box for ?, opening the keys page` then. On Windows and macOS `?` is not
held: it is typed as text and opens nothing.

## Keymap

### Panes

NORMAL has four panes, as in lazygit: the servers list, the channels list, the messages and
the members list. `1` to `4` pick one, and Tab and Shift+Tab go to the next or previous one,
wrapping: from messages, Tab goes to members, then servers. Ctrl+h and Ctrl+l pick the pane to the left or right as Tab does, but stop at the ends (Ctrl+h stays in servers, Ctrl+l stays in members). A list pane is one of the three
lists (servers, channels, members).

| Keys | Sends to Discord | Does |
| --- | --- | --- |
| `1` | F6 into the servers list | picks the servers pane |
| `2` | F6 into the channels list | picks the channels pane |
| `3` | nothing | picks the messages pane |
| `4` | F6 into the members list | picks the members pane; `Space` `m` shows the list first if it is hidden |
| `Tab` | F6 into the list, if it lands on one | next pane, wrapping |
| `Shift+Tab` | F6 into the list, if it lands on one | previous pane, wrapping |
| `Ctrl+h` | F6 into the list, if it lands on one | the pane to the left (servers ← channels ← messages ← members); stops at servers, no wrapping |
| `Ctrl+l` | F6 into the list, if it lands on one | the pane to the right; stops at members |
| `j` in a list pane | Down | moves Discord's ring one row down; nothing opens or is read (in the channels pane it sends Alt+Down and opens the next channel, see below) |
| `k` in a list pane | Up | moves Discord's ring one row up (in the channels pane it sends Alt+Up and opens the previous channel, see below) |
| `g` `g` in a list pane | Home (in the channels pane, the mouse wheel takes the list to its top and the ring goes to the first row; where the wheel is refused, Ups in batches of 40) | moves the ring to the list's first row; nothing opens |
| `G` (Shift+g) in a list pane | End (in the channels pane, Down 8 at a time every 30 ms, up to 60 times) | moves the ring to the list's last row; nothing opens |
| `Ctrl+d` in a list pane | Down, 8 times | moves the ring 8 rows down (about half the channel list on a laptop screen); nothing opens |
| `Ctrl+u` in a list pane | Up, 8 times | moves the ring 8 rows up (about half the channel list on a laptop screen); nothing opens |
| `Return` in a list pane | Enter | opens the ringed row (a channel, a server) and goes back to the messages pane, since Discord moves its focus to the message box when a channel opens |
| `l` in a list pane | Enter | opens the ringed row, same as Return (goes back to the messages pane) |
| `Escape` or `3` in a list pane | nothing | back to the messages pane; Escape is not sent to Discord |

In the channels pane `j` and `k` open the next and previous channel at once, as `J` and `K` do.
`g` `g`, `G`, `Ctrl+d` and `Ctrl+u` only move the ring there, and Return opens the ringed row: the
ring stops on voice channels, which Enter would join, and on categories, which it would fold. If
the list has lost Discord's keyboard focus (opening a channel with `j` gives the message box the
focus), vimcord puts the focus back in the list first, with the same jump as picking the pane (see
Panes below), and the keys move on from the ringed row. That lets Return work after `j`.

In the channels pane `g` `g` and `G` walk the ring instead of jumping it. Discord's own Home and End
ring a row in the DM list that it has not drawn: the list does not scroll, the ring shows nowhere
and the keys after it reach nothing. So vimcord sends Up (for `g` `g`) or Down (for `G`) 8 at a
time every 30 ms, up to 60 times, under 2 s, since Discord stops a batch of Downs at the last row it
has drawn. The ring reaches the first or last row with the list scrolled to show it. Any key stops
the walk, so Return then opens the row the ring is on.

Holding `j` or `k` in the channels pane opens one channel per key repeat, at the system's repeat
rate (40 a second on Omarchy), at once. Nothing waits: no opens queue up, and nothing more opens
after the key is let go; two quick taps open two channels. The cost is that Discord gives up
drawing a channel when the next one opens within about 210 ms, so while the key is held Discord
may not draw the chat until the key is let go.

Picking a list pane moves Discord's own keyboard focus into that list, as Discord's F6 does, so
Discord draws its ring on one row there without opening it. The ring starts on the row Discord
remembers in the servers list (the first time, Direct Messages at the top) and on the first member
in the members list. In the channels list, picking the pane from another pane (or when vimcord puts
the focus back after `j`) also sends Shift+Tab then Tab, after first moving the focus to the servers
list and back. In the DM list Discord's focus otherwise lands on the list itself, not on a row, so
no ring shows; Shift+Tab then Tab rings the row Discord rang last there (Friends the first time). In
a server's channel list the focus lands on a row itself, and the two keys come back to the open
channel's row (a Tab alone moved the ring onto that row's invite button). They are left out when the
focus lands on a row the ring was left on, as from there they went on to the pane divider. So 2 rings
the row you left. The jump to the servers list is needed because Escape leaves Discord's focus
in the list, where a second jump does nothing. Picking the channels pane while already in it sends
nothing more; picking the servers or members pane while already in it does the same again. The focus call is Linux desktop only. Down, Up and Enter are sent
only if the focus call succeeded when the pane was picked. Where it fails (the list is not on
screen, such as a hidden member list or Favorites' channels, or a Discord build where F6 was not
found), `j`, `k` and `Return` in a list pane send nothing and vimcord logs a warning.

In a list pane, every other key works as in the messages pane, and the pane stays. INSERT
always goes back to the messages pane. A waiting prefix (`g`, `Space` and so on) eats `1` to
`4` and Tab like any other key, so `g` then `1` only cancels the `g`. Since NORMAL holds Tab,
Phoenix's own Tab navigation works only in INSERT.

### NORMAL

| Keys | Sends to Discord | Does |
| --- | --- | --- |
| `i` | nothing | enters INSERT |
| `a` | nothing | enters INSERT, as `i` does (Phoenix's message box has no "after the cursor" place to append at) |
| `A` (Shift+a) | Ctrl+End | enters INSERT with the caret at the end of the message box's text |
| `I` (Shift+i) | Ctrl+Home | enters INSERT with the caret at the start of the message box's text |
| `o` | End, then Shift+Enter | opens a new line below the caret's line and enters INSERT there |
| `O` (Shift+o) | Home, Shift+Enter, then Up | opens a new line above the caret's line and enters INSERT there |
| `j` | nothing | moves the message cursor one message down (newer) |
| `k` | nothing | moves the message cursor one message up (older) |
| `u` | nothing | scrolls the messages up a page, as `Ctrl+b` |
| `d` | nothing | scrolls the messages down a page, as `Ctrl+f` |
| `J` (Shift+j) | Alt+Down | next channel |
| `K` (Shift+k) | Alt+Up | previous channel |
| `g` `g` | nothing | scrolls to the top of the loaded messages, cursor on the oldest on screen |
| `G` (Shift+g) | nothing | scrolls to the bottom, cursor on the newest message |
| `H` (Shift+h) | nothing | message cursor to the top message on screen, or the one below it where the first may be cut off |
| `M` (Shift+m) | nothing | message cursor to the middle message on screen (the upper of the two middle ones) |
| `L` (Shift+l) | nothing | message cursor to the bottom message on screen, or the one above it where the message box may hide the last |
| `z` `z` | nothing | scrolls the cursor's message to the middle of the screen; the cursor stays on it |
| `z` `t` | nothing | scrolls the cursor's message to the top |
| `z` `b` | nothing | scrolls the cursor's message to the bottom |
| `Ctrl+e` | nothing | scrolls the list a line down |
| `Ctrl+y` | nothing | scrolls the list a line up |
| `Ctrl+d` | nothing | scrolls the list down half its height |
| `Ctrl+u` | nothing | scrolls the list up half its height |
| `Ctrl+f` | nothing | scrolls the list down a page |
| `Ctrl+b` | nothing | scrolls the list up a page |
| `g` `t` | Ctrl+Alt+Down | next server |
| `g` `T` (`g` then Shift+t) | Ctrl+Alt+Up | previous server |
| `g` `i` | Shift+Page Up | jumps to the first unread message (Phoenix's JUMP_TO_FIRST_UNREAD) |
| `Space` `Space` | Ctrl+K | opens the quick switcher and enters INSERT |
| `Ctrl+K` | Ctrl+K | same as `Space` `Space` |
| `Space` `f` | Ctrl+K | same as `Space` `Space` |
| `]` `u` | Alt+Shift+Down | next unread channel |
| `[` `u` | Alt+Shift+Up | previous unread channel |
| `]` `m` | Ctrl+Alt+Shift+Down | next unread channel with a mention |
| `[` `m` | Ctrl+Alt+Shift+Up | previous unread channel with a mention |
| `Ctrl+o` | Alt+Left | back (page history) |
| `Ctrl+i` | Alt+Right | forward |
| `/` | Ctrl+F | search this channel, and enters INSERT (Escape closes it whole in one press) |
| `Space` `s` `s` | Ctrl+F | same as `/` |
| `Space` `s` `g` | Ctrl+Shift+F | search everywhere, and enters INSERT (Escape closes it whole in one press, Return picks a result, as after `/`) |
| `Space` `i` | Ctrl+I | opens the inbox |
| `Space` `n` | Ctrl+I | opens the inbox, same as `Space` `i` (as in the original vimcord) |
| `Space` `p` | Ctrl+P | opens the pins |
| `Space` `m` | Ctrl+U | shows or hides the member list; in a DM, the user's profile panel (Phoenix's TOGGLE_USERS toggles whichever is at the window's right) |
| `Space` `a` | Ctrl+Shift+U | attach a file (opens the file picker) |
| `Space` `r` | Shift+Escape | marks the server read |
| `Space` `v` `m` | Ctrl+Shift+M | mute |
| `Space` `v` `d` | Ctrl+Shift+D | deafen |
| `Space` `,` | Ctrl+, | Discord's user settings |
| `Space` then `` ` `` | Ctrl+Alt+Right | switches between the last server and your DMs (Phoenix's TOGGLE_PREVIOUS_GUILD) |
| `?` (Shift+/) | nothing | opens the which-key box listing the top-level keys and `+groups`, titled `NORMAL`; Escape or `?` again closes it. Where no box can be drawn, it opens the keys page instead |
| `Escape` | nothing, or Discord's own Escape | backs out one thing per press (the Escape ladder): first any keys typed so far (a waiting `g`, `Space`, `z`…), then a list pane (back to messages), then, in the messages pane where vimcord lets Escape through to Discord, Discord's own Escape, which drops a pending reply; on the next press it marks the channel read |

After `A`, `I`, `o` and `O`, as after `i`, Escape only comes back to NORMAL. In a list pane (servers, channels, members), which holds Discord's keyboard focus, `A`, `I`, `o` and `O` send nothing and enter INSERT as `i` does.

`z` waits for its next key like `g`: the status bar shows it, and the which-key box, titled `z +align`, lists `z`, `t` and `b`. `zt`, `zz` and `zb` scroll the cursor's message exactly to the top, middle or bottom of the list, measured from where Discord drew its row (Phoenix's `align-message` call). On Discord Linux 2.0.100825, which draws chat rows without the message row render, so the cursor's row is not wrapped and Phoenix cannot measure it, vimcord falls back to an estimate: it takes the message's place among the rows on screen, with all rows taken to be one height, so with a tall row on screen (a picture, a long message) the message lands near the spot, not on it. `H` takes the first row on screen at the oldest message, and the row below it where older messages lie above, as the first may be cut off. When vimcord has seen no older message, `H` takes the first row and scrolls up a little so it shows. `L` takes the last at the newest message, and the row above it where newer messages lie below. When vimcord has seen no newer message, `L` takes the last row and scrolls down a little so it shows.

`Space` `s` `g` sends Ctrl+Shift+F, the second default key of Phoenix's FOCUS_SEARCH in its keyboard shortcuts list, as the original vimcord sends it for "search everywhere". Whether Phoenix's search then covers every server rather than this channel was not checked.

### On the message under the cursor

These act on the message the message cursor is on (`j` and `k`). With no cursor on a message
on screen, each one only shows a toast: "Put the cursor on a message first (j or k)".
Return is the exception: with no cursor on screen, it sends a plain Enter to Discord and shows no toast.

| Keys | Sends to Discord | Does |
| --- | --- | --- |
| `r` | the message menu's Reply | puts the reply bar on the message, pinging its author, and enters INSERT; Escape drops the reply unsent |
| `R` (Shift+r) | the message menu's Reply | the same, without the ping |
| `e` | the message menu's Edit (ui.edit-message) | opens your message under the cursor to edit, and enters INSERT; Escape cancels. Where the host lacks the call, Up edits only your newest message on screen, and only with an empty box. Where Discord opens no edit (a message of yours that forwards another), the toast "Discord did not open that message to edit" shows and vimcord goes back to NORMAL |
| `x` | Discord API request (delete) | asks "Delete message" first, quoting the start of the message; Cancel keeps it |
| `y` `y` | nothing | copies the message's text |
| `y` `l` | nothing | copies the message's link, as Discord's Copy Message Link does |
| `y` `i` | nothing | copies the message's ID |
| `+` | Phoenix's own reaction picker (ui.open-reaction-picker) | opens the picker beside the message in typing mode (INSERT): letters go to its search box. Escape switches to moving (NORMAL): h j k l move the emoji selection, i goes back to typing, a second Escape closes the picker. Return reacts with the selected emoji in either mode and comes back to NORMAL (Return has not been tried on a real message). A mouse click on an emoji, or outside the picker, also comes back to NORMAL. Where the picker cannot be opened, it picks from a list of 8 and adds it |
| `p` | Discord API request (pin) | pins the message, or unpins it when it is pinned |
| `f` | Discord API request (forward) | forwards it to one of your 8 latest DMs or group DMs, picked from a list |
| `U` (Shift+u) | Discord API request (mark unread) | marks the channel unread from this message on |
| `g` `d` | nothing | moves the cursor to the message this one replies to |
| `Return` | Phoenix's own media viewer (ui.open-media-viewer); with no cursor on screen, Enter | opens the message's first image or video in the viewer, full size: Escape closes it. Else its first link opens in the browser: the first http/https link in its text, else its first embed's link, else its first attachment; a toast "The message has no image, video or link" when there is none. With no cursor on a message on screen, Return sends a plain Enter to Discord and shows no toast, so Discord sends what is in its message box (a draft left after Escape, a pasted file). With the cursor on a message on screen, it does not send the draft |

Where the viewer cannot be opened (another Discord build), Return opens the image or video in the browser at full size instead. On a forwarded message Return opens what it forwards, in the same order. Checked live on Discord 2.0.101652, a forwarded picture opens in Phoenix's own media viewer, showing the picture itself, and the browser did not open. If the viewer refuses it, the browser opens it instead. A forwarded video has not been tried.

Links outside Discord (any site but Discord's own) need Sunbird's `http` grant, which vimcord holds
so that Return can hand a link to the browser; vimcord makes no web requests of its own
with it. Without the grant Sunbird refused such links and vimcord showed "vimcord cannot open links
on this build".

`y` waits for the next key, as `g` does, and the status bar shows it. A toast says what was
copied. Pin, unpin, delete, react, forward and mark unread are sent as Discord API requests
through Sunbird's own session: vimcord holds Sunbird's `discord_write` grant for them. The
change comes back to the screen through the gateway. A toast says what Discord did, such as
"Pinned the message", or "Discord did not let you pin it (no permission)" or "(HTTP status)"
when it refused.

The new keys are Phoenix's own defaults, read from its keyboard shortcuts list in the Linux
build of 2026-11-23 (UNREAD_NEXT/PREV, JUMP_TO_FIRST_UNREAD, MENTION_CHANNEL_NEXT/PREV,
NAVIGATE_BACK/FORWARD, FOCUS_SEARCH, TOGGLE_INBOX, TOGGLE_CHANNEL_PINS, UPLOAD_FILE,
MARK_SERVER_READ, TOGGLE_MUTE, TOGGLE_DEAFEN, TOGGLE_USERS, USER_SETTINGS,
TOGGLE_PREVIOUS_GUILD). Ctrl+o and Ctrl+i are held with Ctrl in NORMAL, so Discord's own
Ctrl+I (inbox) is reached through `Space` `i` there. Ctrl+u is held with Ctrl in NORMAL too, so
Discord's own Ctrl+U (member list) is reached through `Space` `m` there. A pending `]`,
`[`, `Space` `v` or `Space` `s` shows in the status bar like `g`, and the which-key box lists its
next keys too; any key that does not finish it clears it. The mute and deafen keys are untested (vimcord-check never sends them, as they
change the account's voice state). Phoenix's list also has Ctrl+Shift+D near a bug-report
entry, so if `Space` `v` `d` opens something else, report it.

Every other printable key is held and dropped too: letters, digits, the US punctuation keys
(`-`, `=`, `[`, `]`, `;`, `'`, ``` ` ```, `\`, `,`, `.`, `/`), each plain and with Shift, and
Shift+Space. Nothing typed in NORMAL reaches the message box. Escape, Tab, the arrows
(while no prefix waits) and Ctrl or Alt chords still pass through to Discord, except Ctrl+o,
Ctrl+i, Ctrl+e, Ctrl+y, Ctrl+d, Ctrl+u, Ctrl+f, Ctrl+b, Ctrl+h, Ctrl+l and Ctrl+k, which are held. Ctrl+k goes on
to Discord once vimcord is in INSERT; the other ten never reach it in NORMAL, so its Ctrl+F search
is still `/`.

Holding a key repeats it at the system's repeat rate only for these keys: `j`, `k`, `J`, `K`, `u`,
`d`, Ctrl+e, Ctrl+y, Ctrl+d, Ctrl+u, Ctrl+f and Ctrl+b. In a list pane `j`, `k`, Ctrl+d and Ctrl+u
move the ring, and while the reaction picker is open `h`, `j`, `k` and `l` move its selection. Every
other key runs once per press, however long it is held, so Ctrl+o, Ctrl+i, `g` `g`, `G`, `Space`
`Space` and Backspace never repeat. Whether a hold repeats is settled at its first press, so the last
key of a sequence never repeats: holding `g` `d` does not page down.

A key that does not finish a pending `g`, `y` or `Space` clears it and does nothing else. `t` and
`T` alone do nothing; Escape in NORMAL is not held. Any other printable key does nothing too.

The message box has focus by default, so NORMAL sends no key that acts on its text. Up there
opens your last message to edit it, and Down, Home and End move the cursor; Ctrl+Home and
Ctrl+End move it too. Page Up and Page Down are Phoenix's own "scroll chat up / down" (its
keyboard shortcuts list names them `SCROLL_UP` and `SCROLL_DOWN`), which scroll the messages a
page wherever focus is. Phoenix has no key that scrolls by a line or a half page, or that goes to
the top or bottom of the messages and leaves the message box alone. So on Linux desktop vimcord
scrolls the list itself, by a share of a page, and `j`, `k`, `gg`, `G` and the Ctrl keys send no
key.

**The message cursor.** `j` and `k` move a highlight over the messages on screen: a 3-pixel blue
bar on the left edge of one message and a faint blue wash behind it. The text keeps its colours.
`j` moves it one message down (newer), `k` one up (older). The first `j` or `k` only places it,
on the newest message on screen. When the cursor comes within two rows of the top or bottom edge
of the list, the list scrolls a nudge ahead of it: a fifth of a page, or about one and a half rows
where the rows on screen are tall. So the rows past it are already drawn when the next press comes.
The list waits for one nudge to draw before it asks for the next, so it never runs away from the
cursor. From the edge row itself (the list drew late, or the row is tall), a press nudges and takes
the next row as soon as the list has drawn it, not after a fixed wait. A message taller than the
screen still takes a few presses to pass. Holding `j` or `k` moves the cursor one message per key
repeat, at the system's repeat rate (40 a second after 250 ms on Omarchy). Presses that come while
a move still waits for the list to draw are dropped, not queued: the cursor stops the moment the
key is let go and never catches up afterwards. A held key never skips a message. Where the list
cannot keep up (very tall rows such as pictures, or Discord loading older messages at the top), the
cursor moves fewer messages than repeats, still in order. In vimcord-check (measured 2026-12-10, a
channel of tall rows), a 2 s hold of `k` moved 49 to 62 messages for about 71 repeats, and a hold of
`j` back about one per repeat, with nothing moving after release. If the cursor was scrolled off screen (with the mouse, or by changing
channel), the next `j` or `k` puts it on the on-screen row nearest to where it was.

`gg` scrolls to the top of the loaded messages and puts the cursor on the oldest message on
screen; Discord may then load older ones. One scroll can stop a few messages short of the end, so
`gg` then scrolls up to two pages further, while other rows still come, and the cursor goes along.
On a busy machine the list draws late, so `gg` looks for other rows for up to 5 s, until another key
moves the cursor. Where Discord loads older messages in that time, `gg` can end up to two pages into
them.

`G` scrolls to the bottom and puts the cursor on the newest message. After a long scroll up,
Discord drops the newest messages ("You're Viewing Older Messages") and loads them a batch at a
time as the list reaches its end, so from far up `G` takes a moment: it scrolls to the end again
and again while newer messages keep coming, for up to 20 s. It gives up after about 4 s in which
nothing newer loads while it is still short of the newest message it saw in the channel. Another
key that moves the message cursor, a channel change, or entering INSERT ends this. It is not
Discord's Jump To Present, which would fetch the newest messages at once.

`Ctrl+e` and `Ctrl+y` scroll the list a line down and up, a twentieth of a Page Down step.
`Ctrl+d` and `Ctrl+u` scroll half the list's height, and `Ctrl+f` and `Ctrl+b` a page, as far as
Page Down and Page Up. The cursor stays on its message while that message is on screen; otherwise
it comes to the nearest row that shows: the last row may be behind the message box, so where newer
messages lie below it the cursor takes the row above. The cursor shows in NORMAL only: INSERT hides it, and
Escape brings it back.

Where the host cannot draw the cursor, `j` and `k` fall back to Page Down and Page Up. Where it
cannot scroll by a share of a page (Discord's page scroll is not found on that build), the cursor
still moves over the rows on screen, `j` or `k` on the edge row pages
instead of nudging, and `gg` and `G` page 10 times toward the oldest or newest messages; press
again to go further.

`u` and `d` scroll a page each, as far as Page Up and Page Down, and the cursor comes along as with
`Ctrl+b` and `Ctrl+f`. Pages jump: vimcord holds Sunbird's
`no-page-glide` tweak, so `u`, `d`, `gg` and `G`, and the nudges of `j` and `k`, move the messages
at once, as with Discord's Reduced Motion, without turning that account setting on. The tweak is
Linux only; where the host refuses it, vimcord logs "pages glide on this build" and pages glide
for about half a second. Delete is `x` and mark unread is `U`, because `d` and `u` page.

### INSERT

| Keys | Sends to Discord | Does |
| --- | --- | --- |
| `Escape` | Ctrl+F, a period, Escape, Escape after the quick switcher (Space Space, Ctrl+K, Space `f`) or search (`/`, Space `s` `s`, Space `s` `g`); one Escape after a reply, an edit or the like that vimcord opened; nothing after `i` | returns to NORMAL; closes the quick switcher or search whole in one press |

A second Escape, in NORMAL, is not held, so it reaches Discord as before, unless a prefix waits or a list pane is picked: then vimcord holds it (see Escape in the NORMAL table).

Every other key reaches Discord as typed.

### Not yet

- `Space` `v` `x` (disconnect from voice): Phoenix's "Disconnect From Voice Channel" keybind
  has no default key, so vimcord cannot send one. The key is held and does nothing.
- `t` (open or start a thread) is not bound. Phoenix gives plugins no way to open a thread or
  any channel. Its client commands for it (open_thread_sidebar, select_channel,
  jump_to_message) need Discord's async runtime, which a plugin's command call cannot drive:
  they come back pending, and one crashed Discord in a test that used made-up IDs.
- `e` edits only your newest message on screen, and only where the host lacks `ui.edit-message`
  (a Linux desktop Discord build without the command). There Discord's Up edits your last
  message, so if you have a newer message below the screen, Up edits that one instead, and if the
  box has text, Up only moves the caret.
- `+` opens Phoenix's reaction picker only on Linux desktop (checked on Discord Phoenix 2.0.100825
  and 2.0.101652, where its calls were found). On a build where its calls are not found `+` offers
  only the 8 listed reactions. While the picker is open, vimcord reads Discord's keyboard focus every 100 ms, so a click on an emoji or outside the picker closes it and comes back to NORMAL (B184). vimcord notes the focus's key at each `+` and each list pane pick, and once the picker has taken the focus, a noted key again means it closed. A click that puts the focus on a key never noted (another list's row, say) is not seen: vimcord then stays in INSERT until Escape, as before. A click within 100 ms of the picker opening is not covered, and Shift+click on an emoji is not verified.
- `f` forwards only to DMs and group DMs, not to server channels, and only to your 8 latest.
- `g` `d` looks only within 10 pages of loaded messages; past that it shows a toast.
- Delete, pin, forward and mark unread have never been tried on a real message. React has opened
  the picker on one, searched it (t h u), moved its selection with l in moving mode and closed it
  with Escape, without reacting, so no reaction has been added. By the project's rule, account-changing requests are not sent to test, so none of these
  has run against a real message. Whether Phoenix shows the unread line at once after `U` is not known:
  the read mark goes through the API, and the gateway may not tell the same client.
- After Escape or `3`, Discord keeps its ring in the list until you type a letter (which goes to
  the message box) or click. Page Up, Page Down and the message cursor keys still act on the
  messages.
- The members pane needs the member list shown: Space `m` shows it in a server, and in a DM it shows the profile panel instead. Otherwise `4` moves no focus. vimcord
  finds the member list by its place among Discord's F6 sections, so with another panel in its
  place (a DM's profile panel) `4` may put the focus in that panel instead (not tried).
- When the row Discord rang last in the DM list has scrolled out of view (after holding `j` over
  many DMs, a wheel scroll, or the list re-sorting), Shift+Tab and Tab ring no row, and `G`,
  `Ctrl+d` and Return do nothing there until a row is ringed again (`g` `g`, pressing `2` after the list has
  scrolled back, or clicking a row). Checked in a headless check on Linux only, not yet on a desktop.
- Return does what Discord's own Enter does on the ringed row: on a voice channel that would
  join it, so look before pressing Return on one (not tried). On a server folder it opened no
  server in a check run, yet vimcord still goes back to the messages pane.
- If you click into the message box while in a list pane, `j` and `k` go there as Down and Up
  (press `2` or `1` again to put the focus back in the list).

- `gu` (profile) and profile/menu popout navigation are not ported yet (out of this task).
- `zt`, `zz`, `zb` are exact on Discord Linux 2.0.1 and still estimates on 2.0.100825, which draws chat rows without the message row render (see the paragraph under NORMAL). Measuring rows on table-drawn builds would make them exact there too.
- The Escape ladder's last two steps are Discord's own Escape. Whether one Escape with a pending reply in NORMAL only drops the reply, or also marks the channel read, was not checked on Phoenix. (After `r` the reply is usually dropped by INSERT's Escape already, which vimcord-check covers.)
- On the Friends page, `H` and `L` move the cursor as anywhere else; the original vimcord's Friends tab switching is not ported, as Phoenix gives no way to tell the Friends page apart.
- Frame 4 goes around whichever panel is at the window's right: the member list in a server
  channel, or a DM's profile panel in a DM. It disappears when that panel is hidden (Space `m`),
  and the messages frame then reaches the window's right edge.
- Sunbird tells whether each panel is shown, but not its width. The widths are Discord's own fixed
  ones, measured at 100% zoom: the member list is 264 px plus its 1 px border, a DM's profile is
  322 px. They are the same at any window width. If a Discord update changes those widths, frame 4
  will sit off until the numbers are updated.
- The frames follow Discord's zoom (Ctrl+= and Ctrl+-): their top stays under the title bar and
  their edges on the sidebar and the right panel (checked at 110%).
- Other panels Discord may show at the right (for example a group DM's member list or a thread's
  panel) were not tried. If neither the member list nor a DM's profile is on screen, frame 4 is
  left out.
- The profile and menu popouts are not restyled.

## Install for everyday use

The site's Sunbird launcher downloads the upstream loader, which refuses vimcord ("needs a
newer Sunbird"). To use vimcord day to day, install this fork's loader beside it:

    scripts/dev-linux.sh vimcord-install

It builds the release loader and vimcord from this checkout, copies the loader and a launcher
into `~/.local/share/sunbird-vimcord/` (a folder of its own, which the site launcher's
auto-update never writes over), copies `vimcord.wasm` into Sunbird's plugins folder, and adds
a "Sunbird (vimcord)" entry to the app menu. It honours `XDG_DATA_HOME`, and the command itself
does not start or close Discord. Open "Sunbird (vimcord)" from the menu; like the site's entry,
it restarts a Discord that is running without its loader. The first time, turn vimcord on in
User Settings -> Sunbird. Run the command again after pulling to update. The plugins folder is
shared, so the site's Sunbird still finds `vimcord.wasm` and only notes in its log that it
refuses it. `scripts/dev-linux.sh vimcord-uninstall` removes the folder, the menu entry and
`vimcord.wasm` (also the copy `scripts/dev-linux.sh vimcord` installed), and leaves the site's
Sunbird launcher as it is.

## Build

From `plugins/`: `cargo build --release --locked`. The keymap is a pure function in
`src/keymap.rs`; its tests now run in the repo's test gate (`cargo test --workspace` at the
repo root) through the host-only crate `plugins/vimcord/host-tests`, which includes
`src/keymap.rs` by path, because the `plugins/` workspace builds std for wasm and cannot run
`cargo test` on the host. Run just them with `cargo test -p vimcord-host-tests` from the repo root.
