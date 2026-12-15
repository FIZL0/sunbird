#!/usr/bin/env python3
"""R47 helper. Needs R30_DIR (launcher's work dir).
  grp.py pick WORK SLOT_HEX N  -> writes WORK/group.txt: lines "addr old_p1 new_p2" for SLOT + N-1 other small words that
                                  differ between p1.bin and p2.bin (same ranges), seeded pick.
  grp.py write WORK new|old [only_slot SLOT_HEX]  -> pokes the words in group.txt (new = p2 value, old = p1 value)."""
import numpy as np, os, random, socket, sys

def ctl(*a):
    s = socket.socket(socket.AF_UNIX)
    s.connect(os.path.join(os.environ["R30_DIR"], "ctl.sock"))
    s.sendall((" ".join(a) + "\n").encode())
    return s.makefile().readline().strip()

def regs(W, n):
    return sorted((int(a, 16), int(l), int(o)) for a, l, o in (x.split() for x in open(f"{W}/{n}.bin.idx")))

if sys.argv[1] == "pick":
    W, SLOT, N = sys.argv[2], int(sys.argv[3], 16), int(sys.argv[4])
    r1, r2 = regs(W, "p1"), regs(W, "p2")
    m1 = np.memmap(f"{W}/p1.bin", dtype=np.uint8, mode="r")
    m2 = np.memmap(f"{W}/p2.bin", dtype=np.uint8, mode="r")
    d2 = {a: (l, o) for a, l, o in r2}
    cands, slotrow = [], None
    for a, l, o in r1:
        if a not in d2 or d2[a][0] != l:
            continue
        o2 = d2[a][1]
        CH = 1 << 24
        for c in range(0, l, CH):
            m = min(CH, l - c) & ~3
            v1 = m1[o + c:o + c + m].view(np.uint32)
            v2 = m2[o2 + c:o2 + c + m].view(np.uint32)
            ok = np.nonzero((v1 != v2) & (v1 < 65536) & (v2 < 65536))[0]
            for i in ok[:2000]:
                cands.append((a + c + 4 * int(i), int(v1[i]), int(v2[i])))
            if a + c <= SLOT < a + c + m:
                i = (SLOT - a - c) // 4
                slotrow = (SLOT, int(v1[i]), int(v2[i]))
    def at(rr, mm, addr):
        for a, l, o in rr:
            if a <= addr < a + l:
                return int(mm[o + addr - a:o + addr - a + 4].view(np.uint32)[0])
    slotrow = (SLOT, at(r1, m1, SLOT), at(r2, m2, SLOT))
    print("candidates", len(cands), "slot row", slotrow)
    random.seed(47)
    pick = random.sample([c for c in cands if c[0] != SLOT], N - 1)
    rows = [slotrow] + pick
    open(f"{W}/group.txt", "w").write("\n".join(f"{a:x} {x} {y}" for a, x, y in rows) + "\n")
else:
    W, which = sys.argv[2], sys.argv[3]
    only = int(sys.argv[5], 16) if len(sys.argv) > 5 and sys.argv[4] == "only_slot" else None
    skip = int(sys.argv[5], 16) if len(sys.argv) > 5 and sys.argv[4] == "skip_slot" else None
    n = 0
    for line in open(f"{W}/group.txt"):
        a, x, y = line.split()
        ai = int(a, 16)
        if only is not None and ai != only: continue
        if skip is not None and ai == skip: continue
        v = int(y if which == "new" else x)
        ctl("poke", a, v.to_bytes(4, "little").hex())
        n += 1
    print("poked", n, which)
