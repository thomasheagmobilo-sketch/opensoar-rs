#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-2.0-or-later
# Erzeuger k25_console: ConsoleOperationEnvironment (allein und unter Proxy/Sub/NoCancel). Aufruf: gen_k25_console.py N [Saat]
# Zeilenformat siehe drv_k25_console.cpp. Meidet Undefiniertes: Fortschrittsposition nur mit Konsolenbereich >= 1
# (Sub leitet den Bereich nicht weiter), Sub nur mit eigenem Bereich >= 1, nur ASCII 1..127 ohne ':' und Leerraum in Texten.
import random
import sys

n = int(sys.argv[1]) if len(sys.argv) > 1 else 1000
rnd = random.Random(int(sys.argv[2]) if len(sys.argv) > 2 else 25)


def hx(v):
    return format(v & 0xFFFFFFFFFFFFFFFF, "x")


def txt():
    k = rnd.choice([0, 1, 1, 2, 3, 5, 8, 40, 100])
    s = "".join(rnd.choice("abcxyz019-.%@#") for _ in range(k))
    if rnd.random() < 0.1:
        s += rnd.choice(["%s", "%d%%", "100%", "\\n"])
    s = s.replace(" ", "_")
    return s.encode().hex() if s else "-"


def u32():
    return rnd.choice([0, 1, 2, 3, 7, 9, 10, 99, 100, 101, 255, 1000, 9999, 10000, 65535, 65536, 0x2000000, 0x28F5C29, 0x28F5C2A,
                       0x7FFFFFFF, 0x80000000, 0xFFFFFFFE, 0xFFFFFFFF, rnd.randrange(0, 2**32), rnd.randrange(0, 5000)])


def ns():
    return rnd.choice([0, 1, 999999, 1000000, 1000001, 1999999, 2000000, -1, -999999, 3000000000000, rnd.randrange(0, 3000000)])


def layers():
    out = []
    for _ in range(rnd.choice([0, 0, 1, 1, 2, 3])):
        c = rnd.choice("PPSSN")
        if c == "S":
            a = rnd.choice([0, 1, 10, 50, 100, 1000, 0xFFFFFFF0, rnd.randrange(0, 5000)])
            b = rnd.choice([0, 1, 10, 100, 101, 200, 1000, 0xFFFFFFFF, rnd.randrange(0, 5000)])
            out.append("S:%s:%s" % (hx(a), hx(b)))
        else:
            out.append(c)
    return out


def line():
    ls = layers()
    subs = sum(1 for x in ls if x.startswith("S"))
    crange = rnd.choice([1, 2, 3, 7, 8, 100, 101, 1000, 4096, 0xFFFFFFFF, 0x80000000, u32() or 1])
    ops = []
    srange = 0  # Bereich, den die Sub-Schichten bekommen haben (die aeusserste Sub-Schicht zaehlt zuerst)
    have_range = True
    for _ in range(rnd.randrange(1, 12)):
        c = rnd.choice("cthzzeettrppppp")
        if c == "c":
            ops.append("c")
        elif c == "h":
            ops.append("h:" + hx(rnd.randrange(1, 40)))
        elif c == "z":
            ops.append("z:" + hx(ns()))
        elif c == "e":
            ops.append("e:" + txt())
        elif c == "t":
            ops.append("t:" + txt())
        elif c == "r":
            v = u32()
            if subs and v == 0:
                v = 1
            if not subs:
                # ohne Sub erreicht der Bereich die Konsole: 0 waere fuer folgende Positionen undefiniert
                if v == 0:
                    v = 1
            srange = v
            ops.append("r:" + hx(v))
        else:
            if subs and srange == 0:
                srange = rnd.choice([1, 10, 100, 4096])
                ops.append("r:" + hx(srange))
            ops.append("p:" + hx(u32() if rnd.random() < 0.4 else rnd.randrange(0, 120)))
    if subs > 1:
        # mehrere Sub-Schichten: die unteren bekommen nie einen Bereich (Division durch 0): keine Positionen
        ops = [o for o in ops if not o.startswith("p:")]
    return "%s %s %s" % (",".join(ls) if ls else "-", hx(crange), " ".join(ops) if ops else "c")


for _ in range(n):
    print(line())
