#!/usr/bin/env python3
"""B124: replays ring_slot.rs's heap scan on snapshots: 16-aligned chunks in the [heap] region (given) whose header
masks (& ~1) to SIZE and whose slot (+SLOT, kind word before it) holds a row key. Prints them, and the 8-byte words
from SLOT-0x40 to SLOT+0x20 of each, to find a signature word.

usage: scan_snap.py WORKDIR HEAP_START SIZE SLOT SNAP...
"""
import struct
import sys

import numpy as np

W, HEAP, SIZE, SLOT = sys.argv[1], int(sys.argv[2], 16), int(sys.argv[3], 16), int(sys.argv[4], 16)
for snap in sys.argv[5:]:
    for line in open(f"{W}/{snap}.bin.idx"):
        a, l, o = line.split()
        if int(a, 16) == HEAP:
            l, o = int(l), int(o)
            break
    mm = np.memmap(f"{W}/{snap}.bin", dtype=np.uint8, mode="r")[o:o + l]
    pairs = mm[: l & ~15].view(np.uint64).reshape(-1, 2)
    hits = np.nonzero((pairs[:, 1] & ~np.uint64(1)) == np.uint64(SIZE))[0]
    found = []
    for i in hits:
        page = 16 * int(i) + 16
        if page + SLOT + 4 > l:
            continue
        kind, ident = struct.unpack_from("<II", mm, page + SLOT - 4)
        if kind <= 0xFFFF and 1 <= ident <= 0xFFFFF:
            found.append(page)
    print(f"{snap}: {len(hits)} headers of {SIZE:#x}, {len(found)} with a key")
    for page in found:
        words = struct.unpack_from("<12Q", mm, page + SLOT - 0x40)
        print(f"   page {HEAP + page:#x}: " + " ".join(f"{w:x}" for w in words))
