#!/usr/bin/env python3
"""R81: every (static, entry_next, page_pointer) in chain A's shape that reaches the ring page, per start, and those all
starts share: static -> array chunk of up to 0x1000 bytes -> any entry Y -> *(Y + entry_next) = Z ->
*(Z + page_pointer) = page + 0x10. entry_next is tried over 0x1400..0x1500 and page_pointer over 0..0x3000. Unlike
paths.py it follows every source, so no path of this shape is left out.

usage: chain_a.py WORKDIR SIZE SLOT NAME...   (starts saved by T69's save_start.py)
"""
import struct
import sys

import numpy as np

W, SIZE, SLOT = sys.argv[1], int(sys.argv[2], 16), int(sys.argv[3], 16)


def load(name):
    base, dlo, hlo = (int(x, 16) for x in open(f"{W}/{name}.meta").read().split())
    for line in open(f"{W}/{name}.bin.idx"):
        a, length, off = line.split()
        if int(a, 16) == hlo:
            length, off = int(length), int(off)
            break
    buf = bytes(np.memmap(f"{W}/{name}.bin", dtype=np.uint8, mode="r")[off:off + length])
    words = np.frombuffer(buf[:length & ~7], dtype=np.uint64)
    pages, p = [], 0
    while p + 16 <= length:
        size = struct.unpack_from("<Q", buf, p + 8)[0] & ~7
        if size < 32 or p + size > length:
            break
        if size == SIZE:
            kind, ident = struct.unpack_from("<II", buf, p + 16 + SLOT - 4)
            if kind <= 0xFFFF and 1 <= ident <= 0xFFFFF:
                pages.append(hlo + p + 16)
        p += size
    assert len(pages) == 1, (name, len(pages))

    def u64(addr):
        at = addr - hlo
        return struct.unpack_from("<Q", buf, at)[0] if 0 <= at <= length - 8 else None

    # Where a pointer to page + 0x10 is kept.
    holders = hlo + 8 * np.nonzero(words == pages[0] + 0x10)[0]
    data = np.frombuffer(open(f"{W}/{name}.data", "rb").read(), dtype=np.uint64)
    statics = np.nonzero((data >= hlo) & (data < hlo + length))[0]
    found, seen = set(), {}
    for i in statics:
        array = int(data[i])
        size = u64(array - 8)
        if size is None or not 16 <= (size & ~7) <= 0x1008:
            continue
        root = dlo + 8 * int(i) - base
        for n in range(((size & ~7) - 8) // 8):
            y = u64(array + 8 * n)
            if y is None:
                continue
            if y not in seen:
                tails = []
                for entry_next in range(0x1400, 0x1500, 8):
                    z = u64(y + entry_next)
                    if z is None or not hlo <= z < hlo + length:
                        continue
                    for holder in holders:
                        if 0 <= int(holder) - z < 0x3000:
                            tails.append((entry_next, int(holder) - z))
                seen[y] = tails
            found.update((root, *tail) for tail in seen[y])
    print(f"{name}: {len(holders)} pointers to page+0x10, {len(found)} chains")
    return found


shared = None
for name in sys.argv[4:]:
    found = load(name)
    shared = found if shared is None else shared & found
    print(f"   shared so far: {len(shared)}")
for root, entry_next, page_pointer in sorted(shared):
    print(f"   root {root:#x} entry_next {entry_next} page_pointer {page_pointer}")
