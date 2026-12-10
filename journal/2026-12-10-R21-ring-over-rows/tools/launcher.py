#!/usr/bin/env python3
"""R21 launcher: subreaper over vimcord-check, with a unix socket for heap snapshots and pokes."""
import ctypes, os, socket, subprocess, sys, threading, struct, re

WORK = sys.argv[1]
REPO = sys.argv[2]
SOCK = os.path.join(WORK, "ctl.sock")
CUT = 600 << 20
libc = ctypes.CDLL(None, use_errno=True)
libc.prctl(36, 1, 0, 0, 0)  # PR_SET_CHILD_SUBREAPER


def discord_pid():
    for p in os.listdir("/proc"):
        if not p.isdigit():
            continue
        try:
            if open(f"/proc/{p}/comm").read().strip() != "discord-phoenix":
                continue
            if os.stat(f"/proc/{p}").st_uid != os.getuid():
                continue
            q = int(p)
            for _ in range(10):
                q = int(open(f"/proc/{q}/stat").read().rsplit(")", 1)[1].split()[1])
                if q == os.getpid():
                    return int(p)
                if q <= 1:
                    break
        except OSError:
            pass
    return None


def regions(pid):
    out = []
    for line in open(f"/proc/{pid}/maps"):
        parts = line.split(None, 5)
        a, b = [int(x, 16) for x in parts[0].split("-")]
        perms = parts[1]
        name = parts[5].strip() if len(parts) > 5 else ""
        if perms != "rw-p":
            continue
        if name and name != "[heap]":
            continue
        if b - a > CUT:
            continue
        out.append((a, b))
    return out


def snap(name):
    pid = discord_pid()
    if pid is None:
        return "no discord pid"
    fd = os.open(f"/proc/{pid}/mem", os.O_RDONLY)
    idx = []
    path = os.path.join(WORK, name + ".bin")
    n = 0
    with open(path, "wb") as f:
        for a, b in regions(pid):
            try:
                data = os.pread(fd, b - a, a)
            except OSError:
                continue
            if len(data) != b - a:
                continue
            f.write(data)
            idx.append((a, b - a, n))
            n += len(data)
    os.close(fd)
    with open(path + ".idx", "w") as f:
        for a, l, o in idx:
            f.write(f"{a:x} {l} {o}\n")
    return f"ok {len(idx)} regions {n}"


def poke(addr, hexbytes):
    pid = discord_pid()
    fd = os.open(f"/proc/{pid}/mem", os.O_RDWR)
    data = bytes.fromhex(hexbytes)
    old = os.pread(fd, len(data), addr)
    os.pwrite(fd, data, addr)
    os.close(fd)
    return "ok old " + old.hex()


def peek(addr, n):
    pid = discord_pid()
    fd = os.open(f"/proc/{pid}/mem", os.O_RDONLY)
    d = os.pread(fd, n, addr)
    os.close(fd)
    return "ok " + d.hex()


def handle(conn):
    try:
        line = conn.makefile().readline().split()
        if line[0] == "snap":
            r = snap(line[1])
        elif line[0] == "poke":
            r = poke(int(line[1], 16), line[2])
        elif line[0] == "peek":
            r = peek(int(line[1], 16), int(line[2]))
        elif line[0] == "pid":
            r = str(discord_pid())
        else:
            r = "bad"
    except Exception as e:  # noqa
        r = f"err {e!r}"
    conn.sendall((r + "\n").encode())
    conn.close()


def serve():
    if os.path.exists(SOCK):
        os.unlink(SOCK)
    s = socket.socket(socket.AF_UNIX)
    s.bind(SOCK)
    s.listen(4)
    while True:
        c, _ = s.accept()
        handle(c)


threading.Thread(target=serve, daemon=True).start()
env = dict(os.environ, R21_DIR=WORK, VIMCORD_CHECK_AREAS="r21heap", VIMCORD_CHECK_SHOTS=os.path.join(WORK, "shots"))
log = open(os.path.join(WORK, "check.log"), "w")
p = subprocess.run(["sh", "scripts/dev-linux.sh", "vimcord-check"], cwd=REPO, env=env, stdout=log, stderr=subprocess.STDOUT)
log.write(f"\nexit {p.returncode}\n")
log.close()
