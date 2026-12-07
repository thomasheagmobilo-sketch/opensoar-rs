#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-2.0-or-later
# Erzeuger k9_operation: Szenarien fuer src/Operation. Aufruf: gen_k9_operation.py N [Saat]
# Zeilenformat siehe drv_k9_operation.cpp. Meidet Undefiniertes: Sub-Fortschritt erst nach Bereich >= 1, hoechstens
# eine Sub-Schicht, wenn Positionen gemeldet werden (die untere Sub bekaeme nie einen Bereich: Division durch 0).
import random
import sys

n = int(sys.argv[1]) if len(sys.argv) > 1 else 1000
rnd = random.Random(int(sys.argv[2]) if len(sys.argv) > 2 else 9)


def hx(v):
    return format(v & 0xFFFFFFFFFFFFFFFF, "x")


def txt():
    k = rnd.choice([0, 1, 1, 2, 3, 5, 8])
    s = "".join(rnd.choice("abcxyz 019-:.") for _ in range(k)).replace(":", ";").replace(" ", "_")
    return s.encode().hex() if s else "-"


def u32():
    return rnd.choice([0, 1, 2, 3, 7, 9, 10, 99, 100, 101, 255, 1000, 65535, 65536, 0x7FFFFFFF, 0x80000000,
                       0xFFFFFFFE, 0xFFFFFFFF, rnd.randrange(0, 2**32), rnd.randrange(0, 5000)])


def ns():
    # Millisekundengrenzen: ::Sleep bekommt abgeschnittene Millisekunden
    return rnd.choice([0, 1, 999999, 1000000, 1000001, 1999999, 2000000, 2999999, -1, -999999,
                       rnd.randrange(0, 3000000), -rnd.randrange(0, 1000000)])


def chain():
    k = rnd.randrange(1, 5)
    out = []
    for i in range(k):
        last = i == k - 1
        c = rnd.choice("SSSCOW" if not last else "SSSCO")
        if c == "S":
            out.append("S" + txt())
        elif c == "C":
            out.append("C" + txt())
            break
        elif c == "O":
            out.append("O")
            break
        else:
            out.append("W")
    if out[-1] == "W":
        out.append("S" + txt())
    return ",".join(out)


def common_ops(m, allow_pos, subs):
    ops = []
    state = {"range": 0}
    for _ in range(rnd.randrange(2, 11)):
        c = rnd.choice("cchzzeextrrpp")
        if c == "c":
            ops.append("c")
        elif c == "h":
            ops.append("h:" + hx(rnd.randrange(1, 40)))
        elif c == "z":
            ops.append("z:" + hx(ns()))
        elif c == "e":
            ops.append("e:" + txt())
        elif c == "x":
            ops.append("x:" + chain())
        elif c == "t":
            ops.append("t:" + txt())
        elif c == "r":
            v = u32()
            if v == 0 and subs:
                v = 1
            state["range"] = v
            ops.append("r:" + hx(v))
        else:
            if subs and state["range"] == 0:
                ops.append("r:" + hx(rnd.choice([1, 10, 100, 4096])))
                state["range"] = 1
            if allow_pos:
                ops.append("p:" + hx(u32() if rnd.random() < 0.4 else rnd.randrange(0, 120)))
    return ops


def line_chain():
    nl = rnd.choice([0, 1, 1, 2, 2, 3, 4])
    layers = []
    for _ in range(nl):
        c = rnd.choice("PPSSN")
        if c == "S":
            a = rnd.choice([0, 1, 10, 50, 100, 1000, 0xFFFFFFF0, rnd.randrange(0, 5000)])
            b = rnd.choice([0, 1, 10, 100, 101, 200, 1000, 0xFFFFFFFF, rnd.randrange(0, 5000)])
            layers.append("S:%s:%s" % (hx(a), hx(b)))
        else:
            layers.append(c)
    subs = sum(1 for x in layers if x.startswith("S"))
    ops = common_ops("ch", subs <= 1, subs > 0)
    if rnd.random() < 0.6:
        ops.insert(rnd.randrange(0, len(ops) + 1), "k:" + rnd.choice("01"))
    if rnd.random() < 0.5:
        ops.insert(rnd.randrange(0, len(ops) + 1), "f")
    return "ch %s %s" % (",".join(layers) if layers else "-", " ".join(ops))


def line_sa():
    kind = rnd.choice("LQMVV")
    ops = common_ops("sa", True, False)
    if kind == "V":
        for _ in range(rnd.randrange(0, 4)):
            ops.insert(rnd.randrange(0, len(ops) + 1), rnd.choice(["u", "d"]))
    return "sa %s %s" % (kind, " ".join(ops))


def line_pl():
    ops = common_ops("pl", True, False)
    out = []
    for o in ops:
        if rnd.random() < 0.3:
            out.append(rnd.choice(["ga", "gb", "gn", "ka:1", "ka:0", "kb:1", "kb:0", "fa", "fb"]))
        out.append(o)
    if rnd.random() < 0.5:
        out.append(rnd.choice(["fa", "fb"]))
    return "pl " + " ".join(out)


for i in range(n):
    r = rnd.random()
    print(line_chain() if r < 0.55 else line_sa() if r < 0.75 else line_pl())
