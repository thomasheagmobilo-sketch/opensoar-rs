#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-2.0-or-later
# Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
# Generator für drv_k8_atmo (Druck, Luftdichte, Taupunkt, Temperatur, CuSonde-Folgen).
# Eine Zeile = ein Szenario; Doubles als Hex-Bitmuster. Wertebereiche ohne undefiniertes Verhalten:
# Höhen < 2e9 (int-Umwandlung), keine NaN-Höhe, FindThermalHeight/FindCloudBase/SetForecast nur ohne Ebene 99 (Original liest sonst cslevels[100]).
import random, sys, struct, math
R = random.Random(20261208)
N = int(sys.argv[1]) if len(sys.argv) > 1 else 2000
def hd(x): return struct.pack(">d", x).hex().lstrip("0") or "0"
def hx(n): return "%x" % n
ALT = [0.0, -0.0, -500.0, -1.0, -0.5, 0.5, 100.0, 1000.0, 1500.0, 5000.0, 10999.9, 11000.0, 11000.1, 20000.0, 44330.8, 44330.9, 50000.0, -1000.0, -5000.0, -10000.0, 99.9999, 100.0001, 3000.0, 9999.99]
QNH = [1013.25, 1013.0, 1050.5, 1050.0, 1000.0, 980.0, 1030.0, 950.0, 1100.0, 1.0, 0.0, -1.0, 100.0, 100.5, 1200.0, 1199.99, 99.99, 100.01, 1e-9, 5000.0]
HUM = [0.0, -1.0, 1.0, 10.0, 50.0, 99.0, 100.0, 101.0, 0.5, 33.3, 75.0, 1e-9, 200.0]
KEL = [273.15, 273.16, 0.0, 250.0, 300.0, 288.15, 310.0, 35.85, 100.0, -5.0, 1e4, 235.0, 303.15, 298.15]
def alt():
    r = R.random()
    if r < 0.5: return R.choice(ALT)
    if r < 0.8: return R.uniform(-1000, 12000)
    if r < 0.9: return round(R.uniform(-1000, 12000))
    return R.choice([R.randrange(-20, 130) * 100.0, R.randrange(-20, 130) * 100.0 - 0.001, R.randrange(-20, 130) * 100.0 + 0.001])
def qnh():
    r = R.random()
    if r < 0.4: return R.choice(QNH)
    if r < 0.8: return R.uniform(900, 1100)
    return R.choice(QNH) + R.choice([0.5, -0.5, 0.25, 1e-6])

def press():
    return ["pr:%s:%s:%s" % (hd(qnh()), hd(qnh()), hd(alt()))]
def dens():
    return ["ad:%s" % hd(alt()) for _ in range(R.randrange(1, 4))]
def dew():
    out = []
    for _ in range(R.randrange(1, 4)):
        t = R.choice(KEL) if R.random() < 0.4 else R.uniform(230, 320)
        out.append("dp:%s:%s" % (hd(t), hd(R.choice(HUM) if R.random() < 0.5 else R.uniform(0.1, 100))))
    return out
def temp():
    return ["tp:%s:%s" % (hd(R.choice(KEL) if R.random() < 0.5 else R.uniform(-50, 400)), hd(R.choice([0.0, -0.0, 1.0, -1.0, 2.0, 0.5, 25.0, -273.15, 1e-3, R.uniform(-30, 40)])))]

