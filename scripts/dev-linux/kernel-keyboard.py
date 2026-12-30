#!/usr/bin/env python3
"""A kernel keyboard (uinput) for vimcord-check, in place of wtype's virtual one.

   kernel-keyboard.py serve SOCKET READY   makes the keyboard, writes its
                                           device node and its phys string to
                                           the file READY, and types what is
                                           asked for on SOCKET until it is
                                           ended with SIGTERM
   kernel-keyboard.py type SOCKET ARGS...  asks it to type: ARGS are wtype's

Every program on the machine that reads keyboards sees this one too, the
person's desktop first of all. So it types only while another program holds
the device's grab (EVIOCGRAB), which keeps its keys from everyone else:
kernel-keyboard-seat.c takes it for the check's headless sway. That is looked
at before each press, and with no grab nothing is typed and `type` fails.

Of wtype's arguments it knows -k, -P, -p, -M, -m, -s, -d, -- and text, on a US
layout. A key or character it does not know ends `type` before any key is
sent. Releasing a key that is not down does nothing, so check-lib.sh's
WTYPE_US passes. Keys still down when `type` ends, or is killed, are released.
"""

import errno
import fcntl
import json
import os
import select
import signal
import socket
import struct
import sys
import time

NAME = "vimcord-check kernel keyboard"
# How long a key stays down, as a finger holds it (task T156). wtype's is 2 ms.
PRESS_S = 0.07
UDEV_WAIT_S = 10

EV_SYN, EV_KEY = 0, 1
UI_DEV_CREATE = 0x5501
UI_DEV_DESTROY = 0x5502
UI_DEV_SETUP = 0x405C5503
UI_SET_EVBIT = 0x40045564
UI_SET_KEYBIT = 0x40045565
UI_SET_PHYS = 0x4008556C
UI_GET_SYSNAME_64 = 0x8040552C
EVIOCGRAB = 0x40044590
BUS_VIRTUAL = 6

# X keysym names to evdev codes (linux/input-event-codes.h). The keypad's
# digits are left out: they need Num Lock.
KEYS = {
    "Escape": 1, "minus": 12, "equal": 13, "BackSpace": 14, "Tab": 15,
    "bracketleft": 26, "bracketright": 27, "Return": 28, "semicolon": 39,
    "apostrophe": 40, "grave": 41, "backslash": 43, "comma": 51, "period": 52,
    "slash": 53, "space": 57, "F11": 87, "F12": 88, "KP_Enter": 96,
    "Home": 102, "Up": 103, "Prior": 104, "Page_Up": 104, "Left": 105,
    "Right": 106, "End": 107, "Down": 108, "Next": 109, "Page_Down": 109,
    "Insert": 110, "Delete": 111,
}
KEYS.update((key, 2 + i) for i, key in enumerate("1234567890"))
KEYS.update((key, 16 + i) for i, key in enumerate("qwertyuiop"))
KEYS.update((key, 30 + i) for i, key in enumerate("asdfghjkl"))
KEYS.update((key, 44 + i) for i, key in enumerate("zxcvbnm"))
KEYS.update((f"F{i}", 58 + i) for i in range(1, 11))
MODS = {"ctrl": 29, "shift": 42, "alt": 56, "altgr": 100, "logo": 125, "win": 125}

# A character to its code and whether Shift is down for it.
PLAIN = "`1234567890-=qwertyuiop[]\\asdfghjkl;'zxcvbnm,./"
SHIFTED = "~!@#$%^&*()_+QWERTYUIOP{}|ASDFGHJKL:\"ZXCVBNM<>?"
CODES = [41, *range(2, 14), *range(16, 28), 43, *range(30, 41), *range(44, 54)]
CHARS = {" ": (57, False), "\n": (28, False), "\t": (15, False)}
CHARS.update((char, (code, False)) for char, code in zip(PLAIN, CODES, strict=True))
CHARS.update((char, (code, True)) for char, code in zip(SHIFTED, CODES, strict=True))


