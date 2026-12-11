# A 40x40 square over the server list (x 16, y TOP), changing colour every
# PERIOD ms: stands in for an animated server icon (T51). A layer-shell
# overlay with no keyboard, so the keys still go to Discord.
import sys
import gi
gi.require_version("Gtk", "3.0")
gi.require_version("GtkLayerShell", "0.1")
from gi.repository import Gtk, GLib, GtkLayerShell

top = int(sys.argv[1]) if len(sys.argv) > 1 else 300
period = int(sys.argv[2]) if len(sys.argv) > 2 else 700
colours = ["#e04040", "#40c060", "#4060e0", "#e0c040"]

win = Gtk.Window()
GtkLayerShell.init_for_window(win)
GtkLayerShell.set_layer(win, GtkLayerShell.Layer.OVERLAY)
GtkLayerShell.set_keyboard_mode(win, GtkLayerShell.KeyboardMode.NONE)
GtkLayerShell.set_anchor(win, GtkLayerShell.Edge.TOP, True)
GtkLayerShell.set_anchor(win, GtkLayerShell.Edge.LEFT, True)
GtkLayerShell.set_margin(win, GtkLayerShell.Edge.TOP, top)
GtkLayerShell.set_margin(win, GtkLayerShell.Edge.LEFT, 16)
GtkLayerShell.set_exclusive_zone(win, -1)
win.set_size_request(40, 40)
area = Gtk.DrawingArea()
win.add(area)
state = {"i": 0}


def draw(_w, cr):
    c = colours[state["i"] % len(colours)]
    r, g, b = (int(c[k:k + 2], 16) / 255 for k in (1, 3, 5))
    cr.set_source_rgb(r, g, b)
    cr.paint()


def tick():
    state["i"] += 1
    area.queue_draw()
    return True


area.connect("draw", draw)
GLib.timeout_add(period, tick)
win.show_all()
Gtk.main()