def cu_profile():
    ops = ["cn"]
    mx = 0
    kind = R.choice(["real", "real", "real", "iso", "inv", "noise"])
    t0 = R.uniform(280, 305); ground = R.choice([0, 0, 50, 200, 500, 1000, R.uniform(0, 1500)])
    h0 = R.uniform(40, 90); lapse = R.choice([0.0065, 0.0075, 0.0098, 0.0, 0.01])
    alt0 = R.choice([0.0, 100.0, 250.0, 700.0, 50.0])
    a = alt0; n = R.randrange(4, 40)
    for _ in range(n):
        r = R.random()
        if r < 0.62:
            a += R.choice([100.0, 100.0, 100.0, 40.0, 60.0, -100.0, -100.0, -60.0, 250.0, 0.0, 150.0]) * R.choice([1, 1, 1, 2])
            a = min(a, 9890.0)
            if a < -300: a = -300.0
            if kind == "real": t = t0 - lapse * a + R.uniform(-0.3, 0.3)
            elif kind == "iso": t = t0
            elif kind == "inv": t = t0 + 0.004 * a
            else: t = R.uniform(250, 310)
            hum = max(1.0, h0 + R.uniform(-5, 5) + 0.01 * a) if R.random() < 0.9 else R.choice(HUM)
            flying = 1 if R.random() < 0.93 else 0; tav = 1 if R.random() < 0.95 else 0; hav = 1 if R.random() < 0.85 else 0
            noalt = 1 if R.random() < 0.05 else 0
            ops.append("cm:%s:%s:%s:%s:%x:%x:%x:%x" % (hd(a), hd(max(a - ground, 0.0) if R.random() < 0.8 else R.uniform(-50, 3000)), hd(t), hd(hum), flying, tav, hav, noalt))
            mx = max(mx, int(max(a, 0.0)) // 100)
        elif r < 0.72 and mx < 99:
            ops.append("cf:%s" % hd(R.choice([298.15, 298.15, 293.15, 303.15, 308.15, 288.15, R.uniform(280, 315)])))
        elif r < 0.8:
            lv = R.randrange(0, 40)
            ops.append("cu:%x:%s:%s:%x:%s" % (lv, hd(R.uniform(260, 305)), hd(R.choice(HUM)), R.randrange(2), hd(R.uniform(-100, 3000))))
        elif r < 0.88:
            ops.append("ct:%x" % R.randrange(0, 40))
        elif r < 0.95:
            ops.append("cb:%x" % R.randrange(0, 40))
        elif r < 0.97:
            ops.append("cr")
        else:
            ops.append("cg:%s" % hd(R.choice([0.0, 100.0, -50.0, R.uniform(0, 2000)])))
    return ops

def cu_pairs():
    # gezielt: zwei benachbarte Ebenen, Wolkenbasis/Thermikhöhe berechnen (Totband 0.001 K, dlevel > 1, > 0)
    ops = ["cn", "cf:%s" % hd(R.choice([298.15, 303.15, 293.15, 308.15]))]
    t = R.uniform(285, 300); st = R.choice([-0.6, -0.8, -0.98, -0.2, 0.0, 0.001, -0.001, 0.5, -1.2, -2.0]); dg = R.choice([2.0, 5.0, 8.0, 3.0, 0.0, 12.0, -1.0])
    gh = R.choice([0.0, 100.0, 300.0])
    ops.append("cg:%s" % hd(gh))
    nl = R.randrange(2, 8)
    for lv in range(nl):
        tt = t + st * lv
        hum_c = R.choice([None, 60.0, 90.0, 99.0, 30.0])
        # Taupunkt aus Feuchte: Feuchte wählen, damit Spreizung klein bleibt
        hum = hum_c if hum_c else R.uniform(30, 99)
        ops.append("cu:%x:%s:%s:%x:%s" % (lv, hd(tt), hd(hum), 0 if hum_c is None else 1, hd(lv * 100.0 - gh)))
        if R.random() < 0.4: ops.append("cu:%x:%s:%s:1:%s" % (lv, hd(tt + R.uniform(-1, 1)), hd(hum + R.uniform(-5, 5) if hum < 90 else 95.0), hd(lv * 100.0 - gh)))
    for lv in range(nl - 1): ops.append(R.choice(["ct", "cb"]) + ":%x" % lv)
    for lv in range(nl - 1): ops.append("ct:%x" % lv); ops.append("cb:%x" % lv)
    ops.append("cf:%s" % hd(R.choice([298.15, 288.15, 310.15, R.uniform(280, 320)])))
    return ops

def cu_edges():
    # Messungs-Randfälle: Ebenengrenzen, Sprünge, Ebene 99/100, negative Höhe
    ops = ["cn"]
    for a in R.choice([[0.0, 100.0, 99.9, 200.0, 0.0, 100.0, 0.0], [-50.0, 50.0, 100.0, 199.999, 200.0, 300.0, 100.0, 99.0],
                       [9700.0, 9800.0, 9900.0, 9999.99, 9899.0, 10000.0, 9900.0], [100.0, 300.0, 500.0, 400.0, 500.0, 600.0], [0.0, 1e9, 0.0, 100.0, 1.9e9, 100.0]]):
        ops.append("cm:%s:%s:%s:%s:1:1:1:0" % (hd(a), hd(R.uniform(0, 2000)), hd(R.uniform(270, 300)), hd(R.choice([40.0, 60.0, 0.0, 99.0]))))
    return ops

fixed = [
    ["pr:%s:%s:%s" % (hd(1013.25), hd(1050.5), hd(-500.0))],
    ["pr:%s:%s:%s" % (hd(1050.5), hd(1013.25), hd(-500.0))],
    ["pr:%s:%s:%s" % (hd(1013.25), hd(1013.25), hd(0.0))],
    ["pr:%s:%s:%s" % (hd(100.0), hd(1200.0), hd(0.0))],
    ["ad:%s" % hd(0.0), "ad:%s" % hd(-500.0), "ad:%s" % hd(11000.0)],
    ["dp:%s:%s" % (hd(293.15), hd(100.0)), "dp:%s:%s" % (hd(293.15), hd(50.0)), "dp:%s:%s" % (hd(293.15), hd(0.0)), "dp:%s:%s" % (hd(293.15), hd(-5.0))],
    ["tp:%s:%s" % (hd(273.15), hd(0.0))],
    ["cn", "cm:%s:%s:%s:%s:1:1:1:0" % (hd(0.0), hd(0.0), hd(293.15), hd(60.0)), "cm:%s:%s:%s:%s:1:1:1:0" % (hd(100.0), hd(100.0), hd(292.5), hd(62.0)),
     "cm:%s:%s:%s:%s:1:1:1:0" % (hd(200.0), hd(200.0), hd(291.9), hd(64.0)), "cm:%s:%s:%s:%s:1:1:1:0" % (hd(300.0), hd(300.0), hd(291.0), hd(67.0)), "cf:%s" % hd(303.15)],
]
GENS = [(press, 10), (dens, 8), (dew, 10), (temp, 6), (cu_profile, 32), (cu_pairs, 22), (cu_edges, 12)]
tot = sum(w for _, w in GENS)
lines = [" ".join(f) for f in fixed]
while len(lines) < N:
    r = R.random() * tot; acc = 0
    for g, w in GENS:
        acc += w
        if r < acc: break
    lines.append(" ".join(g()))
print("\n".join(lines[:N]))
