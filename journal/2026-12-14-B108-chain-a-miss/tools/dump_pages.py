#!/usr/bin/env python3
"""B108: prints the words around the slot of every 0x407x chunk in one snapshot, and the region each sits in.

usage: dump_pages.py WORKDIR SNAP
"""
import struct
import sys

sys.path.insert(0, __file__.rsplit("/", 1)[0])
from find_page import SLOT, headers, load  # noqa: E402


def main():
    work, name = sys.argv[1], sys.argv[2]
    snap = load(work, name)
    idx, mm = snap
    for page in sorted(headers(snap)):
        for a, n, o in idx:
            if a <= page < a + n:
                off = o + page - a
                region = f"region {a:#x} (+{page - a:#x}, size {n:#x})"
                break
        hdr = struct.unpack("<Q", bytes(mm[off - 8:off]))[0]
        print(f"page {page:#x} hdr {hdr:#x} {region}")
        lo = SLOT - 0x40
        words = struct.unpack("<32I", bytes(mm[off + lo:off + lo + 0x80]))
        for row in range(4):
            cells = " ".join(f"{w:08x}" for w in words[row * 8:row * 8 + 8])
            print(f"   +{lo + row * 0x20:#06x}: {cells}")
        head = struct.unpack("<8Q", bytes(mm[off:off + 0x40]))
        print("   start:", " ".join(f"{w:x}" for w in head))


main()
