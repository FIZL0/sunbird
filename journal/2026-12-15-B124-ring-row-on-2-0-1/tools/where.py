#!/usr/bin/env python3
"""B124: for each address given, the malloc chunk holding it in snapshot SNAP (walking from a guessed first chunk),
the kind word before it, and the u32 words around it.

usage: where.py WORKDIR SNAP ADDR...
"""
import struct
import sys

import numpy as np

W, SNAP = sys.argv[1], sys.argv[2]
idx = []
for line in open(f"{W}/{SNAP}.bin.idx"):
    a, l, o = line.split()
    idx.append((int(a, 16), int(l), int(o)))
mm = np.memmap(f"{W}/{SNAP}.bin", dtype=np.uint8, mode="r")


def walk(buf, l, start):
    p, chunks = start, []
    while p + 16 <= l:
        sz = struct.unpack_from("<Q", buf, p + 8)[0]
        s = sz & ~7
        if s < 32 or p + s > l:
            break
        chunks.append((p, sz))
        p += s
    return chunks, p


for addr in (int(x, 16) for x in sys.argv[3:]):
    reg = [(a, l, o) for a, l, o in idx if a <= addr < a + l]
    if not reg:
        print(f"{addr:#x}: not in the snapshot")
        continue
    a, l, o = reg[0]
    buf = bytes(mm[o:o + l])
    best = max((walk(buf, l, s) for s in (0, 0x20, 0x8c0, 0x8b0, 0x900)), key=lambda w: w[1])
    chunks, end = best
    hit = [(p, sz) for p, sz in chunks if p <= addr - a < p + (sz & ~7)]
    words = struct.unpack_from("<8I", buf, addr - a - 16)
    if hit:
        p, sz = hit[0]
        user = a + p + 16
        print(f"{addr:#x}: region {a:#x} walked to +{end:#x} of {l:#x}; chunk hdr {sz:#x} user {user:#x}, at user+{addr - user:#x}; words -16..+16 {[hex(w) for w in words]}")
    else:
        print(f"{addr:#x}: region {a:#x} walked to +{end:#x} of {l:#x}; no chunk; words {[hex(w) for w in words]}")
