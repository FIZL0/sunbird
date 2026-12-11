# T25 vimcord: a video plays in Phoenix's media viewer after Return

F39 skipped this check. Its first run showed the viewer and its buttons,
but the video frame stayed black under headless sway. This session ran the
check itself.

## What I did

1. Ran `VIMCORD_CHECK_AREAS=open scripts/dev-linux.sh vimcord-check` on
   Linux Discord Phoenix in headless sway. It passed. The link opened at
   message 9 (stand-in xdg-open), the viewer opened at message 12, and
   Escape closed it. But that media was an image, not a video, so it did
   not answer this check.
2. To reach a video, started vimcord-check with
   `VIMCORD_CHECK_AREAS=none VIMCORD_CHECK_SETTLE=900`. Discord idled in
   the headless sway with the debug shell up. Through the debug shell's
   `/eval` (the Discord requests were read-only; selecting the channel
   changes only what the client shows):
   - `phoenix.discord.get('/guilds/<id>/messages/search?has=video')` over
     the account's servers. Many calls answered 429 after the first few,
     but enough answered.
   - `GET /channels/<id>/messages?limit=30` to find a channel whose
     second-newest message has a video/mp4 attachment.
   - `phoenix.discord.command("select_channel", {guild_id, channel_id})`
     changed the client's selected channel but not the view. Ctrl+K Return
     (the quick switcher's most recent channel) then opened it.
3. In that channel, with wtype on the headless sway's display: G, k (cursor
   on the video message), Return. The log said
   `media viewer: opened on message ...`. Phoenix's video log said:
   - GStreamer had no Vulkan hardware decoder for the stream. It fell back
     to software decode, avdec_h264 (libav), with output=CPU.
   - It fetched through the app's HTTP client, since GStreamer has no
     souphttpsrc.
   - A warning: frames late or dropped (late=17 and dropped=28 of 272
     frames, about 17%; the log's `per_second=8` is cut off in the line I
     read). So playback under headless sway is software decode and
     somewhat choppy, but it plays.
4. Took screenshots 3, 5 and 7 seconds after Return. Each shows the full
   viewer window with the author bar and buttons. The video's picture is
   not black, and it changes between shots: the scene moves on.
   `magick compare -metric AE -fuzz 8%` counted about 17,000 px that differ
   between each pair. Escape closed the viewer, and the channel list showed
   again.
5. Deleted the screenshots after looking at them, because they show the
   account's chats.

## Result

The check passes. A video plays in Phoenix's media viewer after Return,
also under headless sway. The black frame in F39's run was likely that one
video or its timing. I did not check which.

No code changed.

## Ideas

Making the video case a repeatable vimcord-check step is left open. The
open area's walk finds whatever media is in the most recent channel. Finding
a video needs search, and search rate-limits.

## Not verified

- Why F39's run showed a black frame. That video was not found again.
- Playback with a hardware decoder (Vulkan Video), or on a real desktop.
  Headless sway took the software path.
- Sound. The headless check does not listen to audio.
- A repeat of this pass: the screenshots were deleted for privacy, and the
  video was found by search in this session only.
