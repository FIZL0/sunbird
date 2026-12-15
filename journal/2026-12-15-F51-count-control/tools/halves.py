#!/usr/bin/env python3
"""F51: which words of R26's small-word set (WORK/set.txt, from R51's set51.py build) are the upper half of a 64-bit
pointer. For each word at address A, reads the 8-byte word at A-4 (when A % 8 == 4) in the p1a and p2a snapshots and
says whether it is an address inside a snapshot region (heap) or in 0x7f.. (mmap, stack).
  halves.py WORK [GROUP]  -> one line per word of the group (all groups when left out), then the counts."""
import numpy as np, struct, sys

W = sys.argv[1]
grp = int(sys.argv[2]) if len(sys.argv) > 2 else None


def regs(n):
    return [(int(a, 16), int(l), int(o)) for a, l, o in (x.split() for x in open(f"{W}/{n}.bin.idx"))]


R = {n: regs(n) for n in ("p1a", "p2a")}
M = {n: np.memmap(f"{W}/{n}.bin", dtype=np.uint8, mode="r") for n in R}


def u64(n, a):
    for s, l, o in R[n]:
        if s <= a and a + 8 <= s + l:
            return struct.unpack("<Q", bytes(M[n][o + a - s:o + a - s + 8]))[0]


def mapped(n, v):
    return any(s <= v < s + l for s, l, o in R[n])


def kind(n, a):
    if a % 8 != 4:
        return "-"
    v = u64(n, a - 4)
    if v is None:
        return "?"
    if mapped(n, v):
        return "heap-ptr"
    if 0x7f0000000000 <= v < 0x800000000000:
        return "7f-ptr"
    return "-"


rows = [tuple(int(x, 16) if i == 0 else int(x) for i, x in enumerate(line.split())) for line in open(f"{W}/set.txt")]
pick = rows if grp is None else rows[grp * 40:(grp + 1) * 40]
count = {}
for a, x, y in pick:
    k = (kind("p1a", a), kind("p2a", a))
    ptr = "ptr" in k[0] or "ptr" in k[1]
    count[ptr] = count.get(ptr, 0) + 1
    if grp is not None:
        print(f"{a:x} a%8={a % 8} p1={x:#x} p2={y:#x} p1:{k[0]} p2:{k[1]}")
print("pointer upper halves (at p1 or p2):", count.get(True, 0), "other words:", count.get(False, 0))
