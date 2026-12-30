#!/bin/sh
# late.sh <sunhook checkout> <output folder>: builds late.c with sunhook's own
# sh_fixup.c and runs each case 20 times.
set -eu
here=$(cd "$(dirname "$0")" && pwd)
src=$1/shadowhook/src/main/cpp
clang -std=gnu11 -Os -w -D_GNU_SOURCE -I"$src" -I"$src/include" -I"$src/arch/x86" -I"$src/common" \
   -I"$src/third_party/lss" -I"$src/third_party/bsd" "$here/late.c" "$src/common/sh_fixup.c" -o "$2/late" -lpthread
for args in "ontime" "late" "late handler"; do
   for _ in 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 20; do
      code=0
      # shellcheck disable=SC2086
      "$2/late" $args >/dev/null 2>&1 || code=$?
      echo "$args: exit $code"
   done
done | sort | uniq -c
