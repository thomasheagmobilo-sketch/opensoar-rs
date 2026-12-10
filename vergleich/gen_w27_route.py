#!/usr/bin/env python3
# Eingaben für w27_route (ProtectedRoutePlanner, RoutePlannerGlue, Luftraum-Prädikat). Aufruf: gen_w27_route.py N
# Je Fall eine "neu"-Zeile und danach Operationszeilen; Gleitkommazahlen als 16 Hexziffern, Orte als "lat lon" (Grad).
import math
import random
import struct
import sys

R = random.Random(271)


def h(x):
    return struct.pack(">d", float(x)).hex()


def geo(lat, lon):
    return "%s %s" % (h(lat), h(lon))


def bits():
    p = R.choice([0.0, 0.5, 0.8, 1.0])
    return "".join("1" if R.random() < p else "0" for _ in range(40))


def alt(lo, hi):
    ref = R.choice([1, 1, 1, 0, 2])
    return "%d %s %s %s" % (ref, h(R.uniform(lo, hi)), h(R.uniform(lo, hi) / 30), h(R.uniform(0, 800)))


def punkt():
    return (R.uniform(49.4, 50.6), R.uniform(9.4, 10.6))


def fall():
    terrain = R.random() < 0.85
    nas = R.choice([0, 1, 2, 3, 4, 6, 8])
    zentren = []
    t = ["neu", str(int(terrain)), str(R.randrange(4)), str(nas)]
    for k in range(nas):
        lat, lon = punkt()
        zentren.append((lat, lon))
        if R.random() < 0.6:
            t += ["0", geo(lat, lon), h(R.uniform(2000, 14000))]
        else:
            n = R.randrange(3, 7)
            r = R.uniform(0.03, 0.12)
            ws = [(i + R.uniform(0.2, 0.8)) * 2 * math.pi / n for i in range(n)]
            t += ["1", str(int(R.random() < 0.3)), str(n)]
            t += [geo(lat + r * math.sin(w), lon + 1.5 * r * math.cos(w)) for w in ws]
        t += [str(R.randrange(15)), str(R.randrange(15)), alt(0, 1200), alt(1500, 5000),
              str(R.choice([127, 127, 127, 100, 101, 1, 0]))]
    t += [h(R.uniform(950, 1050)), str(R.choice([100, 101, 127, 1, 2]))]
    warn = int(R.random() < 0.75)
    t += [str(warn), bits()]
    t += polar()
    yield " ".join(t)

    def ziel():
        if zentren and R.random() < 0.7:
            c = R.choice(zentren)
            w = R.uniform(0, 2 * math.pi)
            d = R.uniform(0.08, 0.35)
            return ((c[0] + d * math.sin(w), c[1] + 1.5 * d * math.cos(w)),
                    (c[0] - d * math.sin(w), c[1] - 1.5 * d * math.cos(w)))
        return punkt(), punkt()

    flug = []
    for _ in range(R.randrange(14, 30)):
        op = R.choice(["route"] * 6 + ["reach"] * 4 + ["find"] * 4 + ["accept"] * 3 +
                      ["ack"] * 4 + ["cfg", "polar", "base", "proj", "inter", "reset", "clearreach", "terrain"])
        if op == "route":
            a, b = ziel()
            flug = [a, b]
            yield "route %s %s %s %s %d" % (geo(*a), h(R.uniform(900, 4000)), geo(*b), h(R.uniform(900, 4000)),
                                           R.choice([0, 3000, 5000, 100000]))
        elif op == "reach":
            a = punkt()
            flug = [a]
            yield "reach %s %s %d %d" % (geo(*a), h(R.uniform(300, 3500)), R.choice([0, 3000, 100000]),
                                         int(R.random() < 0.85))
        elif op == "find":
            c = flug[0] if flug else punkt()
            yield "find %s %s" % (geo(c[0] + R.uniform(-0.15, 0.15), c[1] + R.uniform(-0.2, 0.2)),
                                  h(R.uniform(100, 2500)))
        elif op == "accept":
            c = flug[0] if flug else punkt()
            d = R.choice([0.01, 0.1, 0.5, 2.0])
            lat = c[0] + R.uniform(-0.2, 0.2)
            lon = c[1] + R.uniform(-0.2, 0.2)
            yield "accept %s %s %d" % (geo(lat + d, lon - d), geo(lat - d, lon + d), int(R.random() < 0.5))
        elif op == "ack":
            yield "ack %d %d" % (R.randrange(8), int(R.random() < 0.8))
        elif op == "cfg":
            yield "cfg " + bits()
        elif op == "polar":
            yield "polar " + " ".join(polar())
        elif op == "proj":
            yield "proj " + geo(*punkt())
        elif op == "inter":
            a, b = ziel()
            yield "inter %s %s %s %s" % (geo(*a), h(R.uniform(500, 3000)), geo(*b), h(R.uniform(500, 3000)))
        elif op == "terrain":
            yield "terrain %d" % int(R.random() < 0.8)
        else:
            yield op


def polar():
    # mc wind_richtung wind_stärke routenmodus reichweitenmodus steigen decke sicherheitshöhe arbeitsband
    return [h(R.choice([0, 0.5, 1.5, 3])), h(R.uniform(0, 360)), h(R.choice([0, 3, 8, 15])),
            str(R.choice([0, 1, 2, 2, 3, 3])), str(R.choice([0, 1, 2, 2])), str(int(R.random() < 0.7)),
            str(int(R.random() < 0.3)), h(R.choice([0, 100, 300])), str(R.choice([0, 500, 1200]))]


for _ in range(int(sys.argv[1])):
    for zeile in fall():
        print(zeile)
