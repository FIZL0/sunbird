# T76: cursor_walk run again with the narrower bar column

Found: with T59's 40 px bar column (CHECK_BAR_STRIP), cursor_walk still finds the cursor's bar during and after both 2 s holds. The run failed only on "k held: the cursor did not go one way only". That is B105 (filed by T75), not the bar column. No code changed.

Next: none for this task. B105 covers the held-k order.

## What I did

- Ran `VIMCORD_CHECK_AREAS=cursor_walk sh scripts/dev-linux.sh vimcord-check` on the default Discord Phoenix build, signed in ("Discord is signed in").
- Results:
  - The walk passed: 20 k then 20 j, in order. 10 k then 10 j fast: 10 up and 10 back, in order.
  - Held k, 2005 ms: about 71 repeats. The cursor moved 168 messages in 69 moves, and 0 moves after release.
  - Held j, 2005 ms: about 71 repeats. The cursor moved 171 messages in 69 moves, and 0 moves after release.
  - Neither "no cursor bar on screen 1.2 s into the hold" nor "no cursor bar on screen after the hold" was printed. So check_cursor_bar found the bar in the narrow column all 4 times.
  - The long channel did not open again (B104). The rate check was skipped with its NOTE.
- I looked at screenshot 03, cropped to x 320-440 so no chat text shows. vimcord's blue bar sits at the list's left edge on the cursor's row, inside the 355-395 column. The screenshots and the crop were deleted after.

## The one fail

- `FAIL: k held: the cursor did not go one way only`.
- The log shows why. During the held k, the cursor went to 1577926259856384042 ("by 2"). The next k went to 1578339182672216065, which is a newer message. After that it went on going older.
- So vimcord's cursor really stepped back once while older history loaded. This was not a screen-reading mistake.
- T75 saw the same fail twice and filed B105 for it (on T75's branch, not merged yet). I filed nothing new.

## Not verified

- I ran it on the installed default build only, not on 2.0.1 (T59's build). The bar's x (374-376) is the same on both builds, per T59.
- shellcheck is not installed on this machine. No script changed.