class Refused(Exception):
    """Nothing (more) was typed, and why."""


class Gone(Exception):
    """The one who asked has gone (killed by its timeout)."""


def actions(args):
    """wtype's arguments as [("down" | "up", code) | ("wait", seconds)]."""
    out = []
    delay = 0.0

    def stroke(code, shift=False):
        if shift:
            out.append(("down", MODS["shift"]))
        out.extend((("down", code), ("wait", PRESS_S), ("up", code)))
        if shift:
            out.append(("up", MODS["shift"]))
        out.append(("wait", delay))

    def text(chars):
        for char in chars:
            if char not in CHARS:
                raise Refused("a character of the text is on no key of a US keyboard")
            stroke(*CHARS[char])

    def look_up(table, name):
        if name not in table:
            raise Refused(f"no key '{name}'")
        return table[name]

    args = list(args)
    while args:
        arg = args.pop(0)
        if arg == "--":
            for rest in args:
                text(rest)
            break
        if arg not in ("-k", "-P", "-p", "-M", "-m", "-s", "-d"):
            if arg.startswith("-"):
                raise Refused(f"no option '{arg}'")
            text(arg)
            continue
        if not args:
            raise Refused(f"'{arg}' needs a value")
        value = args.pop(0)
        if arg in ("-s", "-d"):
            if not value.isdecimal():
                raise Refused(f"'{arg} {value}' is no time")
            if arg == "-d":
                delay = int(value) / 1000
            else:
                out.append(("wait", int(value) / 1000))
        elif arg == "-k":
            stroke(look_up(KEYS, value))
        elif arg == "-P":
            out.append(("down", look_up(KEYS, value)))
        elif arg == "-p":
            # One not known here was never pressed: WTYPE_US's F13 and on.
            if value in KEYS:
                out.append(("up", KEYS[value]))
        else:
            out.append(("down" if arg == "-M" else "up", look_up(MODS, value)))
    return out


class Device:
    """What the keyboard and kernel-touchpad.py's touchpad share. A subclass's
    set_up says which keys it has."""

    def __init__(self, name, bus, udev_kind):
        self.ui = os.open("/dev/uinput", os.O_WRONLY | os.O_CLOEXEC)
        self.phys = f"vimcord-check/{os.getpid()}-{time.time_ns()}"
        fcntl.ioctl(self.ui, UI_SET_EVBIT, EV_KEY)
        self.set_up()
        fcntl.ioctl(self.ui, UI_SET_PHYS, self.phys.encode() + b"\0")
        setup = struct.pack("4H80sI", bus, 0x5342, 1, 1, name.encode(), 0)
        fcntl.ioctl(self.ui, UI_DEV_SETUP, setup)
        fcntl.ioctl(self.ui, UI_DEV_CREATE)
        sysname = fcntl.ioctl(self.ui, UI_GET_SYSNAME_64, bytes(64)).split(b"\0")[0].decode()
        self.node, self.event = self.wait_for_udev(f"/sys/devices/virtual/input/{sysname}", udev_kind)

    @staticmethod
    def wait_for_udev(folder, kind):
        """The device's node, once udev calls it a `kind`: libinput passes
        over a device udev has not looked at yet."""
        end = time.monotonic() + UDEV_WAIT_S
        why = f"udev did not give it {kind}"
        while time.monotonic() < end:
            for event in (e for e in os.listdir(folder) if e.startswith("event")):
                try:
                    with open(f"{folder}/{event}/dev", encoding="ascii") as file:
                        number = file.read().strip()
                    with open(f"/run/udev/data/c{number}", encoding="utf-8") as file:
                        if f"E:{kind}=1" not in file.read().splitlines():
                            continue
                    node = f"/dev/input/{event}"
                    return node, os.open(node, os.O_RDONLY | os.O_NONBLOCK | os.O_CLOEXEC)
                except OSError as error:
                    why = str(error)
            time.sleep(0.05)
        raise Refused(f"the new device is not ready after {UDEV_WAIT_S} s: {why}")

    def grabbed(self):
        """Whether another program holds the grab: only then can this one not
        take it."""
        try:
            fcntl.ioctl(self.event, EVIOCGRAB, 1)
        except OSError as error:
            if error.errno == errno.EBUSY:
                return True
            raise
        fcntl.ioctl(self.event, EVIOCGRAB, 0)
        return False

    def write(self, events):
        """Sends (type, code, value) events as one report."""
        # The kernel stamps the time itself.
        os.write(self.ui, b"".join(struct.pack("@llHHi", 0, 0, *event) for event in [*events, (EV_SYN, 0, 0)]))

    @staticmethod
    def wait(seconds, asker):
        # The asker sends nothing after its one line: it has gone.
        if seconds and select.select([asker], [], [], seconds)[0]:
            raise Gone

    def close(self):
        self.release_all()
        fcntl.ioctl(self.ui, UI_DEV_DESTROY)
        os.close(self.ui)


