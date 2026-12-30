#!/usr/bin/env python3
"""Tests kernel-touchpad.py with a real uinput touchpad and no sway: this test
holds the grab in sway's place and reads the fingers back. No finger is put
down while it does not. Needs what kernel-keyboard-test.py does."""

import fcntl
import os
import signal
import struct
import subprocess
import sys
import tempfile
import time

TOOL = [sys.executable, f"{os.path.dirname(os.path.abspath(__file__))}/kernel-touchpad.py"]
EVIOCGRAB = 0x40044590
EVENT = "@llHHi"
EV_KEY, EV_ABS = 1, 3
BTN_TOUCH, ABS_Y = 0x14A, 1


def run(server, sock, ready):
    end = time.monotonic() + 15
    while not os.path.exists(ready):
        assert server.poll() is None and time.monotonic() < end, "the touchpad did not start"
        time.sleep(0.05)
    with open(ready, encoding="ascii") as file:
        event = os.open(file.read().split()[0], os.O_RDONLY | os.O_NONBLOCK)

    def swipe(*args):
        done = subprocess.run([*TOOL, "swipe", sock, *args], capture_output=True, text=True, timeout=10)
        seen = []
        while True:
            try:
                data = os.read(event, struct.calcsize(EVENT) * 64)
            except BlockingIOError:
                break
            seen += [(kind, code, value) for _, _, kind, code, value in struct.iter_unpack(EVENT, data)]
        touches = [value for kind, code, value in seen if (kind, code) == (EV_KEY, BTN_TOUCH)]
        downs = [value for kind, code, value in seen if (kind, code) == (EV_ABS, ABS_Y)]
        return done.returncode, done.stderr, touches, downs

    code, why, touches, downs = swipe("-20", "80")
    assert code == 1 and "grab" in why and not touches and not downs, (code, why, touches, downs)
    print("ok: with no grab no finger goes down")

    fcntl.ioctl(event, EVIOCGRAB, 1)
    code, why, touches, downs = swipe("-20", "80")
    assert (code, touches) == (0, [1, 0]), (code, why, touches)
    assert downs == sorted(downs, reverse=True) and downs[0] - downs[-1] == 20 * 40, downs
    print("ok: grabbed, two fingers go 20 mm up and lift")
    assert swipe("-20", "80", "20", "80")[2] == [1, 0, 1, 0]
    print("ok: two swipes")
    code, _, touches, _ = swipe("-90", "80")
    assert code == 1 and not touches
    print("ok: a swipe longer than the pad is refused")


def main():
    with tempfile.TemporaryDirectory() as folder:
        sock, ready = f"{folder}/sock", f"{folder}/ready"
        server = subprocess.Popen([*TOOL, "serve", sock, ready])
        try:
            run(server, sock, ready)
        finally:
            server.send_signal(signal.SIGTERM)
            server.wait(10)
    print("kernel-touchpad-test passed")


if __name__ == "__main__":
    main()
