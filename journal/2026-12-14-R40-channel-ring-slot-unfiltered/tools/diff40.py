#!/usr/bin/env python3
"""R40: R26's diff2.py with and without the after-Up filter; says whether SLOT is among the candidates.
Usage: diff40.py WORKDIR SLOT_HEX   (WORKDIR holds p0a p0b p1a p1b p2a p2b p1c p1d .bin and .bin.idx)"""
import numpy as np, sys

W = sys.argv[1]
SLOT = int(sys.argv[2], 16)
names = ["p0a", "p0b", "p1a", "p1b", "p2a", "p2b", "p1c", "p1d"]
regs = {}
for n in names:
    r = []
    for line in open(f"{W}/{n}.bin.idx"):
        a, l, o = line.split()
        r.append((int(a, 16), int(l), int(o)))
    regs[n] = sorted(r)
mm = {n: np.memmap(f"{W}/{n}.bin", dtype=np.uint8, mode="r") for n in names}


def inter(lists):
    cur = [(a, a + l) for a, l, o in lists[0]]
    for other in lists[1:]:
        nxt = []
        oth = [(a, a + l) for a, l, o in other]
        for a, b in cur:
            for c, d in oth:
                lo, hi = max(a, c), min(b, d)
                if lo < hi:
                    nxt.append((lo, hi))
        cur = nxt
    return cur


def off(n, addr):
    for a, l, o in regs[n]:
        if a <= addr < a + l:
            return o + addr - a


ranges = inter([regs[n] for n in names])
print("ranges", len(ranges), "bytes", sum(b - a for a, b in ranges))
print("slot in ranges:", any(a <= SLOT < b for a, b in ranges))
CH = 1 << 22
# Filters: base = stable per position and different at the three positions (R26 without p1c/p1d).
counts = {"R26 (with after-Up)": 0, "no after-Up filter": 0, "no after-Up, a-b stable only at p1": 0}
found = {k: None for k in counts}
vals = None
for a, b in ranges:
    a4 = (a + 3) & ~3
    for c in range(a4, b, CH):
        m = (min(CH, b - c)) & ~3
        v = {n: mm[n][off(n, c): off(n, c) + m].view(np.uint32) for n in names}
        stable = (v["p0a"] == v["p0b"]) & (v["p1a"] == v["p1b"]) & (v["p2a"] == v["p2b"])
        diff = (v["p0a"] != v["p1a"]) & (v["p1a"] != v["p2a"]) & (v["p0a"] != v["p2a"])
        base = stable & diff
        after = (v["p1c"] == v["p1a"]) & (v["p1d"] == v["p1a"])
        sets = {"R26 (with after-Up)": base & after, "no after-Up filter": base,
                "no after-Up, a-b stable only at p1": (v["p1a"] == v["p1b"]) & diff}
        for k, ok in sets.items():
            counts[k] += int(ok.sum())
            if c <= SLOT < c + m:
                i = (SLOT - c) // 4
                found[k] = bool(ok[i])
        if c <= SLOT < c + m:
            i = (SLOT - c) // 4
            vals = {n: int(v[n][i]) for n in names}
            # Also: the same set in small row ids (< 65536) for the unfiltered candidates.
for k in counts:
    print(f"{k}: candidates {counts[k]}, slot among them: {found[k]}")
print("slot values:", vals)
