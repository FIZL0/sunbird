Found: on Linux Discord 2.0.100825 the cursor's row can be measured by adding a keyed component to the node the body builder returns; its div tracks the row-place ScrollHandle.

Next: F35 (make zt, zz and zb exact on 2.0.100825 with this recipe).

## What

- The body builder (0xfa1a1e5) returns the row's node (Rc<Node>).
- favorite_media's PosterStar symbols are already located on this build (node_new 0xed6f1a0, component 0x105aa64e, push 0x1162032d). They put an `Rc<dyn Fn(&mut Window, &mut App) -> AnyElement>` into a node tree.
- Temporary probe (removed, not committed): after the body builder, for the message cursor's message, push a component keyed `sunbird-row-<id>` (fallback node_new(), closure over a u64 message id, vtable RcFnVtbl::for_u64). The closure returns a div with position absolute, inset 0, passed to row_place::track.
- Second blocker: crates/runtime-desktop/src/lib.rs align_message returns NotFoundInThisBuild when message_cursor::highlights() or !accessories::rows_wrap() (an F30-era guard). The probe lifted it. With only the component and the guard still there, z z never reached list_scroll::align.

## Results

- Headless vimcord-check, release loader:
  - "align Bottom, row [375, -321, 885, 1003] in list [375, 82, 901, 640]: -0.069 pages"
  - "align Middle, row [375, -281, ...]: -0.315 pages"
  - "align Top, row [375, -99, ...]: -0.314 pages"
  Each next row y is exactly where the previous scroll should have put it, so the bounds are right and zb, zz, zt move the list.
- check-scroll.sh CHECK_LIST_TOP/BOTTOM should be 108 and 748 on 2.0.100825 (list at y 82..722 in the window, window 26 px down the headless screen), and 157 and 748 on 2.0.1.
- Live runs: the channel had a 1003 px message, taller than the 640 px list. In the last run z b, z z, z t and the middle step passed (-32 px, against the 2.0.1 edges). The H, L and H again steps failed with "no ring moved". They also failed in the runs where align was still refused. Likely cause, an inference: one message fills the screen.
- Screenshots and logs deleted (private chats). As every vimcord-check does, the checks copied the vimcord.wasm built from this branch (same source as main) into the person's plugin folder.

## Not verified

- A short message row. Only a taller-than-list one was aligned.
- Whether the added absolute child changes any row's layout or spacing (not compared).
- Recycled or unchanged rows, and moving the message cursor between rows beyond these steps.
- Windows and macOS.
- 2.0.1 with the change (it draws rows through the render, which already wraps them).
