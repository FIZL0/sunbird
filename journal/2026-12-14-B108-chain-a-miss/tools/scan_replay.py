#!/usr/bin/env python3
"""B108: replays ring_slot.rs's heap scan (main arena header 0x4070/0x4071, a row key at the slot, the signature only
between several) on the [heap] region of a snapshot.

usage: scan_replay.py WORKDIR SNAP HEAP_START_HEX
"""
import struct
import sys

import numpy as np

sys.path.insert(0, __file__.rsplit("/", 1)[0])
from find_page import SLOT, load  # noqa: E402

SIGNATURE = 0xF09EF138A17DEF23


def main():
    work, name, heap = sys.argv[1], sys.argv[2], int(sys.argv[3], 16)
    idx, mm = load(work, name)
    a, n, o = next(r for r in idx if r[0] == heap)
    arr = np.frombuffer(mm[o:o + n - n % 16], dtype=np.uint64).reshape(-1, 2)
    pages = []
    for i in np.nonzero((arr[:, 1] & ~np.uint64(1)) == np.uint64(0x4070))[0]:
        page = a + 16 * int(i) + 16
        off = o + page - a
        if off + SLOT + 4 > o + n:
            continue
        kind, rid = struct.unpack("<II", bytes(mm[off + SLOT - 4:off + SLOT + 4]))
        sig = struct.unpack("<Q", bytes(mm[off + 0x3FC8:off + 0x3FD0]))[0] == SIGNATURE
        ok = kind <= 0xFFFF and 1 <= rid <= 0xFFFFF
        print(f"0x4070 chunk {page:#x}: kind {kind:#x} id {rid:#x} signed {sig} -> {'candidate' if ok else 'no key'}")
        if ok:
            pages.append((page, sig))
    if len(pages) == 1:
        print(f"scan: page {pages[0][0]:#x}")
    else:
        signed = [p for p, s in pages if s]
        print(f"scan: page {signed[0]:#x}" if len(signed) == 1 else f"scan: {'NoPage' if not pages else 'ManyPages'}")


main()
