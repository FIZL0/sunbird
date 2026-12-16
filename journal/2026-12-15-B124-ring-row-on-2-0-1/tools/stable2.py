#!/usr/bin/env python3
"""B124: u32 words that follow the ring: same in snapshots A (rows given as groups), different between groups,
small and nonzero. Groups are comma-separated snapshot names, separated by spaces.

usage: stable2.py WORKDIR GROUP GROUP [GROUP ...]   e.g. p1c,q1,q1b q2 q0
"""
import sys

import numpy as np

W = sys.argv[1]
groups = [g.split(",") for g in sys.argv[2:]]
names = [n for g in groups for n in g]
idx = {}
for n in names:
    idx[n] = {}
    for line in open(f"{W}/{n}.bin.idx"):
        a, l, o = line.split()
        idx[n][int(a, 16)] = (int(l), int(o))
mms = {n: np.memmap(f"{W}/{n}.bin", dtype=np.uint8, mode="r") for n in names}
for reg in sorted(idx[names[0]]):
    if not all(reg in idx[n] for n in names):
        continue
    m = min(idx[n][reg][0] for n in names) & ~3
    v = {n: mms[n][idx[n][reg][1]:idx[n][reg][1] + m].view(np.uint32) for n in names}
    ok = np.ones(m // 4, dtype=bool)
    for g in groups:
        first = v[g[0]]
        ok &= (first > 0) & (first < 1 << 20)
        for n in g[1:]:
            ok &= v[n] == first
    for i, g in enumerate(groups):
        for h in groups[i + 1:]:
            ok &= v[g[0]] != v[h[0]]
    for i in np.nonzero(ok)[0]:
        vals = " ".join(f"{int(v[g[0]][i]):#x}" for g in groups)
        kinds = " ".join(f"{int(v[g[0]][i - 1]):#x}" for g in groups)
        print(f"{reg + 4 * int(i):#x} (region {reg:#x}): {vals}  words before: {kinds}")
