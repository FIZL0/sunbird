# shellcheck shell=sh
# R17b probe (temporary): does a synthetic list-handler call scroll the DM list?
check_r17b_steps() {
   P=/home/ryha/.cache/claude-tmp/r17b
   F=/home/ryha/.cache/claude-tmp/r17b-fire
   mkdir -p "$P"
   rm -f "$F"
   check_bar_changes "1: servers" -k 1 || exit 1
   check_title_note "Return: DMs" -k Return || exit 1
   check_bar_changes "2: channels pane" -k 2 || exit 1
   sleep 1
   check_pointer move "$CHECK_DM_LIST_X" "$CHECK_DM_LIST_Y" wait 500
   check_pointer wheel 3 wait 1000
   a=$(grep -a 'R17b list handler' "$LOG" | sed 's/.*this=\(0x[0-9a-f]*\).*/\1/' | sort -u | tr '\n' ' ')
   echo "thises: $a"
   n=0
   for t in $a; do
      n=$((n + 1))
      check_pointer wheelup 60 wait 2500
      grim -g "$CHECK_DM_LIST" "$P/$n-top.png"
      check_pointer wheel 3 wait 1500
      grim -g "$CHECK_DM_LIST" "$P/$n-real.png"
      check_pointer wheelup 60 wait 2500
      echo "$t 15" >"$F"
      check_pointer wheel 3 wait 1500
      grim -g "$CHECK_DM_LIST" "$P/$n-fire.png"
      echo "candidate $t: top $(cksum <"$P/$n-top.png" | cut -d' ' -f1) real $(cksum <"$P/$n-real.png" | cut -d' ' -f1) fire $(cksum <"$P/$n-fire.png" | cut -d' ' -f1)"
      rm -f "$F"
   done
   grep -a 'R17b fire' "$LOG" | cut -c1-200
   check_pointer move $((CHECK_W - 2)) 2 wait 300
}
