#!/usr/bin/env python3
"""R51 helper (R48's set26.py plus write modes): R26's small-word set in a start where chain A names the slot.
  set51.py write WORK new|old IDX only|skip|sub:LO:HI|nos:LO:HI SLOT_HEX: the slot alone, the group without the slot, the
      slot plus the group's other words at positions LO..HI-1, or those words without the slot (positions skip the slot).
  set26.py build WORK SLOT_HEX -> reads the eight snapshots (p0a p0b p1a p1b p2a p2b p1c p1d), keeps R26's candidates
      (stable per position, different at all three, back to the p1 value after Up) whose p0, p1 and p2 values are all
      under 65536, writes WORK/set.txt ("addr p1 p2" per line, address order) and prints the count, whether SLOT is
      in the set and its group (groups of 40, address order).
  set26.py ngroups WORK  -> number of groups of 40
  set26.py write WORK new|old IDX  -> pokes group IDX with the p2 values (new) or the p1 values (old); needs R30_DIR.
  set26.py slotgroup WORK SLOT_HEX -> prints the group of SLOT."""
import numpy as np, os, socket, sys

NAMES = ["p0a", "p0b", "p1a", "p1b", "p2a", "p2b", "p1c", "p1d"]


def ctl(*a):
    s = socket.socket(socket.AF_UNIX)
    s.connect(os.path.join(os.environ["R30_DIR"], "ctl.sock"))
    s.sendall((" ".join(a) + "\n").encode())
    return s.makefile().readline().strip()


def load(W):
    rows = []
    for line in open(f"{W}/set.txt"):
        a, x, y = line.split()
        rows.append((int(a, 16), int(x), int(y)))
    return rows


cmd = sys.argv[1]
if cmd == "build":
    W, SLOT = sys.argv[2], int(sys.argv[3], 16)
    regs = {}
    for n in NAMES:
        regs[n] = sorted((int(a, 16), int(l), int(o)) for a, l, o in (x.split() for x in open(f"{W}/{n}.bin.idx")))
    mm = {n: np.memmap(f"{W}/{n}.bin", dtype=np.uint8, mode="r") for n in NAMES}

    def inter(lists):
        cur = [(a, a + l) for a, l, o in lists[0]]
        for other in lists[1:]:
            oth = [(a, a + l) for a, l, o in other]
            nxt = []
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

    ranges = inter([regs[n] for n in NAMES])
    out, slot_in_r26, slot_small = [], None, None
    CH = 1 << 22
    for a, b in ranges:
        for c in range((a + 3) & ~3, b, CH):
            m = min(CH, b - c) & ~3
            v = {n: mm[n][off(n, c):off(n, c) + m].view(np.uint32) for n in NAMES}
            ok = (v["p0a"] == v["p0b"]) & (v["p1a"] == v["p1b"]) & (v["p2a"] == v["p2b"]) & (v["p1c"] == v["p1a"]) & (v["p1d"] == v["p1a"])
            ok &= (v["p0a"] != v["p1a"]) & (v["p1a"] != v["p2a"]) & (v["p0a"] != v["p2a"])
            small = ok & (v["p0a"] < 65536) & (v["p1a"] < 65536) & (v["p2a"] < 65536)
            if c <= SLOT < c + m:
                i = (SLOT - c) // 4
                slot_in_r26, slot_small = bool(ok[i]), bool(small[i])
            for i in np.nonzero(small)[0]:
                out.append((c + 4 * int(i), int(v["p1a"][i]), int(v["p2a"][i])))
    with open(f"{W}/set.txt", "w") as f:
        for a, x, y in out:
            f.write(f"{a:x} {x} {y}\n")
    idx = [i for i, r in enumerate(out) if r[0] == SLOT]
    print("R26 filter, small words:", len(out), "groups", (len(out) + 39) // 40,
          "slot in R26 filter (any size):", slot_in_r26, "slot in small set:", slot_small,
          "slot group:", (idx[0] // 40) if idx else None)
elif cmd == "ngroups":
    print((len(load(sys.argv[2])) + 39) // 40)
elif cmd == "slotgroup":
    SLOT = int(sys.argv[3], 16)
    rows = load(sys.argv[2])
    idx = [i for i, r in enumerate(rows) if r[0] == SLOT]
    print(idx[0] // 40 if idx else "none")
elif cmd == "write":
    W, which, g = sys.argv[2], sys.argv[3], int(sys.argv[4])
    rows = load(W)[g * 40:(g + 1) * 40]
    if len(sys.argv) > 6 and sys.argv[5] == "only":
        rows = [r for r in rows if r[0] == int(sys.argv[6], 16)]
    if len(sys.argv) > 6 and sys.argv[5].startswith("sub"):
        # sub:LO:HI -> the slot plus the group's other words at positions LO..HI-1 (positions count the group without the slot)
        _, lo, hi = sys.argv[5].split(":")
        others = [r for r in rows if r[0] != int(sys.argv[6], 16)]
        keep = others[int(lo):int(hi)]
        rows = [r for r in rows if r[0] == int(sys.argv[6], 16)] + keep
    if len(sys.argv) > 6 and sys.argv[5].startswith("nos"):
        # nos:LO:HI -> the group's other words at positions LO..HI-1, without the slot
        _, lo, hi = sys.argv[5].split(":")
        rows = [r for r in rows if r[0] != int(sys.argv[6], 16)][int(lo):int(hi)]
    if len(sys.argv) > 6 and sys.argv[5] == "skip":
        rows = [r for r in rows if r[0] != int(sys.argv[6], 16)]
    for a, x, y in rows:
        ctl("poke", f"{a:x}", (y if which == "new" else x).to_bytes(4, "little").hex())
    print("poked", len(rows), which, "group", g)
