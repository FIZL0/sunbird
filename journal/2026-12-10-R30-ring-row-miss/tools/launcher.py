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


ROOT = 0x18AE00A8
ENTRY_NEXT = 5248
PAGE_POINTER = 6440
SLOT = 0x3FDC


def image_base(pid):
    for line in open(f"/proc/{pid}/maps"):
        parts = line.split(None, 5)
        if len(parts) > 5 and os.path.basename(parts[5].strip().split(" (deleted)")[0]) == "discord-phoenix" and int(parts[2], 16) == 0:
            return int(parts[0].split("-")[0], 16)
    raise RuntimeError("no image mapping; exe=" + os.readlink(f"/proc/{pid}/exe") + " first=" + open(f"/proc/{pid}/maps").readline().strip())


def chain(sub):
    """Replays chain A (ring_slot.rs find_slot) and says what each array entry led to."""
    import json
    pid = discord_pid()
    fd = os.open(f"/proc/{pid}/mem", os.O_RDONLY)

    def rd(a, n):
        if a < 0x10000 or a + n >= 1 << 47:
            return None
        try:
            d = os.pread(fd, n, a)
        except OSError:
            return None
        return d if len(d) == n else None

    def u64(a):
        d = rd(a, 8)
        return None if d is None else struct.unpack("<Q", d)[0]

    out = {"pid": pid}
    base = image_base(pid)
    out["base"] = hex(base) if base else None
    x0 = u64(base + ROOT)
    out["x0"] = hex(x0) if x0 else None
    ents = []
    pages = set()
    if x0 and x0 >= 0x10000:
        size = u64(x0 - 8)
        out["array_hdr"] = hex(size) if size is not None else None
        ln = ((size or 0) & ~7) - 8
        out["array_len"] = ln
        raw = rd(x0, ln) if 8 <= ln <= 0x1000 else None
        if raw:
            for i in range(ln // 8):
                y = struct.unpack("<Q", raw[i * 8:i * 8 + 8])[0]
                e = {"i": i, "y": hex(y)}
                if y >= 0x10000:
                    z = u64(y + ENTRY_NEXT)
                    e["z"] = hex(z) if z is not None else None
                    if z is not None and z >= 0x10000:
                        pp = u64(z + PAGE_POINTER)
                        e["pp"] = hex(pp) if pp is not None else None
                        if pp is not None and pp - 0x10 >= 0x10000:
                            page = pp - 0x10
                            h = u64(page - 8)
                            e["hdr"] = hex(h) if h is not None else None
                            if h is not None and h & ~7 == 0x4070:
                                pages.add(page)
                                out["hdr"] = hex(h)
                                out["strict"] = h == 0x4071
                                e["hit"] = True
                if "z" in e:
                    ents.append(e)
    out["entries_reaching_z"] = len(ents)
    out["entries"] = [e for e in ents if "pp" in e]
    out["pages"] = [hex(p) for p in sorted(pages)]
    if len(pages) == 1:
        page = next(iter(pages))
        slot = page + SLOT
        out["slot_addr"] = hex(slot)
        d = rd(page + SLOT - 0x40, 0x80)
        if d:
            w = struct.unpack("<32I", d)
            out["slot_value"] = hex(w[16])
            out["words_around"] = [hex(x) for x in w]
    os.close(fd)
    return json.dumps(out)


def handle(conn):
    try:
        line = conn.makefile().readline().split()
        if line[0] == "snap":
            r = snap(line[1])
        elif line[0] == "poke":
            r = poke(int(line[1], 16), line[2])
        elif line[0] == "peek":
            r = peek(int(line[1], 16), int(line[2]))
        elif line[0] == "chain":
            r = chain(line)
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
env = dict(os.environ, R30_DIR=WORK, VIMCORD_CHECK_AREAS=os.environ.get("R30_AREA", "r30ring"), VIMCORD_CHECK_SHOTS=os.path.join(WORK, "shots"))
log = open(os.path.join(WORK, "check.log"), "w")
p = subprocess.run(["sh", "scripts/dev-linux.sh", "vimcord-check"], cwd=REPO, env=env, stdout=log, stderr=subprocess.STDOUT)
log.write(f"\nexit {p.returncode}\n")
log.close()
