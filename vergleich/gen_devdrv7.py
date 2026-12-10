#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-2.0-or-later
# Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
# Generator für drv_devdrv7 (w8d: CaiLNav). Zeilenformat: siehe drv_devdrv7.cpp.
import random, sys
R = random.Random(20261206)
N = int(sys.argv[1]) if len(sys.argv) > 1 else 2000
out = ["reg 0 0 0"]

def g(x):
    x = float(x)
    return repr(float(x)) if x == x and abs(x) != float("inf") else ("nan" if x != x else ("inf" if x > 0 else "-inf"))

def lat():
    return R.choice([R.uniform(-90, 90), R.uniform(-90, 90), R.choice([0.0, -0.0, 90.0, -90.0, 47.5, -33.25, 0.0001, 179.9, 200.0, -200.0, 1234.5678, 5000.0, 100000.0, -100000.0, float("nan"), 0.0083333, 59.99999/60]),
                     round(R.uniform(-90, 90) * 60000) / 60000 + R.choice([0, 0.5/60000, 1.5/60000, -0.5/60000])])
def lon():
    return R.choice([R.uniform(-180, 180), R.uniform(-180, 180), R.choice([0.0, -0.0, 180.0, -180.0, 8.5, -122.4, 359.9999, 720.5, -3000.25, 99999.0, float("nan")]),
                     round(R.uniform(-180, 180) * 60000) / 60000 + R.choice([0, 0.5/60000, -0.5/60000])])
def near(la, lo, d_m):
    import math
    if la != la or lo != lo or abs(la) > 90: return (la, lo)
    return (la + d_m / 111320.0 * R.choice([-1, 1]) * R.random(), lo + d_m / 111320.0 / max(0.05, math.cos(math.radians(la))) * R.choice([-1, 1]) * R.random())
def speed(): return R.choice([R.uniform(0, 80), R.uniform(0, 80), 0.0, 51.4444, 0.514444, 1e5, 1e30, 1e80, -5.0, -0.0, float("nan"), float("inf"), float("-inf"), 9999.9/1.94384449*1.0, 0.0257])
def track(): return R.choice([R.uniform(0, 360), R.uniform(-720, 720), 0.0, 359.95, 0.05, 0.25, 0.75, -90.0, 1e9, float("nan"), float("inf"), 180.0])
def var(): return R.choice([R.uniform(-30, 30), R.uniform(-30, 30), 0.0, -0.0, 3.45, -3.45, 0.05, 1e10, -1e10, 12345.678])
def date():
    return "%d:%d:%d:%d:%d:%d" % (R.choice([2026, 1999, 2000, 0, 65535, 12345, R.randrange(1970, 2100)]), R.choice([1, 12, 6, 0, 13, 255, R.randrange(1, 13)]),
        R.choice([1, 31, 15, 0, 99, 255, R.randrange(1, 29)]), R.choice([0, 23, 12, 24, 99, 255, R.randrange(0, 24)]),
        R.choice([0, 59, 30, 60, 99, 255, R.randrange(0, 60)]), R.choice([0, 59, 30, 61, 99, 255, R.randrange(0, 60)]))
def alt():
    return R.choice([R.uniform(-500, 5000), R.uniform(0, 3000), 0.0, -0.4, -0.6, 99999.0, 123456.0, -123456.0, 1e12, -1e12, 1e30, float("nan"), float("inf"), float("-inf"), 299.5, 0.5, 1.5, 2.5])

def port():
    r = R.random()
    if r < 0.55: return "0"
    if r < 0.75: return "%d" % R.choice([1, 2, 3, 5, 7, 16])
    if r < 0.85: return "%d:%d" % (R.choice([1, 2, 5, 20]), R.choice([100, 250, 400, 600, 999, 1500]))   # Zeitgrenze 1 s
    return "%d:0:%d" % (R.choice([0, 1, 4]), R.randrange(1, 12))   # Schreibfehler beim n-ten Aufruf

def line():
    la, lo = lat(), lon()
    loc = R.random() < 0.85
    dl, dlo = (la, lo)
    k = R.random()
    if k < 0.18: dl, dlo = "inv", "0"
    elif k < 0.35: dl, dlo = near(la, lo, R.choice([100, 500, 999, 1001, 1500]))
    elif k < 0.45: dl, dlo = la, lo
    elif k < 0.55: dl, dlo = lat(), lon()
    else: dl, dlo = near(la, lo, R.choice([5000, 50000, 500000, 3000000])) if la == la and abs(la) <= 90 else (lat(), lon())
    if R.random() < 0.05 and dl != "inv": dl = float("nan")
    dlo = float(dlo)
    tm = R.random() < 0.85
    va = R.random() < 0.6
    a = [int(loc), g(la), g(lo), int(tm), date(), g(speed()), g(track()), int(va), g(var()),
         dl if dl == "inv" else g(dl), g(dlo), g(alt())]
    return "cai %s %d %s %s" % (port(), 0, R.choice(["1000", "0", "5.5"]), " ".join(str(x) for x in a))

for _ in range(N): out.append(line())
# gezielte Fälle: Entfernung nahe 1000 m (Ankunftsflag), identische Punkte, Rundung auf .x5
for d in (999.0, 999.4, 999.8, 999.95, 1000.0, 1000.05, 1000.5):
    out.append("cai 0 0 1000 1 0.0 0.0 1 2026:6:15:12:30:45 10.0 90.0 1 3.0 0.0 %s 100.0" % repr(d / 111319.49079327357))
out.append("cai 0 0 1000 1 47.0 8.0 1 2026:6:15:12:30:45 10.0 90.0 1 3.0 47.0 8.0 100.0")
# w29: Ziel mit unendlicher Laenge gilt als gueltig, Entfernung wird NaN
out.append("cai 0 0 1000 1 47.0 8.0 1 2026:6:15:12:30:45 10.0 90.0 1 3.0 47.0 inf 100.0")
print("\n".join(out))
