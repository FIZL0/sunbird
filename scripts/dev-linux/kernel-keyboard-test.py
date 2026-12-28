#!/usr/bin/env python3
"""Tests kernel-keyboard.py with a real uinput keyboard and no sway: this test
holds the grab in sway's place and reads the keys back. Nothing is typed
while it does not. Needs /dev/uinput and /dev/input, as the check does."""

import fcntl
import os
import signal
import struct
import subprocess
import sys
import tempfile
import time

HERE = os.path.dirname(os.path.abspath(__file__))
TOOL = [sys.executable, f"{HERE}/kernel-keyboard.py"]
EVIOCGRAB = 0x40044590
EVENT = "@llHHi"


def main():
    with tempfile.TemporaryDirectory() as folder:
        sock, ready = f"{folder}/sock", f"{folder}/ready"
        server = subprocess.Popen([*TOOL, "serve", sock, ready])
        try:
            run(server, sock, ready)
        finally:
            server.send_signal(signal.SIGTERM)
            server.wait(10)
    print("kernel-keyboard-test passed")


def run(server, sock, ready):
    end = time.monotonic() + 15
    while not os.path.exists(ready):
        assert server.poll() is None and time.monotonic() < end, "the keyboard did not start"
        time.sleep(0.05)
    with open(ready, encoding="ascii") as file:
        node = file.read().split()[0]
    # Blocking reads would wait for ever for a key that did not come.
    event = os.open(node, os.O_RDONLY | os.O_NONBLOCK)

    def typed(*args):
        done = subprocess.run([*TOOL, "type", sock, *args], capture_output=True, text=True, timeout=10)
        return done.returncode, done.stderr

    def keys():
        out = []
        while True:
            try:
                data = os.read(event, struct.calcsize(EVENT) * 64)
            except BlockingIOError:
                return out
            for _, _, kind, code, value in struct.iter_unpack(EVENT, data):
                if kind == 1:
                    out.append((code, value))

    def same(what, got, want):
        assert got == want, f"{what}: {got}, not {want}"
        print(f"ok: {what}")

    code, why = typed("-k", "j")
    assert code == 1 and "grab" in why, (code, why)
    same("with no grab nothing is typed", keys(), [])

    fcntl.ioctl(event, EVIOCGRAB, 1)
    same("grabbed, it types", typed("-p", "Escape", "-p", "F13", "-d", "40", "-k", "j"), (0, ""))
    same("j is evdev code 36", keys(), [(36, 1), (36, 0)])
    typed("-M", "shift", "-k", "g", "-m", "shift")
    same("Shift+g", keys(), [(42, 1), (34, 1), (34, 0), (42, 0)])
    typed("--", "a?")
    same("text", keys(), [(30, 1), (30, 0), (42, 1), (53, 1), (53, 0), (42, 0)])
    assert typed("-k", "j", "-k", "nokey")[0] == 1
    same("an unknown key: nothing is typed", keys(), [])

    typed("-M", "ctrl", "-P", "k")
    same("keys left down are released", keys(), [(29, 1), (37, 1), (37, 0), (29, 0)])
    try:
        subprocess.run([*TOOL, "type", sock, "-P", "k", "-s", "8000", "-p", "k"], timeout=1)
    except subprocess.TimeoutExpired:
        pass
    time.sleep(0.3)
    same("killed while a key is down: it is released", keys(), [(37, 1), (37, 0)])

    fcntl.ioctl(event, EVIOCGRAB, 0)
    assert typed("-k", "j")[0] == 1
    same("the grab gone: nothing is typed", keys(), [])
    os.close(event)


if __name__ == "__main__":
    main()
