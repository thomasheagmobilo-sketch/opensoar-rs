#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-2.0-or-later
# Erzeuger k18_monitor (verschaerft gegenueber k9: Saat 18, Zeitspruenge bis i64-Rand, Flugposition exakt = Wendepunkt): Szenarien fuer src/Monitor. Aufruf: gen_k18_monitor.py N [Saat]
# Zeilenformat siehe drv_k9_monitor.cpp. Grenzfaelle: 30-s-Sperre exakt (+-1 ns), 500-ms-/25-ms-Begrenzer exakt,
# Validity nahe u32-Maximum, Abstand zum Wegpunkt um den MAT-Radius, langer Luftraumname (>255), alle Zustandskombinationen.
import math
import random
import struct
import sys

n = int(sys.argv[1]) if len(sys.argv) > 1 else 1000
rnd = random.Random(int(sys.argv[2]) if len(sys.argv) > 2 else 18)


def d(x):
    return format(struct.unpack("<Q", struct.pack("<d", x))[0], "x")


def hx(s):
    return s.encode().hex() if s else "-"


def name():
    k = rnd.choice([0, 1, 3, 5, 8, 20, 260, 300])
    return hx("".join(rnd.choice("ABCabc xyz019-.%") for _ in range(k)))


def u32():
    return rnd.choice([0, 1, 2, 3, 63, 64, 65, 1000, 0x7FFFFFFF, 0x80000000, 0xFFFFFFFE, 0xFFFFFFFF, rnd.randrange(0, 2**32)])


LON, LAT = 0.2, 0.9
R = 1609.344 / 6371000.0  # Radius in Radiant (ungefaehr; Grenze wird ueberschritten und unterschritten)
STEPS = [0, 1, 24999999, 25000000, 25000001, 499999999, 500000000, 500000001, 524999999, 525000000, 525000001,
         29999999999, 30000000000, 30000000001, 59999999999, 2**62, 2**63 - 1, 29999999999 + 1, 60000000000, 1, 1000000, 10000000, 100000000,
         rnd.randrange(0, 2_000_000_000)]


def offs(scale=1.0):
    return rnd.choice([0.0, R * 0.5, R * 0.99, R * 0.999, R * 1.0, R * 1.001, R * 1.01, R * 2, R * 0.2]) * scale


def scenario():
    ops = []
    nw = rnd.randrange(0, 6)
    wp_pos = []
    for i in range(nw):
        la = LAT + offs() * rnd.choice([-1, 1, 0])
        lo = LON + offs() * rnd.choice([-1, 1, 0])
        wp_pos.append((lo, la))
        ops.append("wpt:%s:%s:%d:%s" % (d(lo), d(la), rnd.choice([0, 1, 1, 1]), name()))
    na = rnd.randrange(0, 4)
    for i in range(na):
        ops.append("asp:%s:%s:%s:%s" % (d(LON), d(LAT), d(rnd.choice([100.0, 1000.0, 5000.0])), name()))
    for k in ("ptr", "mgr", "ed", "dv"):
        if rnd.random() < 0.65 or (k == "ptr" and rnd.random() < 0.5):
            ops.append("v:%s:%d" % (k, rnd.choice([0, 1, 1])))
    ops.append("new")
    task_ids = []
    if nw >= 2 and rnd.random() < 0.75:
        k = rnd.randrange(2, min(nw, 4) + 1)
        task_ids = rnd.sample(range(nw), k)
        ops.append("tk:%s:%d:%d:%s" % (d(rnd.choice([0.0, 20.0, 50.0, 100.0])), rnd.randrange(2), rnd.randrange(0, k + 1) % k,
                                       ",".join(map(str, task_ids))))
    for _ in range(rnd.randrange(6, 40)):
        r = rnd.random()
        if r < 0.40:
            k = rnd.choice(["wc", "mw", "al", "nta", "ai", "tv", "oz", "mat", "tf", "hs", "tt", "fl", "gsa", "gs", "la", "loc",
                            "top", "ptr", "dv", "ed", "mgr"])
            if k in ("wc", "mw", "al"):
                ops.append("v:%s:%s" % (k, u32()))
            elif k in ("gs",):
                ops.append("v:gs:%s" % d(rnd.choice([0.0, 10.0, 19.999, 20.0, 20.001, 30.0, 55.5, -1.0, 1e9])))
            elif k == "ai":
                ops.append("v:ai:%d" % rnd.choice([0, 0, 1, 2, 3, 7]))
            elif k == "tt":
                ops.append("v:tt:%d" % rnd.randrange(4))
            elif k == "loc":
                lo, la = LON, LAT
                if wp_pos and rnd.random() < 0.7:
                    lo, la = rnd.choice(wp_pos)
                lo += offs() * rnd.choice([-1, 1, 0])
                la += offs() * rnd.choice([-1, 1, 0])
                ops.append("v:loc:%s:%s" % (d(lo), d(la)))
            elif k == "top":
                if rnd.random() < 0.2:
                    ops.append("v:top:-")
                else:
                    ops.append("v:top:%d:%d:%d:%s" % (rnd.randrange(0, max(na, 1) + 1), rnd.randrange(5), rnd.choice([0, 1, 1]),
                                                     d(rnd.choice([0.0, 1.0, 59.0, 61.0, 3599.0, 3600.0, 7325.5, 90000.0, 1e7]))))
            else:
                ops.append("v:%s:%d" % (k, rnd.choice([0, 1, 1])))
        elif r < 0.55:
            ops.append("cal")
        elif r < 0.75:
            ops.append("adv:%d" % rnd.choice(STEPS))
        elif r < 0.88:
            ops.append("chk:%d" % rnd.choice([1, 2, 4, 8, 16, 31, 32, 4, 8, 16, 2]))
        elif r < 0.92:
            ops.append("rst")
        else:
            ops.append("clk:%d" % rnd.randrange(3))
    return " ".join(ops)


