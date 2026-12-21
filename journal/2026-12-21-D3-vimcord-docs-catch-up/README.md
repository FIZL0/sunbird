# D3: vimcord docs catch up with the app

Changed statements, and the code each was checked against:

| Statement | Checked against |
| --- | --- |
| README and `wit/ui.wit`: which-key box is one column, bottom right | `crates/runtime-desktop/src/which_key.rs` (`dock`, `build_box`) |
| Width 30 to 50 characters, longer lines cut with `…` | `which_key.rs` `MIN_CHARS`, `MAX_CHARS`, `Grid::line_chars`, `clip` |
| 80% height, clear of the top band, `↓ 12 more` | `which_key.rs` `fit_lines`, `TOP_PX`, `counts` |
| `?` box shows the scroll hint; Ctrl+d/u scroll half the view | `plugins/vimcord/src/help.rs` (`HELP_HINTS`, `HALF_PAGE`), `press.rs` (`help::box_open`) |
| `wit/ui.wit`: divider starts a group drawn straight under the last; heading, muted, empty root | `crates/runtime/src/wasm/which_key.rs` `columns`, `which_key.rs` `grid` |
| README Omarchy colors: files, fallback | `crates/runtime-desktop/src/omarchy_colors.rs`, `plugins/vimcord/src/look.rs` (`Colors::css`, `omarchy_css`) |
| README: when the theme is read again | `plugins/vimcord/src/look_shown.rs` (`apply`, `set`, `pick`), `lib.rs`, `status.rs` |
| `wit/ui.wit` `scroll-at`: works before any wheel (also stale, found on the way) | `crates/runtime-desktop/src/dispatch.rs` (module doc, `scroll_at`) |
| upstream note: the function list | `git diff 1f740a57~1 HEAD -- wit` |
| upstream note: upstream has none of them | `git fetch upstream`, `git grep` on `upstream/main -- wit`, no match |
| upstream note F1: key names, repeats, keys waiting for `on-event` | `wit/ui.wit` (`shortcut`, `add-shortcut`), `crates/runtime/src/wasm/imports.rs` |
| upstream note F2 and F3: key list, repeats | `wit/ui.wit` (`send-key`, `add-shortcut-with-repeats`) |
| upstream note: `status-bar` slot, `composer.caret` | `runtime-desktop/src/status_bar.rs`, `runtime-desktop/src/lib.rs` (`Hold::HiddenCaret`) |
| upstream note: offer or fork only | module docs of `message_cursor.rs`, `rows.rs`, `list_scroll.rs`, `focus.rs`, `reactions/picker.rs`, `media_viewer.rs`, `ring_slot.rs`, `dispatch.rs`, `status_bar.rs`; `runtime-desktop/src/lib.rs` |

The offer/fork split is a recommendation; the person submits the PR and can move any row.

Not fixed here (outside this task's files), filed as a follow-up: the "Colors" setting's
description in `plugins/vimcord/src/lib.rs` and a few doc comments.

## Not verified

- Nothing was run against Discord: every statement is checked by reading the code.
