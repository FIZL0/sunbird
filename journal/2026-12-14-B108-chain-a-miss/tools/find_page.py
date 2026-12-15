#!/usr/bin/env python3
"""B108: finds the ring page in heap snapshots without chain A.

usage: find_page.py WORKDIR SNAP [SNAP ...]

A candidate is a 16-aligned malloc chunk user pointer whose header (8 bytes before it) masks to 0x4070 in every
snapshot, and whose slot word (page + 0x3fdc, u32) is a small number that differs between snapshots taken with the
ring on different rows. Prints each candidate with its slot values and kind words.
"""
import struct
import sys

import numpy as np

PAGE_SIZE = 0x4070
SLOT = 0x3FDC


def load(work, snap):
    idx = []
    for line in open(f"{work}/{snap}.bin.idx"):
        a, n, o = line.split()
        idx.append((int(a, 16), int(n), int(o)))
    mm = np.memmap(f"{work}/{snap}.bin", dtype=np.uint8, mode="r")
    return idx, mm


def word(snap, addr, size):
    idx, mm = snap
    for a, n, o in idx:
        if a <= addr and addr + size <= a + n:
            b = bytes(mm[o + addr - a:o + addr - a + size])
            return struct.unpack("<Q" if size == 8 else "<I", b)[0]
    return None


def headers(snap):
    """User pointers of every 16-aligned word pair whose second word masks to PAGE_SIZE."""
    idx, mm = snap
    out = set()
    for a, n, o in idx:
        if a % 16:
            continue
        arr = np.frombuffer(mm[o:o + n - n % 16], dtype=np.uint64).reshape(-1, 2)
        hit = np.nonzero((arr[:, 1] & ~np.uint64(7)) == np.uint64(PAGE_SIZE))[0]
        out.update(a + 16 * int(i) + 16 for i in hit)
    return out


def main():
    work, names = sys.argv[1], sys.argv[2:]
    snaps = [load(work, n) for n in names]
    common = headers(snaps[0])
    print(f"{names[0]}: {len(common)} chunks with header 0x407x")
    for s, n in zip(snaps[1:], names[1:]):
        common &= headers(s)
        print(f"after {n}: {len(common)} in every snapshot")
    for page in sorted(common):
        ids = [word(s, page + SLOT, 4) for s in snaps]
        kinds = [word(s, page + SLOT - 4, 4) for s in snaps]
        if None in ids or len(set(ids)) < 2 or max(ids) >= 1 << 20:
            continue
        hdr = [word(s, page - 8, 8) for s in snaps]
        print(f"page {page:#x} hdr {[hex(h) for h in hdr]} slot ids {[hex(i) for i in ids]} kinds {kinds}")


if __name__ == "__main__":
    main()