class Keyboard(Device):
    def __init__(self):
        self.down = []
        super().__init__(NAME, BUS_VIRTUAL, "ID_INPUT_KEYBOARD")

    def set_up(self):
        for code in {*KEYS.values(), *MODS.values()}:
            fcntl.ioctl(self.ui, UI_SET_KEYBIT, code)

    def send(self, code, value):
        self.write([(EV_KEY, code, value)])

    def press(self, code):
        if not self.grabbed():
            raise Refused("nothing holds the keyboard's grab, so its keys would reach the desktop: not typing")
        if code not in self.down:
            self.down.append(code)
            self.send(code, 1)

    def release(self, code):
        if code in self.down:
            self.down.remove(code)
            self.send(code, 0)

    def release_all(self):
        for code in reversed(list(self.down)):
            self.release(code)

    def play(self, todo, asker):
        try:
            for what, value in todo:
                if what == "down":
                    self.press(value)
                elif what == "up":
                    self.release(value)
                else:
                    self.wait(value, asker)
        finally:
            self.release_all()


def serve(path, ready, device, parse):
    def end(*_):
        sys.exit(0)

    signal.signal(signal.SIGTERM, end)
    signal.signal(signal.SIGINT, end)
    made = device()
    try:
        server = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
        old = os.umask(0o177)
        server.bind(path)
        os.umask(old)
        server.listen()
        with open(f"{ready}.part", "w", encoding="ascii") as file:
            file.write(f"{made.node} {made.phys}\n")
        os.rename(f"{ready}.part", ready)
        while True:
            asker, _ = server.accept()
            with asker:
                try:
                    with asker.makefile("r", encoding="utf-8") as lines:
                        made.play(parse(json.loads(lines.readline() or "[]")), asker)
                    answer = "ok"
                except Refused as error:
                    answer = str(error)
                except (Gone, ConnectionError):
                    continue
                try:
                    asker.sendall(answer.encode() + b"\n")
                except OSError:
                    pass
    finally:
        made.close()


def ask(path, args):
    with socket.socket(socket.AF_UNIX, socket.SOCK_STREAM) as server:
        server.connect(path)
        server.sendall(json.dumps(args).encode() + b"\n")
        with server.makefile("r", encoding="utf-8") as lines:
            answer = lines.readline().strip()
    if answer != "ok":
        raise Refused(answer or "the device ended")


def main(device, parse, verb, usage):
    command, args = (sys.argv[1:2] or [""])[0], sys.argv[2:]
    try:
        if command == "serve" and len(args) == 2:
            serve(*args, device, parse)
        elif command == verb and args:
            ask(args[0], args[1:])
        else:
            print(usage, file=sys.stderr)
            sys.exit(2)
    except (Refused, OSError) as error:
        print(f"{os.path.basename(sys.argv[0])}: {error}", file=sys.stderr)
        sys.exit(1)


if __name__ == "__main__":
    main(Keyboard, actions, "type", __doc__)
