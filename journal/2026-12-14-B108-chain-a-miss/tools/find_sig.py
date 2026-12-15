#!/usr/bin/env python3
"""B108: every place the page's signature word sits, in snapshots taken with the ring on different rows.

usage: find_sig.py WORKDIR SNAP [SNAP ...]

For each 8-aligned 0xf09ef138a17def23 in the first snapshot, prints the malloc chunk it sits in (walked back to the
nearest header that looks like one is not tried: it prints the offset from the region start), and the kind and id
words at +0x10 and +0x14 (where the slot sits past the signature on the 0x4070 page) in every snapshot.
"""
import sys

import numpy as np

sys.path.insert(0, __file__.rsplit("/", 1)[0])
from find_page import load, word  # noqa: E402

SIGNATURE = 0xF09EF138A17DEF23


def main():
    work, names = sys.argv[1], sys.argv[2:]
    snaps = [load(work, n) for n in names]
    idx, mm = snaps[0]
    for a, n, o in idx:
        arr = np.frombuffer(mm[o:o + n - n % 8], dtype=np.uint64)
        for i in np.nonzero(arr == np.uint64(SIGNATURE))[0]:
            at = a + 8 * int(i)
            kinds = [word(s, at + 0x10, 4) for s in snaps]
            ids = [word(s, at + 0x14, 4) for s in snaps]
            moved = "CHANGES" if len(set(ids)) > 1 else ""
            print(f"sig at {at:#x} (region {a:#x} +{at - a:#x}) kinds {kinds} ids {[hex(x) for x in ids if x is not None]} {moved}")


main()
