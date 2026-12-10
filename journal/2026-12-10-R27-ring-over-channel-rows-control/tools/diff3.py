import numpy as np, sys
# usage: diff3.py WORKDIR PREFIX WORDSIZE(4|8) OUTFILE
W, PFX, WS, OUT = sys.argv[1], sys.argv[2], int(sys.argv[3]), sys.argv[4]
dt = np.uint32 if WS == 4 else np.uint64
names = [PFX + s for s in ["p0a", "p0b", "p1a", "p1b", "p2a", "p2b", "p1c", "p1d"]]
regs = {}
for n in names:
    r = []
    for line in open(f"{W}/{n}.bin.idx"):
        a, l, o = line.split()
        r.append((int(a, 16), int(l), int(o)))
    regs[n] = sorted(r)
mm = {n: np.memmap(f"{W}/{n}.bin", dtype=np.uint8, mode="r") for n in names}


def inter(lists):
    cur = [(a, a + l) for a, l, o in lists[0]]
    for other in lists[1:]:
        nxt = []
        oth = [(a, a + l) for a, l, o in other]
        for a, b in cur:
            for c, d in oth:
                lo, hi = max(a, c), min(b, d)
                if lo < hi:
                    nxt.append((lo, hi))
        cur = nxt
    return cur


def off(n, addr):
    for a, l, o in regs[n]:
        if a <= addr < a + l:
            return o + addr - a


ranges = inter([regs[n] for n in names])
print("ranges", len(ranges), "bytes", sum(b - a for a, b in ranges))
CH = 1 << 22
out = []
for a, b in ranges:
    a4 = (a + WS - 1) & ~(WS - 1)
    for c in range(a4, b, CH):
        m = (min(CH, b - c)) & ~(WS - 1)
        if m <= 0:
            continue
        v = {n: mm[n][off(n, c): off(n, c) + m].view(dt) for n in names}
        p = lambda k: v[PFX + k]
        ok = (p("p0a") == p("p0b")) & (p("p1a") == p("p1b")) & (p("p2a") == p("p2b")) & (p("p1c") == p("p1a")) & (p("p1d") == p("p1a"))
        ok &= (p("p0a") != p("p1a")) & (p("p1a") != p("p2a")) & (p("p0a") != p("p2a"))
        for i in np.nonzero(ok)[0]:
            out.append((c + WS * int(i), int(p("p0a")[i]), int(p("p1a")[i]), int(p("p2a")[i])))
print("candidates", len(out))
with open(OUT, "w") as f:
    for ad, x, y, z in out:
        f.write(f"{ad:x} {x} {y} {z}\n")