# gezielte Kurzszenarien (immer dabei): 30-s-Sperre, Begrenzer, Neuanmeldung, MAT
def fixed(i):
    j = i % 16
    s30 = [29999999999, 30000000000, 30000000001][(i // 16) % 3]
    gsv = [19.999, 20.0, 20.001, 30.0][(i // 16) % 4]
    pre = "v:fl:1 v:tv:1 v:ai:0 v:oz:1 v:gsa:1 v:gs:%s new " % d(30.0)
    if j == 0:
        return pre + "chk:4 adv:%d chk:4 adv:%d chk:4" % (s30, s30)
    if j == 1:
        return pre + "cal adv:%d cal adv:%d cal adv:524999999 adv:1" % (rnd.choice([0, 24999999, 25000000, 25000001]), rnd.choice([0, 499999999, 500000000]))
    if j == 2:
        return pre + "v:nta:1 chk:8 v:ai:1 chk:8 clk:1 chk:8 v:nta:0 chk:8 v:nta:1 chk:8 clk:0 chk:8"
    if j == 3:
        return "v:ptr:1 v:mgr:1 v:ed:1 asp:%s:%s:%s:%s new v:top:0:4:1:%s v:al:1 chk:2 clk:0 v:al:2 chk:2 v:top:0:1:1:%s v:al:3 chk:2 clk:2 chk:2 clk:0 chk:2 v:top:0:2:1:%s v:al:4 chk:2 clk:1 chk:2 rst chk:2" % (
            d(LON), d(LAT), d(1000.0), hx("Zone A"), d(0.0), d(125.0), d(61.0))
    if j == 4:
        return "v:ptr:0 v:mgr:1 v:ed:1 new v:al:1 chk:2 v:dv:1 v:al:2 chk:2 v:dv:0 v:ed:0 v:al:3 chk:2"
    if j == 5:
        return "v:wc:0 v:mw:0 new chk:1 v:wc:5 v:mw:5 chk:1 v:mw:%d chk:1 v:wc:%d v:mw:%d chk:1" % (0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFE)
    if j == 6:
        return ("wpt:%s:%s:1:%s wpt:%s:%s:1:%s wpt:%s:%s:1:%s new tk:%s:0:1:0,1 v:tt:1 v:tv:1 v:mat:1 v:hs:1 v:la:1 v:loc:%s:%s chk:16 clk:0 chk:16 v:loc:%s:%s chk:16 clk:1 chk:16" %
                (d(LON), d(LAT), hx("Start"), d(LON + R * 0.5), d(LAT), hx("Mitte"), d(LON + R * 3), d(LAT), hx("Ziel"),
                 d(0.0), d(LON + R * 0.5), d(LAT), d(LON + R * 1.0), d(LAT)))
    if j == 7:
        return ("wpt:%s:%s:1:%s wpt:%s:%s:0:%s new tk:%s:0:1:0,1 v:tt:1 v:tv:1 v:mat:1 v:hs:1 v:la:1 v:loc:%s:%s chk:16 v:la:0 chk:16 v:oz:1 chk:16 v:oz:0 v:tf:1 chk:16" %
                (d(LON), d(LAT), hx("A"), d(LON + R * 0.1), d(LAT), hx("B"), d(0.0), d(LON + R * 0.1), d(LAT)))
    if j == 8:
        return pre + "chk:4 v:gs:%s chk:4 v:oz:0 chk:4 v:oz:1 chk:4 v:gsa:0 chk:4" % d(10.0)
    if j == 9:
        return ("wpt:%s:%s:1:%s new tk:%s:1:0:0,0 chk:16 v:ai:0 v:nta:1 chk:8 cal chk:31 chk:32" % (d(LON), d(LAT), hx("X"), d(50.0)))
    if j == 10:
        return "v:ptr:1 v:mgr:1 v:ed:1 asp:%s:%s:%s:%s asp:%s:%s:%s:%s new v:top:0:4:1:%s v:al:1 chk:2 v:top:1:4:1:%s v:al:2 chk:2 v:top:1:1:1:%s v:al:3 chk:2 clk:2 v:top:1:1:1:%s v:al:4 chk:2" % (
            d(LON), d(LAT), d(1000.0), hx("Z" * 300), d(LON), d(LAT), d(1000.0), hx("Zwei"), d(0.0), d(0.0), d(61.0), d(3600.0))
    if j == 12:
        return ("wpt:%s:%s:1:%s wpt:%s:%s:1:%s new tk:%s:0:0:0,1 v:fl:1 v:tv:1 v:ai:0 v:oz:1 v:gsa:1 v:gs:%s chk:4 adv:%d chk:4 adv:%d chk:4 v:oz:0 chk:4 v:oz:1 chk:4 adv:%d chk:4 v:gsa:0 chk:4 v:gsa:1 v:gs:%s adv:%d chk:4 v:ai:1 chk:4" %
                (d(LON), d(LAT), hx("A"), d(LON + R * 3), d(LAT), hx("B"), d(20.0), d(gsv), s30, s30, s30, d(30.0), 30000000000))
    if j == 13 or j == 14:
        dist = [0.9, 0.99, 1.0, 1.0001, 1.01][(i // 16) % 5]
        return ("wpt:%s:%s:1:%s wpt:%s:%s:1:%s wpt:%s:%s:%d:%s new tk:%s:0:1:0,1 v:tt:1 v:tv:1 v:mat:1 v:hs:1 v:tf:0 v:oz:0 v:la:1 v:loc:%s:%s chk:16 clk:1 chk:16 v:loc:%s:%s chk:16 clk:0 chk:16 v:ai:0 chk:16 v:ai:1 chk:16 v:loc:%s:%s chk:16 chk:16 v:oz:1 chk:16 v:oz:0 chk:16" %
                (d(LON), d(LAT), hx("S"), d(LON + R * 2), d(LAT), hx("F"), d(LON + R * 3), d(LAT + R * 0.2), 1 if j == 13 else 0, hx("Neu"), d(0.0),
                 d(LON + R * 3), d(LAT + R * 0.2 + R * dist), d(LON + R * 3), d(LAT + R * 0.2), d(LON + R * 3 + R * dist), d(LAT + R * 0.2)))
    if j == 15:
        return pre + "v:ptr:1 v:mgr:1 v:ed:1 asp:%s:%s:%s:%s new v:top:0:4:1:%s v:al:1 chk:2 v:al:1 chk:2 v:top:0:3:0:%s chk:2 v:al:5 chk:2 v:top:-  v:al:6 chk:2 v:al:7 chk:2" % (d(LON), d(LAT), d(500.0), hx("Q"), d(5.0), d(5.0))
    return pre + "cal chk:63 adv:25000000 cal adv:600000000 chk:1 rst cal adv:25000000"


def mat_fall(dist, tpflag):
    return ("wpt:%s:%s:1:%s wpt:%s:%s:1:%s wpt:%s:%s:%d:%s new tk:%s:0:1:0,1 v:tt:1 v:tv:1 v:mat:1 v:hs:1 v:tf:0 v:oz:0 v:la:1 v:loc:%s:%s chk:16 clk:1 chk:16 v:loc:%s:%s chk:16 clk:0 chk:16" %
            (d(LON), d(LAT), hx("S"), d(LON + R * 2), d(LAT), hx("F"), d(LON + R * 3), d(LAT + R * 0.2), tpflag, hx("Neu"), d(0.0),
             d(LON + R * 3), d(LAT + R * 0.2 + R * dist), d(LON + R * 3), d(LAT + R * 0.2)))


# zusaetzliche feste Szenarien (nach den Zufallsfaellen angehaengt, nie entfernt): Index-Rueckgang, ungueltige Geschwindigkeit, MAT-Radius dicht an der Grenze
def extras():
    out = []
    for k in range(3):
        out.append("new v:nta:1 v:ai:%d chk:8 clk:1 chk:8 v:ai:%d chk:8 clk:1 v:ai:%d chk:8 clk:1 v:ai:%d chk:8" % (k + 2, k + 1, k + 3, k + 3))
    for g in (19.999, 20.0, 20.001, 30.0):
        out.append("wpt:%s:%s:1:%s wpt:%s:%s:1:%s new tk:%s:0:0:0,1 v:fl:1 v:tv:1 v:ai:0 v:oz:1 v:gsa:0 v:gs:%s chk:4 adv:30000000000 chk:4 v:gsa:1 chk:4 adv:30000000000 chk:4 v:gsa:0 chk:4" %
                   (d(LON), d(LAT), hx("A"), d(LON + R * 3), d(LAT), hx("B"), d(20.0), d(g)))
    # gemessene Grenze des Suchradius (Abstand == Radius) bei dist = T (Zweiteilung am Original); Werte knapp darum
    T = 0.9709424029430525
    for dist in [0.9995, 0.9997, 0.9999, 0.99999, 1.00001, 1.0001] + [T * f for f in (0.9990, 0.9995, 0.9998, 0.99985, 0.99995, 0.999999999, 1.0, 1.000000001, 1.00005, 1.0001, 1.0002, 1.0005)] + [T * (0.97 + 0.0025 * k) for k in range(25)]:
        for fl in (0, 1):
            out.append(mat_fall(dist, fl))
    # Widget offen, dann weit weg: MAT-Widget wird geschlossen (MatTaskMonitor::Check, else-Zweig); Add, danach Dismiss nach Wiederkehr
    for fl in (0, 1):
        out.append(mat_fall(0.5, fl).split(" clk:1")[0] + " v:loc:%s:%s chk:16 chk:16" % (d(LON + R * 3), d(LAT + R * 9)))
    # k18: Flugposition exakt = Wendepunkt, Zeitspruenge im Startfenster (30-s-Sperre) bis zum i64-Rand
    for st in (0, 1, 29999999999, 30000000000, 30000000001, 2**62, 2**63 - 1):
        out.append("wpt:%s:%s:1:%s wpt:%s:%s:1:%s new tk:%s:0:0:0,1 v:fl:1 v:tv:1 v:ai:0 v:oz:1 v:gsa:1 v:gs:%s v:loc:%s:%s chk:4 adv:%d chk:4 adv:%d chk:4 adv:%d chk:4" %
                   (d(LON), d(LAT), hx("A"), d(LON + R * 3), d(LAT), hx("B"), d(20.0), d(30.0), d(LON), d(LAT), st, st, st))
        out.append(mat_fall(0.0, 1) + " adv:%d chk:16 clk:1 adv:%d cal chk:31" % (st, st))
    return out


lines = []
for i in range(n):
    lines.append(fixed(i) if i < n // 5 else scenario())
lines += extras()
print("\n".join(lines))
