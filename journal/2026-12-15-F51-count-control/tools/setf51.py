#!/usr/bin/env python3
"""F51 write modes over R51's set (WORK/set.txt from set51.py build), splitting the slot's group of 40 into pointer
upper halves and other words. A pointer upper half: a word at an address that is 4 mod 8 whose p1 or p2 value is in
0x5500..0x7fff (the upper 32 bits of a heap, image, mmap or stack address on x86-64 Linux).
  setf51.py write WORK new|old GROUP clean SLOT_HEX  -> the slot plus the group's words that are not pointer halves
  setf51.py write WORK new|old GROUP ptr:I SLOT_HEX  -> the group's I-th pointer half alone (no slot)
  setf51.py write WORK new|old GROUP safe SLOT_HEX   -> the slot plus the words at 4 mod 8 that are not pointer halves
  setf51.py write WORK new|old GROUP al8:I SLOT_HEX  -> the group's I-th word at an 8-aligned address alone (no slot)
  setf51.py count WORK GROUP SLOT_HEX               -> how many clean words and pointer halves the group has"""
import os, socket, sys


def ctl(*a):
    s = socket.socket(socket.AF_UNIX)
    s.connect(os.path.join(os.environ["R30_DIR"], "ctl.sock"))
    s.sendall((" ".join(a) + "\n").encode())
    return s.makefile().readline().strip()


def is_half(r):
    a, x, y = r
    return a % 8 == 4 and (0x5500 <= x < 0x8000 or 0x5500 <= y < 0x8000)


def group(W, g):
    rows = []
    for line in open(f"{W}/set.txt"):
        a, x, y = line.split()
        rows.append((int(a, 16), int(x), int(y)))
    return rows[g * 40:(g + 1) * 40]


cmd = sys.argv[1]
if cmd == "count":
    rows, slot = group(sys.argv[2], int(sys.argv[3])), int(sys.argv[4], 16)
    print("clean", sum(1 for r in rows if not is_half(r) and r[0] != slot), "halves", sum(1 for r in rows if is_half(r)),
          "safe", sum(1 for r in rows if r[0] % 8 == 4 and not is_half(r) and r[0] != slot),
          "8-aligned", sum(1 for r in rows if r[0] % 8 == 0))
elif cmd == "write":
    W, which, g, mode, slot = sys.argv[2], sys.argv[3], int(sys.argv[4]), sys.argv[5], int(sys.argv[6], 16)
    rows = group(W, g)
    if mode == "clean":
        rows = [r for r in rows if not is_half(r)]
    elif mode.startswith("ptr:"):
        rows = [r for r in rows if is_half(r)][int(mode[4:]):int(mode[4:]) + 1]
    elif mode == "safe":
        rows = [r for r in rows if r[0] % 8 == 4 and not is_half(r)]
    elif mode.startswith("al8:"):
        rows = [r for r in rows if r[0] % 8 == 0][int(mode[4:]):int(mode[4:]) + 1]
    else:
        sys.exit("bad mode " + mode)
    for a, x, y in rows:
        ctl("poke", f"{a:x}", (y if which == "new" else x).to_bytes(4, "little").hex())
    print("poked", len(rows), which, "group", g, mode, " ".join(f"{a:x}:{x:#x}->{y:#x}" for a, x, y in rows) if ":" in mode else "")
