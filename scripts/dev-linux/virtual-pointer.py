#!/usr/bin/env python3
"""A pointer for vimcord-check's headless sway, on zwlr_virtual_pointer_v1.

The headless sway runs with WLR_LIBINPUT_NO_DEVICES=1, so its seat has a
keyboard (wtype's) and no pointer: `swaymsg seat - cursor` moves nothing a
client sees. This client speaks the Wayland wire protocol straight over the
compositor's socket (no library needed), makes a virtual pointer on the
default seat and plays the actions given as arguments:

   move X Y      absolute motion to X, Y on the output (CHECK_W x CHECK_H)
   click         a left press and release
   double        two left clicks 80 ms apart
   wait MS       sleep MS milliseconds
   wheel N       N notches of the wheel down where the pointer is
   wheelup N     N notches of the wheel up

e.g. virtual-pointer.py 1280 800 move 600 500 wait 300 double wait 500

The first two arguments are the output's width and height, the extent the
absolute motion is scaled by. The pointer is destroyed when it ends; sway
keeps the cursor where it was left. Needs WAYLAND_DISPLAY (and
XDG_RUNTIME_DIR when it is no absolute path).
"""

import os
import socket
import struct
import sys
import time

BTN_LEFT = 0x110
DISPLAY_ID = 1
REGISTRY_ID = 2
CALLBACK_ID = 3
MANAGER_ID = 4
POINTER_ID = 5
MANAGER = "zwlr_virtual_pointer_manager_v1"

# zwlr_virtual_pointer_v1 requests.
MOTION_ABSOLUTE = 1
BUTTON = 2
FRAME = 4
AXIS_SOURCE = 5
AXIS_DISCRETE = 7
AXIS_VERTICAL = 0
AXIS_SOURCE_WHEEL = 0
# A wheel notch, as libinput gives it: 15 units of scroll.
NOTCH = 15
DESTROY = 8


def fail(message):
    print(f"virtual-pointer: {message}", file=sys.stderr)
    sys.exit(1)


def string(text):
    data = text.encode() + b"\0"
    pad = (4 - len(data) % 4) % 4
    return struct.pack("<I", len(data)) + data + b"\0" * pad


class Wayland:
    def __init__(self):
        name = os.environ.get("WAYLAND_DISPLAY", "")
        if not name:
            fail("no WAYLAND_DISPLAY")
        if not name.startswith("/"):
            runtime = os.environ.get("XDG_RUNTIME_DIR", "")
            if not runtime:
                fail("no XDG_RUNTIME_DIR")
            name = os.path.join(runtime, name)
        self.sock = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
        self.sock.settimeout(5)
        try:
            self.sock.connect(name)
        except OSError as err:
            fail(f"cannot reach the compositor at {name}: {err}")
        self.buf = b""

    def send(self, obj, opcode, payload=b""):
        size = 8 + len(payload)
        self.sock.sendall(struct.pack("<II", obj, (size << 16) | opcode) + payload)

    def event(self):
        while True:
            if len(self.buf) >= 8:
                obj, word = struct.unpack_from("<II", self.buf)
                size = word >> 16
                if len(self.buf) >= size:
                    body = self.buf[8:size]
                    self.buf = self.buf[size:]
                    return obj, word & 0xFFFF, body
            chunk = self.sock.recv(65536)
            if not chunk:
                fail("the compositor closed the connection")
            self.buf += chunk

    def check_error(self, obj, opcode, body):
        if obj == DISPLAY_ID and opcode == 0:
            _, code, length = struct.unpack_from("<III", body)
            message = body[12 : 12 + length - 1].decode(errors="replace")
            fail(f"protocol error {code}: {message}")

    def roundtrip(self, on_event=None):
        self.send(DISPLAY_ID, 0, struct.pack("<I", CALLBACK_ID))  # wl_display.sync
        while True:
            obj, opcode, body = self.event()
            self.check_error(obj, opcode, body)
            if obj == CALLBACK_ID and opcode == 0:
                return
            if on_event:
                on_event(obj, opcode, body)


def millis():
    return int(time.monotonic() * 1000) & 0xFFFFFFFF


def main(argv):
    if len(argv) < 3:
        fail("usage: virtual-pointer.py WIDTH HEIGHT ACTION...")
    width, height = int(argv[1]), int(argv[2])
    actions = argv[3:]
    takes = {"move": 2, "wait": 1, "click": 0, "double": 0, "wheel": 1, "wheelup": 1}
    i = 0
    while i < len(actions):
        action = actions[i]
        if action not in takes:
            fail(f"unknown action {action}")
        numbers = actions[i + 1 : i + 1 + takes[action]]
        if len(numbers) < takes[action] or not all(n.isdigit() for n in numbers):
            fail(f"{action} needs {takes[action]} number(s)")
        i += 1 + takes[action]

    way = Wayland()
    way.send(DISPLAY_ID, 1, struct.pack("<I", REGISTRY_ID))  # get_registry
    found = {}

    def on_global(obj, opcode, body):
        if obj == REGISTRY_ID and opcode == 0:
            name, length = struct.unpack_from("<II", body)
            interface = body[8 : 8 + length - 1].decode()
            found[interface] = name

    way.roundtrip(on_global)
    if MANAGER not in found:
        fail(f"the compositor has no {MANAGER}")
    # wl_registry.bind(name, new_id as interface + version + id)
    way.send(
        REGISTRY_ID,
        0,
        struct.pack("<I", found[MANAGER]) + string(MANAGER) + struct.pack("<II", 1, MANAGER_ID),
    )
    # create_virtual_pointer(seat: null for the default seat, id)
    way.send(MANAGER_ID, 0, struct.pack("<II", 0, POINTER_ID))
    way.roundtrip()

    def button(state):
        way.send(POINTER_ID, BUTTON, struct.pack("<III", millis(), BTN_LEFT, state))
        way.send(POINTER_ID, FRAME)

    def click():
        button(1)
        time.sleep(0.03)
        button(0)

    i = 0
    while i < len(actions):
        action = actions[i]
        if action == "move":
            x, y = int(actions[i + 1]), int(actions[i + 2])
            way.send(POINTER_ID, MOTION_ABSOLUTE, struct.pack("<IIIII", millis(), x, y, width, height))
            way.send(POINTER_ID, FRAME)
            i += 3
        elif action == "click":
            click()
            i += 1
        elif action == "double":
            click()
            time.sleep(0.08)
            click()
            i += 1
        elif action in ("wheel", "wheelup"):
            sign = 1 if action == "wheel" else -1
            for _ in range(int(actions[i + 1])):
                now = millis()
                way.send(POINTER_ID, AXIS_SOURCE, struct.pack("<I", AXIS_SOURCE_WHEEL))
                # axis_discrete(time, axis, value as 24.8 fixed, discrete)
                way.send(
                    POINTER_ID,
                    AXIS_DISCRETE,
                    struct.pack("<IIii", now, AXIS_VERTICAL, sign * NOTCH * 256, sign),
                )
                way.send(POINTER_ID, FRAME)
                time.sleep(0.05)
            i += 2
        elif action == "wait":
            way.roundtrip()
            time.sleep(int(actions[i + 1]) / 1000)
            i += 2
        else:
            fail(f"unknown action {action}")
    way.send(POINTER_ID, DESTROY)
    way.roundtrip()


if __name__ == "__main__":
    main(sys.argv)
