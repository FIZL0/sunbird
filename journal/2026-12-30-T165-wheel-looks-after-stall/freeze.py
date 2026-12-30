"""freeze.py <loops> <out folder name> <area> [seconds between] [seconds frozen]

Run from the repo folder. The check on processors 0 to 3 beside that many busy loops there from the
area's first step on. Every so often Discord's main thread alone is stopped
with ptrace for some seconds, so that it stalls and nothing else is slow. This
process is Discord's ancestor, which is what lets it trace it.
"""
import ctypes, os, re, signal, subprocess, sys, time

loops, name, area = int(sys.argv[1]), sys.argv[2], sys.argv[3]
every = float(sys.argv[4]) if len(sys.argv) > 4 else 60
frozen = float(sys.argv[5]) if len(sys.argv) > 5 else 5
out = os.path.expanduser(f"~/.cache/sunbird/microcord-check.{name}")
os.makedirs(out, exist_ok=True)
open(f"{out}/pid", "w").write(str(os.getpid()))
libc = ctypes.CDLL(None, use_errno=True)
libc.ptrace.argtypes = [ctypes.c_long, ctypes.c_long, ctypes.c_void_p, ctypes.c_void_p]
SEIZE, INTERRUPT, DETACH, WALL = 0x4206, 0x4207, 17, 0x40000000


def ptrace(request, pid):
    if libc.ptrace(request, pid, None, None) != 0:
        raise OSError(ctypes.get_errno(), os.strerror(ctypes.get_errno()))


def freeze(pid):
    ptrace(SEIZE, pid)
    ptrace(INTERRUPT, pid)
    os.waitpid(pid, WALL)
    time.sleep(frozen)
    ptrace(DETACH, pid)


def discord_below(pid):
    lines = subprocess.run(["ps", "-o", "pid=,comm=", "--ppid", str(pid)], capture_output=True, text=True).stdout
    for line in lines.splitlines():
        child, comm = line.split(None, 1)
        if comm == "discord-phoenix":
            return int(child)
        if found := discord_below(child):
            return found


start = time.time()
run = open(f"{out}/run.txt", "wb")
check = subprocess.Popen(
    ["timeout", "3400", "taskset", "-c", os.environ.get("CORES", "0-3"),
     "scripts/dev-linux/check-microcord.sh", area],
    stdout=run, stderr=run, env={**os.environ, "MICROCORD_LAG_MS": "50", "MICROCORD_CHECK_OUT": out})
hogs = []
signal.signal(signal.SIGTERM, lambda *_: check.terminate())
while check.poll() is None and f"\n== {area}".encode() not in open(f"{out}/run.txt", "rb").read():
    time.sleep(1)
discord = discord_below(check.pid)
print("Discord found:", discord is not None)
for _ in range(loops):
    hogs.append(subprocess.Popen(["timeout", "3400", "taskset", "-c", os.environ.get("CORES", "0-3"), "sh", "-c", "while :; do :; done"]))
froze, last = 0, time.time()
while check.poll() is None:
    time.sleep(0.5)
    if discord and time.time() - last > every:
        try:
            freeze(discord)
            froze += 1
        except OSError as error:
            print("not frozen:", error)
        last = time.time()
for hog in hogs:
    hog.terminate()
print(f"exit {check.returncode} after {time.time() - start:.0f} s, frozen {froze} times")
for line in open(f"{out}/run.txt", errors="replace"):
    if re.search(r"FAIL|RESULT|stalled during| looks |wheels left|missed|signal 30|oldest message kept", line):
        print(line.rstrip()[:260])
log = open(f"{out}/discord.log", errors="replace").read()
print("stalls:", sorted(int(ms) for ms in re.findall(r"stall ended len_ms=(\d+)", log)))
