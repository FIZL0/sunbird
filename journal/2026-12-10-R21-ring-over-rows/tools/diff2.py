import numpy as np, sys
W = sys.argv[1]
names = ["p0a", "p0b", "p1a", "p1b", "p2a", "p2b", "p1c", "p1d"]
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
total = sum(b - a for a, b in ranges)
print("ranges", len(ranges), "bytes", total)
CH = 1 << 22
out = []
for a, b in ranges:
    a4 = (a + 3) & ~3
    for c in range(a4, b, CH):
        m = (min(CH, b - c)) & ~3
        v = {n: mm[n][off(n, c): off(n, c) + m].view(np.uint32) for n in names}
        ok = (v["p0a"] == v["p0b"]) & (v["p1a"] == v["p1b"]) & (v["p2a"] == v["p2b"]) & (v["p1c"] == v["p1a"]) & (v["p1d"] == v["p1a"])
        ok &= (v["p0a"] != v["p1a"]) & (v["p1a"] != v["p2a"]) & (v["p0a"] != v["p2a"])
        for i in np.nonzero(ok)[0]:
            out.append((c + 4 * int(i), int(v["p0a"][i]), int(v["p1a"][i]), int(v["p2a"][i])))
print("candidates", len(out))
with open(f"{W}/cands2.txt", "w") as f:
    for ad, x, y, z in out:
        f.write(f"{ad:x} {x} {y} {z}\n")
