#!/usr/bin/env python3
"""T69: every pointer path of up to 4 reads from the binary's data to the ring page, per start, and the paths that all
the starts share. A path is (static, offset, ...) from the load base; a hop may point up to 0x200 past its chunk's
start. '*' stands for the array index of chain A's shape: the first chunk is an array of up to 0x1000 bytes and
the index that leads to the page is free.

usage: paths.py WORKDIR SIZE SLOT NAME...   (starts saved by save_start.py)
"""
import struct
import sys

import numpy as np

W, SIZE, SLOT = sys.argv[1], int(sys.argv[2], 16), int(sys.argv[3], 16)
SKEW = 0x200
FAN = 4000  # the most sources followed per step, so a shared object does not blow the search up


def load(name):
    base, dlo, hlo = (int(x, 16) for x in open(f"{W}/{name}.meta").read().split())
    for line in open(f"{W}/{name}.bin.idx"):
        a, l, o = line.split()
        if int(a, 16) == hlo:
            l, o = int(l), int(o)
            break
    heap = np.array(np.memmap(f"{W}/{name}.bin", dtype=np.uint8, mode="r")[o:o + l])
    buf = heap.tobytes()
    starts, sizes, p = [], [], 0
    while p + 16 <= l:
        s = struct.unpack_from("<Q", buf, p + 8)[0] & ~7
        if s < 32 or p + s > l:
            break
        starts.append(hlo + p + 16)
        sizes.append(s)
        p += s
    starts, sizes = np.array(starts, dtype=np.int64), np.array(sizes, dtype=np.int64)
    pages = []
    for i in np.nonzero(sizes == SIZE)[0]:
        kind, ident = struct.unpack_from("<II", buf, int(starts[i]) - hlo + SLOT - 4)
        sign = struct.unpack_from("<Q", buf, int(starts[i]) - hlo + SLOT - 0x14)[0]
        if kind <= 0xFFFF and 1 <= ident <= 0xFFFFF:
            pages.append(int(starts[i]))
            print(f"{name}: page heap+{int(starts[i]) - hlo:#x} key {kind:#x}/{ident:#x} word at slot-0x14 {sign:#x}")
    print(f"{name}: {len(starts)} chunks, walked {p:#x} of {l:#x}, {int((sizes == SIZE).sum())} of {SIZE:#x}")
    end = hlo + p

    def edges(raw, at):
        v = np.frombuffer(raw[:len(raw) & ~7], dtype=np.int64)
        k = np.nonzero((v >= hlo) & (v < end))[0]
        v = v[k]
        c = np.searchsorted(starts, v, side="right") - 1
        ok = (c >= 0) & (v - starts[np.clip(c, 0, None)] <= SKEW)
        return at + 8 * k[ok], c[ok], v[ok] - starts[c[ok]]

    hs, hd, hk = edges(buf, hlo)
    data = open(f"{W}/{name}.data", "rb").read()
    ds, dd, dk = edges(data, dlo)
    hc = np.searchsorted(starts, hs, side="right") - 1
    order = np.argsort(hd, kind="stable")
    hs, hd, hk, hc = hs[order], hd[order], hk[order], hc[order]
    order = np.argsort(dd, kind="stable")
    ds, dd, dk = ds[order], dd[order], dk[order]
    found = set()

    def into(c):
        a, b = np.searchsorted(hd, [c, c + 1])
        return [(int(hc[i]), int(hs[i] - starts[hc[i]]), int(hk[i])) for i in range(a, min(b, a + FAN))]

    def statics(c):
        a, b = np.searchsorted(dd, [c, c + 1])
        return [(int(ds[i]) - base, int(dk[i])) for i in range(a, b)]

    def back(c, tail, depth, seen):
        """tail: the (skew into this chunk is settled by the caller) offsets from chunk c on."""
        for s, k in statics(c):
            # The pointer lands k past the chunk's start: fold it into the next offset.
            exact = fold(k, tail)
            found.add((s,) + exact)
            if len(tail) >= 2 and sizes[c] <= 0x1000:
                found.add((s, "*") + tail[1:])
        if depth == 0:
            return
        for src, off, k in into(c):
            if src in seen:
                continue
            back(src, (off,) + fold(k, tail), depth - 1, seen | {src})

    def fold(k, tail):
        return (tail[0] - k,) + tail[1:] if tail else (-k,)

    for page in pages:
        c = int(np.searchsorted(starts, page, side="right") - 1)
        back(c, (), 3 if len(pages) == 1 else 2, {c})
    return found


shared = None
for name in sys.argv[4:]:
    f = load(name)
    print(f"{name}: {len(f)} paths")
    shared = f if shared is None else shared & f
    print(f"   shared so far: {len(shared)}")


def show(p):
    return " ".join(x if x == "*" else (f"{x:#x}") for x in p)


for p in sorted(shared, key=lambda p: (len(p), str(p)))[:40]:
    print("  ", show(p))
