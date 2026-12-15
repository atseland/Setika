#!/usr/bin/env python3
"""Virtuelt tastatur for den headless mutter-en i e2e-app/linux/e2e.sh.

Uten et tastatur på setet gir mutter aldri tastaturfokus til et vindu, og da kommer det ingen
focus/blur i appen. Skriptet åpner en RemoteDesktop-økt hos mutter (på økt-bussen den arver),
trykker Shift én gang så tastaturet finnes, og leser så linjer fra en FIFO:

  type <tekst>    ekte tastetrykk for hvert tegn (ASCII)
  key <navn>      Enter, Tab, Escape eller BackSpace

Økta lukkes når skriptet avsluttes (SIGTERM fra e2e.sh).
"""
import signal
import sys

import gi

gi.require_version("Gio", "2.0")
from gi.repository import Gio, GLib  # noqa: E402

NAMES = {"Enter": 0xFF0D, "Tab": 0xFF09, "Escape": 0xFF1B, "BackSpace": 0xFF08}

bus = Gio.bus_get_sync(Gio.BusType.SESSION)
DEST, ROOT = "org.gnome.Mutter.RemoteDesktop", "/org/gnome/Mutter/RemoteDesktop"
path = bus.call_sync(DEST, ROOT, DEST, "CreateSession", None, GLib.VariantType("(o)"), 0, -1).unpack()[0]


def call(method, args=None):
    return bus.call_sync(DEST, path, DEST + ".Session", method, args, None, 0, -1)


def press(sym):
    for down in (True, False):
        call("NotifyKeyboardKeysym", GLib.Variant("(ub)", (sym, down)))


call("Start")
press(0xFFE1)  # Shift: gjør tastaturet kjent for setet
signal.signal(signal.SIGTERM, lambda *_: sys.exit(0))
print("klart", flush=True)

fifo = open(sys.argv[1])
while True:
    line = fifo.readline()
    if not line:  # alle skrivere har lukket; åpne på nytt
        fifo.close()
        fifo = open(sys.argv[1])
        continue
    verb, _, rest = line.rstrip("\n").partition(" ")
    if verb == "type":
        for ch in rest:
            press(ord(ch))
    elif verb == "key" and rest in NAMES:
        press(NAMES[rest])
