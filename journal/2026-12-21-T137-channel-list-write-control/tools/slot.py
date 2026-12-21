#!/usr/bin/env python3
"""T137: the ring slot of Discord 2.0.101652 from outside, by the heap scan ring_slot.rs does, through the /proc
access of R30's launcher.py (ctl.sock). The page found is kept in $R30_DIR/page.

usage: R30_DIR=<work> slot.py read | slot.py write KEY   (KEY as ringed_row gives it: id << 32 | kind)
"""
import os
import socket
import struct
import sys

SIZE, SLOT, SIGN_AT, SIGN = 0x4180, 0x40D4, 0x40C0, 0x988B8DDFB4A22F65
W = os.environ["R30_DIR"]


def ctl(*words):
    s = socket.socket(socket.AF_UNIX)
    s.connect(os.path.join(W, "ctl.sock"))
    s.sendall((" ".join(words) + "\n").encode())
    answer = s.makefile().readline().split()
    if answer[0] == "err":
        sys.exit("ctl: " + " ".join(answer))
    return answer


def peek(at, n):
    return bytes.fromhex(ctl("peek", f"{at:x}", str(n))[1])


def scan(pid):
    for line in open(f"/proc/{pid}/maps"):
        if line.rstrip().endswith("[heap]"):
            lo, hi = (int(x, 16) for x in line.split()[0].split("-"))
    heap = b"".join(peek(at, min(1 << 20, hi - at)) for at in range(lo, hi, 1 << 20))
    pages = []
    for at in range(0, len(heap) - SIZE, 16):
        if heap[at + 9] == SIZE >> 8 and struct.unpack_from("<Q", heap, at + 8)[0] & ~1 == SIZE:
            kind, ident = struct.unpack_from("<II", heap, at + 16 + SLOT - 4)
            if kind <= 0xFFFF and 1 <= ident <= 0xFFFFF:
                pages.append(lo + at + 16)
    print(f"scan: {len(heap) >> 20} MB, {len(pages)} page(s) with a key", file=sys.stderr)
    if len(pages) != 1:
        sys.exit("not one page")
    return pages[0]


pid = ctl("pid")[0]
kept = os.path.join(W, "page")
try:
    owner, page = open(kept).read().split()
    page = int(page, 16) if owner == pid else None
except OSError:
    page = None
if page is None:
    page = scan(pid)
    with open(kept, "w") as f:
        f.write(f"{pid} {page:x}")
if sys.argv[1] == "write":
    ctl("poke", f"{page + SLOT - 4:x}", struct.pack("<Q", int(sys.argv[2])).hex())
header = struct.unpack("<Q", peek(page - 8, 8))[0]
sign = struct.unpack("<Q", peek(page + SIGN_AT, 8))[0]
key = struct.unpack("<Q", peek(page + SLOT - 4, 8))[0]
print(f"{key} kind={key & 0xFFFFFFFF:#x} id={key >> 32:#x} header={header:#x} signed={sign == SIGN}")
