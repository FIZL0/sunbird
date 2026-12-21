#!/usr/bin/env python3
"""T69: saves what paths.py needs from the held start: a heap snapshot NAME.bin (R30's ctl.py snap) and the binary's
rw-p data NAME.data, with its load base in NAME.meta.

usage: R30_DIR=<work> save_start.py NAME
"""
import os
import socket
import sys

W, name = os.environ["R30_DIR"], sys.argv[1]


def ctl(*words):
    s = socket.socket(socket.AF_UNIX)
    s.connect(os.path.join(W, "ctl.sock"))
    s.sendall((" ".join(words) + "\n").encode())
    return s.makefile().readline().split()


pid = ctl("pid")[0]
base, data, heap = None, None, None
for line in open(f"/proc/{pid}/maps"):
    p = line.split(None, 5)
    lo, hi = (int(x, 16) for x in p[0].split("-"))
    path = p[5].strip() if len(p) > 5 else ""
    if path == "[heap]":
        heap = lo
    if not path.endswith("/bin/discord-phoenix"):
        continue
    if base is None:
        base = lo
    if p[1] == "rw-p":
        data = (lo, hi)
print("snap", ctl("snap", name))
with open(f"{W}/{name}.data", "wb") as f:
    at = data[0]
    while at < data[1]:
        n = min(0x40000, data[1] - at)
        f.write(bytes.fromhex(ctl("peek", f"{at:x}", str(n))[1]))
        at += n
with open(f"{W}/{name}.meta", "w") as f:
    f.write(f"{base:x} {data[0]:x} {heap:x}\n")
print("base", hex(base), "data", hex(data[0]), "heap", hex(heap))
