# B178a: live check of e and Return on forwarded messages

Result: both live checks done on Discord 2.0.101652. One bug found and fixed: e on a message Discord will not edit
left vimcord in INSERT with no editor. check-edit.sh now proves the editor.

## Before the fix (main, 84c71857, plus log lines only)

- e on another person's message, live: FAILED. The log said `edit: ... ran true`, ui.edit-message answered Ok,
  the status bar showed INSERT, and no editor was on screen. So Discord ignores the command silently. vimcord's
  author check was off for this test, so the command went to a message that was not yours.
- Not pressed before the fix on your own forwarded message, the case a person can meet, as Discord has no Edit for
  it: seen only after, below.
- First run of the edit area as it was: passed. Its screenshots showed the editor open and gone after Escape, but
  it could also have passed without an editor.

## The fix

- `crates/runtime-desktop/src/reactions/picker.rs`: when Discord opens an edit, the chat pane holds the message's ID
  (at offset 0x1668 of 0x2380 bytes on this build) as the command returns. When Discord ignores it, the pane does
  not. The pane is searched before and after the command. No fixed offset is in the code: the place is learned from
  the first edit that opens.
- ui.edit-message now answers `failed` when no edit opened, so vimcord shows its toast and goes back to NORMAL.
  Log line: `edit: message N, ran true, opened true|false`. `wit/ui.wit` says so.
- Once the place is known only it counts, and when the pane cannot be read the edit counts as open, as before, with a
  warning in the log (both from the spec review).
- check-edit.sh also presses e on a forwarded message of yours when the place has one: the log must say
  `opened false` and the status bar must show NORMAL as before.
- check-edit.sh: only takes a message of plain letters, digits and punctuation. It copies all text of the focused
  box and compares its checksum with the message's. The message box strip must be unchanged. The edited row's
  ground colour (#242425 in system24: 28061 and 34016 pixels while open, 10 or fewer otherwise) must show after e
  and be gone after Escape.

## After

- The edit area passes with all of these.
- Host tests `an_ignored_edit_is_told_from_an_opened_one` and `a_panes_words_are_searched_for_the_message` pass.
- e on your own forwarded message, live, after the fix: the log says `ran true, opened false`, vimcord shows
  "Discord did not open that message to edit" and is in NORMAL (the next k moved the cursor). On a plain message of
  yours in the same run, e opened the edit twice, with an Escape between.

## Forward

- Return on a forwarded message with a picture (found by its ID through Discord's API, 31 up in a DM): the log says
  `media viewer: opened on message`, the viewer shows the picture itself, and the stand-in xdg-open was not called.

## Tried and failed

- Comparing the messages pane before e and after Escape: Escape near the newest message scrolls the list to its end,
  so the pictures differ with the editor gone. Replaced by the ground colour.
- Reading the edit command's code in Discord's binary: it goes through a function looked up at run time, so it was
  measured live instead.

## Not verified

- A forwarded video in the viewer (only a picture was tried).
- The edit check at a window size other than 1280x800 (its pane place is fixed there).
- The Up fallback on Windows, macOS and other builds.
- Whether Discord can ignore Reply in the same way (ui.reply-to still answers Ok once the command ran).

All screenshots were deleted.
