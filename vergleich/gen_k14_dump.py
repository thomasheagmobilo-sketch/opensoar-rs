#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-2.0-or-later
# Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
# Generator für drv_k14_dump (DumpPort). Zeilenformat: siehe drv_k14_dump.cpp.
import random, sys
R = random.Random(20261207)
N = int(sys.argv[1]) if len(sys.argv) > 1 else 2000
def data():
    n = R.choice([0, 1, 2, 7, 8, 9, 15, 16, 17, 31, 32, 33, 64, 100])
    k = R.random()
    if k < 0.4: return bytes(R.randrange(256) for _ in range(n))
    if k < 0.8: return bytes(R.randrange(0x20, 0x7f) for _ in range(n))
    return bytes(R.choice([0x1f, 0x20, 0x7e, 0x7f, 0x80, 0xff, 0, 0x25, 0x5c]) for _ in range(n))
def script():
    segs = []
    for _ in range(R.randrange(0, 6)):
        k = R.random()
        if k < 0.12: segs.append("T")
        elif k < 0.2: segs.append("A%d" % R.choice([10, 600]))
        else: segs.append("b" + data().hex())
    return "/".join(segs) if segs else "-"
def cmd():
    k = R.random()
    if k < 0.2: return "w" + data().hex()
    if k < 0.4: return "rd%d" % R.choice([0, 1, 4, 16, 17, 40, 256])
    if k < 0.55: return "wr%d" % R.choice([0, 1, 100, 499, 500, 501, 5000])
    if k < 0.6: return "dr"
    if k < 0.65: return "fl"
    if k < 0.69: return "gb"
    if k < 0.73: return "sb%d" % R.choice([0, 4800, 9600, 115200])
    if k < 0.76: return "sx"
    if k < 0.79: return "st"
    if k < 0.83: return "gs"
    if k < 0.87: return "wc"
    if k < 0.91: return "d0"
    if k < 0.94: return "ef"
    if k < 0.97: return "et%d" % R.choice([0, 3600000, 7200000])
    if k < 0.975: return "ll"
    return "ie"
def port():
    r = R.random()
    if r < 0.6: return "0"
    if r < 0.75: return "%d" % R.choice([1, 2, 5])
    if r < 0.85: return "0:0:%d" % R.randrange(1, 5)
    if r < 0.93: return "0:0:0:0:1:%d" % R.randrange(1, 6)   # Lesefehler beim n-ten Read
    return "0:0:0:%d:%d" % (R.randrange(0, 5), R.randrange(2))
out = []
while len(out) < N:
    cs = [cmd() for _ in range(R.randrange(1, 9))]
    if R.random() < 0.3: cs.insert(R.randrange(len(cs) + 1), R.choice(["d0", "ef", "et0", "et3600000"]))
    out.append("dp %s %s 9600 %s %s" % (port(), R.choice(["0"] * 12 + [str(R.randrange(1, 6))]), script(), " ".join(cs)))
    if R.random() < 0.05:   # Abbruch-Reihe: dieselbe Zeile mit Abbruch nach 1..12 Abfragen
        t = out[-1].split(" ")
        for c in range(1, 13):
            t[2] = str(c); out.append(" ".join(t))
out = out[:N]
# w29: Abbruch waehrend wait_connected (Port bleibt Limbo, Abbruch bei der 1./2. Abfrage)
fix = ["dp 0:0:0:5:1 %d 9600 - wc gs" % c for c in (1, 2)]
out[-len(fix):] = fix
print("\n".join(out))
