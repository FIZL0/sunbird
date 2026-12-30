#!/usr/bin/env python3
"""A kernel touchpad (uinput) for vimcord-check, beside its kernel keyboard.

   kernel-touchpad.py serve SOCKET READY     as kernel-keyboard.py's
   kernel-touchpad.py swipe SOCKET MM MS...  two fingers go MM millimetres down
                                             the pad (up when negative) in MS
                                             milliseconds and lift, once for
                                             each pair

The check's sway reads it with libinput, as a laptop's: two fingers scroll,
in many small steps with no notches, and the lift ends the scroll. As with the
keyboard, no finger is put down unless another program holds the grab.
"""

import fcntl
import importlib.util
import os
import re
import struct
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
spec = importlib.util.spec_from_file_location("kernel_keyboard", f"{HERE}/kernel-keyboard.py")
kernel = importlib.util.module_from_spec(spec)
spec.loader.exec_module(kernel)

NAME = "vimcord-check kernel touchpad"
WIDTH_MM, HEIGHT_MM = 100, 70
UNITS_PER_MM = 40
# How far from the pad's edge a finger stays: libinput ignores some there.
MARGIN_MM = 8
FINGERS_MM = (40, 60)
# A laptop's touchpad reports about every 8 ms.
STEP_S = 0.008

EV_SYN, EV_KEY, EV_ABS = 0, 1, 3
BTN_LEFT, BTN_TOOL_FINGER, BTN_TOUCH, BTN_TOOL_DOUBLETAP = 0x110, 0x145, 0x14A, 0x14D
ABS_X, ABS_Y = 0, 1
ABS_MT_SLOT, ABS_MT_POSITION_X, ABS_MT_POSITION_Y, ABS_MT_TRACKING_ID = 0x2F, 0x35, 0x36, 0x39
INPUT_PROP_POINTER, INPUT_PROP_BUTTONPAD = 0, 2
UI_SET_PROPBIT = 0x4004556E
UI_ABS_SETUP = 0x401C5504
BUS_I2C = 0x18


def swipes(args):
    """MM MS pairs as [("swipe", (mm, seconds))]."""
    if not args or len(args) % 2 or not all(re.fullmatch(r"-?\d+", arg) for arg in args):
        raise kernel.Refused("a swipe is MM MS, in whole numbers")
    out = []
    for far, long in zip(map(int, args[::2]), map(int, args[1::2]), strict=True):
        if not 0 < abs(far) <= HEIGHT_MM - 2 * MARGIN_MM or long <= 0:
            raise kernel.Refused(f"no swipe of {far} mm in {long} ms on this pad")
        out.append((far, long / 1000))
    return out


class Touchpad(kernel.Device):
    def __init__(self):
        self.touched = False
        self.tracking = 0
        super().__init__(NAME, BUS_I2C, "ID_INPUT_TOUCHPAD")

    def set_up(self):
        for code in (BTN_LEFT, BTN_TOOL_FINGER, BTN_TOUCH, BTN_TOOL_DOUBLETAP):
            fcntl.ioctl(self.ui, kernel.UI_SET_KEYBIT, code)
        # UI_ABS_SETUP sets the axes but not this, without which udev sees no axes.
        fcntl.ioctl(self.ui, kernel.UI_SET_EVBIT, EV_ABS)
        for prop in (INPUT_PROP_POINTER, INPUT_PROP_BUTTONPAD):
            fcntl.ioctl(self.ui, UI_SET_PROPBIT, prop)
        across, down = WIDTH_MM * UNITS_PER_MM, HEIGHT_MM * UNITS_PER_MM
        for code, most, per_mm in (
            (ABS_X, across, UNITS_PER_MM), (ABS_Y, down, UNITS_PER_MM),
            (ABS_MT_POSITION_X, across, UNITS_PER_MM), (ABS_MT_POSITION_Y, down, UNITS_PER_MM),
            (ABS_MT_SLOT, 1, 0), (ABS_MT_TRACKING_ID, 65535, 0),
        ):
            # uinput_abs_setup: the code, then value, min, max, fuzz, flat, resolution.
            fcntl.ioctl(self.ui, UI_ABS_SETUP, struct.pack("Hxx6i", code, 0, 0, most, 0, 0, per_mm))

    def fingers(self, y_mm):
        """Both fingers at y_mm from the top, or lifted with None."""
        events = []
        first = y_mm is not None and not self.touched
        for slot, x_mm in enumerate(FINGERS_MM):
            events.append((EV_ABS, ABS_MT_SLOT, slot))
            if y_mm is None:
                events.append((EV_ABS, ABS_MT_TRACKING_ID, -1))
                continue
            if first:
                self.tracking = (self.tracking + 1) % 65536
                events.append((EV_ABS, ABS_MT_TRACKING_ID, self.tracking))
                events.append((EV_ABS, ABS_MT_POSITION_X, x_mm * UNITS_PER_MM))
            events.append((EV_ABS, ABS_MT_POSITION_Y, round(y_mm * UNITS_PER_MM)))
        if y_mm is not None:
            events.append((EV_ABS, ABS_X, FINGERS_MM[0] * UNITS_PER_MM))
            events.append((EV_ABS, ABS_Y, round(y_mm * UNITS_PER_MM)))
        if first or y_mm is None:
            events.append((EV_KEY, BTN_TOUCH, int(first)))
            events.append((EV_KEY, BTN_TOOL_DOUBLETAP, int(first)))
        self.touched = y_mm is not None
        self.write(events)

    def play(self, todo, asker):
        try:
            for far, long in todo:
                if not self.grabbed():
                    raise kernel.Refused("nothing holds the touchpad's grab, so it would scroll the desktop: not swiping")
                start = MARGIN_MM if far > 0 else HEIGHT_MM - MARGIN_MM
                steps = max(1, round(long / STEP_S))
                for step in range(steps + 1):
                    self.fingers(start + far * step / steps)
                    self.wait(STEP_S, asker)
                self.release_all()
                self.wait(0.1, asker)
        finally:
            self.release_all()

    def release_all(self):
        if self.touched:
            self.fingers(None)


if __name__ == "__main__":
    kernel.main(Touchpad, swipes, "swipe", __doc__)
