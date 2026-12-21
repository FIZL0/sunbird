# TEMPORARY B130 probe
check_switcher_probe_steps() {
   check_step "A0 idle" -s 10
   check_step "A1 ctrlk" -M ctrl -k k -m ctrl
   check_step "A2 how" -k h -k o -k w
   check_step "A3 esc" -k Escape
   check_step "A4 esc" -k Escape
   check_step "B1 ctrlk how period" -M ctrl -k k -m ctrl -s 800 -k h -k o -k w -k period
   check_step "B2 esc" -k Escape
   check_step "B3 esc" -k Escape
   check_step "D1 ctrlk how" -M ctrl -k k -m ctrl -s 800 -k h -k o -k w
   check_step "D2 ctrlk in insert" -M ctrl -k k -m ctrl
   check_step "D3 ctrlk again" -M ctrl -k k -m ctrl
   check_step "D4 esc" -k Escape
   check_step "G1 ctrlk how" -M ctrl -k k -m ctrl -s 800 -k h -k o -k w
   check_step "G2 ctrlf" -M ctrl -k f -m ctrl
   check_step "G3 period" -k period
   check_step "G4 esc" -k Escape
   check_step "G5 esc" -k Escape
   check_step "E1 ctrlk how" -M ctrl -k k -m ctrl -s 800 -k h -k o -k w
   check_pointer move 330 700 wait 200 click wait 500
   check_step "E2 clicked" -s 10
   check_step "E3 period" -k period
   check_step "E4 backspace" -k BackSpace
   check_step "E5 ctrlk" -M ctrl -k k -m ctrl
   check_step "E6 esc" -k Escape
}
