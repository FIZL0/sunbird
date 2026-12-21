# T124: check-honeypot-test's panels cases reach the pane steps

The two panels cases in check-honeypot-test.sh (one with titles at once, one with titles 3 s late) passed without testing the pane steps. Since B160, check_settings_steps in check-panels.sh ends the check when Discord's settings do not show. The test had no stand-in for check_open_side and check_open_differs, which live in check-open.sh and are not sourced by the test. So each panels case printed "command not found" three times, then the check ended there, and the case still passed.

## What I did

- check-honeypot-test.sh: the stand-in Discord now keeps whether settings are open (Space comma opens them, Escape closes them).
- check-honeypot-test.sh: stand-ins for check_open_side and check_open_differs tell open from closed by that state, with no picture taken.
- check-honeypot-test.sh: CHECK_DIR is set to the test's no-shots path. It was empty, so check_private_drop's rm named files at /.
- check-honeypot-test.sh: fake_run prints "fake: ended" when an area's steps run to their end, and test_area fails a case without it. This also covers look, list_hold and big_server_hold. The two places cases that run to their end call their steps directly and got the same check, after the spec review.
- check-honeypot-test.sh: the case "big_server_hold: its first channel is #do-not-type" ends early on purpose, because the area refuses to press keys in that channel. It names what the check says there in WANT_END, and fails if the steps run to the end or end without saying it.

## Before

- Each panels case: "command not found" three times, output stopped after Space comma, and both cases passed.

## After

- check-honeypot-test passes.
- No "command not found" in its output.
- Both panels cases reach "l in the servers pane: the ringed row opens" and the Ctrl-o after it.
- No scripted title had to change.
- The new failure works: a temporary copy whose Space comma opens nothing failed both panels cases with "its steps ended before the last one". The copy was deleted.

## Not verified

- Nothing live was run, as only the offline test changed.
- shellcheck is not installed here (`command -v shellcheck` finds nothing), so it was not run.
- A FAIL line inside an area that still runs to its end does not fail the case, as before. The panels cases print none now.
