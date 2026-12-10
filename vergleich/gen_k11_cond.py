#!/usr/bin/env python3
# Erzeugt Eingaben fuer drv_k11_cond. Fall "mon": Schrittformat siehe drv_k11_cond.cpp (ConditionMonitors).
# Fall "luft": WarningComputer + AirspaceEnterMonitor (Format siehe unten, wird in drv_k11_cond.cpp beschrieben).
import random, os, sys, math
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from k1_gen_common import h
rnd = random.Random(int(os.environ.get("SEED", "112")))
N = int(sys.argv[1]) if len(sys.argv) > 1 else 2000
NAN = float("nan")

KINDS = ["wind", "wind_grenz", "endanflug", "endanflug_grenz", "sonne", "sonne_pol", "aat", "terrain", "landable", "alles", "zeitsprung",
         "luecke", "start_stop", "alles"]

def mon_case(r):
    kind = r.choice(KINDS)
    n = r.choice([r.randint(5, 80), r.randint(100, 700), r.randint(700, 1300), r.randint(1, 4)])
    if kind in ("aat", "sonne", "sonne_pol", "alles"): n = max(n, r.randint(40, 400))
    dt = r.choice([1.0, 1.0, 5.0, 10.0, 30.0, 60.0, 0.5, 2.0])
    t = r.choice([0.0, 3600.0, 43200.0, r.uniform(0, 80000), 20000.0])
    clock = t + r.choice([0.0, 5.0])
    wb = r.uniform(0, 360); wn = r.choice([0.0, r.uniform(0, 8), r.uniform(3, 20)])
    alt_diff = r.uniform(-300, 300)
    lat = r.uniform(-60, 70); lon = r.uniform(-170, 170)
    if kind == "sonne_pol": lat = r.choice([89.9, -89.9, 0.0, 66.5, -66.5, 23.4, 80.0, -80.0])
    year = r.choice([2024, 2025, 2026, 2000, 1999, 2030, 0]); month = r.randint(1, 12); day = r.randint(1, 28)
    if kind == "sonne_pol": month = r.choice([6, 12, 3, 9, 1, 7]); year = 2026
    utc = r.choice([0, 60, 120, -300, 330, 720, -720, int(lon / 15 * 60)])
    elapsed = r.choice([0.0, 600.0, 3600.0, 7200.0, 20000.0, r.uniform(0, 30000)])
    trem = r.uniform(0, 7200); aatr = r.uniform(0, 7200)
    bits = 0b11 | (1 << 2) | (1 << 3) | (1 << 4) | (1 << 5) | (1 << 8) | (1 << 9) | (1 << 10) | (1 << 11) | (1 << 7)
    if kind == "alles": bits |= 1 << 13
    validity = 0
    hc = 0.0
    steps = []
    for s in range(n):
        # Zeit
        d = dt
        if kind == "zeitsprung" and r.random() < 0.05: d = r.choice([-1.0, -30.0, -400.0, -0.5, -3600.0])
        if kind == "luecke" and r.random() < 0.05: d = r.choice([300.0, 301.0, 600.0, 3600.0, 1799.0, 1800.0, 1801.0])
        if r.random() < 0.01: d = r.choice([0.0, 299.0, 300.0, 299.5, 1.0])
        t = max(0.0, t + d); clock = max(0.0, clock + d)
        # Wind
        if kind in ("wind", "wind_grenz", "alles", "zeitsprung", "luecke", "start_stop"):
            if kind == "wind_grenz" and r.random() < 0.1:
                wn = r.choice([2.5, 5.0, 5.0001, 7.5, 10.0, 7.4999, 0.0]); wb = (wb + r.choice([45.0, 45.0001, 44.9999, -45.0, 90.0, 180.0])) % 360.0
            elif r.random() < 0.04:
                wn = max(0.0, wn + r.choice([-6.0, -3.0, -2.5, 2.5, 3.0, 6.0, 0.5, r.uniform(-8, 8)]))
                wb = (wb + r.choice([0.0, 45.0, 50.0, -50.0, 120.0, 180.0, r.uniform(-180, 180)])) % 360.0
        else:
            if r.random() < 0.02: wn = r.uniform(0, 15); wb = r.uniform(0, 360)
        # Endanflug
        if kind in ("endanflug", "endanflug_grenz", "alles", "zeitsprung", "luecke", "start_stop"):
            if kind == "endanflug_grenz" and r.random() < 0.2:
                alt_diff = r.choice([-50.0, 50.0, 1.0, -1.0, 0.0, 49.9, -49.9, 51.0, -51.0, 1.01, 0.99, 200.0, -200.0])
            else:
                alt_diff += r.uniform(-15, 15) + r.choice([0.0, 0.0, 0.0, 60.0, -60.0, 150.0, -150.0]) * (r.random() < 0.02)
            if r.random() < 0.02: hc = r.choice([0.0, 0.0, 10.0, 50.0, 0.0])
            if r.random() < 0.01: validity = r.choice([0, 0, 0, 1, 2, 3])
        else:
            if r.random() < 0.05: alt_diff += r.uniform(-30, 30)
            if r.random() < 0.01: validity = r.choice([0, 0, 0, 3])
        if kind in ("aat", "alles"):
            if r.random() < 0.1: trem = r.choice([r.uniform(0, 7200), 100.0, 3600.0]); aatr = r.choice([r.uniform(0, 7200), trem, trem + 0.001, trem - 0.001])
        if kind in ("sonne", "sonne_pol", "alles"):
            if r.random() < 0.05: elapsed = r.choice([0.0, 600.0, 3600.0, 7200.0, 20000.0, r.uniform(0, 30000), 36000.0, 43200.0])
            if r.random() < 0.02: t = r.choice([t, r.uniform(0, 86400), 0.0, 86399.0])
        # Bits
        def flip(bit, p):
            nonlocal bits
            if r.random() < p: bits ^= 1 << bit
        flip(0, 0.03 if kind not in ("start_stop",) else 0.15)
        flip(1, 0.02); flip(2, 0.01); flip(3, 0.01 if kind != "sonne" else 0.04); flip(4, 0.01 if kind != "sonne" else 0.04)
        flip(5, 0.01 if kind != "sonne" else 0.04)
        flip(6, 0.08 if kind in ("terrain", "alles") else 0.01)
        flip(7, 0.02); flip(8, 0.02); flip(9, 0.02); flip(10, 0.02); flip(11, 0.02); flip(12, 0.02)
        flip(13, 0.08 if kind in ("landable", "alles") else 0.01)
        if kind == "start_stop": bits |= 2
        if kind == "aat": bits |= (1 << 7) | (1 << 8) | (1 << 9) | (1 << 10) | (1 << 11) | 1
        if kind in ("sonne", "sonne_pol"): bits |= 0b111011
        if kind in ("terrain", "endanflug") : bits |= 0b11
        if kind == "terrain": bits |= 1
        if kind == "landable": bits |= 1
        steps.append(" ".join([h(-1.0 if r.random() < 0.01 else t), h(clock), str(bits), h(alt_diff), h(elapsed), str(validity), h(hc), h(wb), h(wn), h(lat), h(lon),
                               str(year), str(month), str(day), str(int(t // 3600) % 24), str(int(t // 60) % 60), str(int(t) % 60), str(utc),
                               h(trem), h(aatr)]))
    return "mon %d %s" % (n, " ".join(steps))

def luft_case(r):
    nas = r.choice([1, 1, 2, 3, 4, 6])
    lat0 = r.uniform(-60, 65); lon0 = r.uniform(-170, 170)
    parts = []
    for k in range(nas):
        la = lat0 + r.uniform(-0.05, 0.05); lo = lon0 + r.uniform(-0.07, 0.07)
        rad = r.choice([800.0, 2000.0, 3000.0, 5000.0, 8000.0, r.uniform(500, 9000)])
        if r.random() < 0.5:
            base = (1, r.choice([0.0, 300.0, 800.0, 1500.0]), 0.0)
        else:
            base = (2, 0.0, r.choice([0.0, 15.0, 45.0, 65.0]))
        if r.random() < 0.6:
            top = (1, base[1] + r.choice([500.0, 1500.0, 3000.0]) if base[0] == 1 else r.choice([1500.0, 3000.0]), 0.0)
        else:
            top = (2, 0.0, r.choice([75.0, 100.0, 195.0]))
        cls = r.choice([0, 1, 2, 3, 4, 5, 6, 7, 8, 9])
        days = r.choice([100, 101, 0, 1, 2, 3, 4, 5, 6, 100, 100, 101])
        parts.append("%d %s %s %s %d %s %s %d %s %s %d %d" % (k, h(math.radians(lo)), h(math.radians(la)), h(rad), base[0], h(base[1]), h(base[2]),
                                                          top[0], h(top[1]), h(top[2]), cls, days))
    wt = r.choice([30, 60, 120, 0]); at = r.choice([0, 30, 300, 1, 1, 5, 30]); margin = r.choice([0, 50, 100, 300])
    enable = 0 if r.random() < 0.05 else 1
    mc = r.choice([0.0, 0.5, 1.0, 2.0, 1.5])
    n = r.randint(20, 400)
    t = r.choice([0.0, 1000.0, 40000.0]); clock = t
    la = lat0 + r.uniform(-0.15, 0.15); lo = lon0 + r.uniform(-0.2, 0.2)
    gs = r.choice([0.0, 10.0, 25.0, 40.0, 60.0, r.uniform(0, 70)])
    tr = r.uniform(0, 360)
    alt = r.uniform(0, 3500)
    qnh = r.choice([1013.25, 1013.25, 950.0, 1030.0, r.uniform(900, 1050)])
    bits = 0b10111
    ds = r.randint(0, 6)
    steps = []
    for s_ in range(n):
        d = r.choice([1.0, 1.0, 1.0, 2.0, 5.0, 0.0, 0.5, 20.0, 21.0, 25.0]) if r.random() < 0.3 else 1.0
        if r.random() < 0.01: d = r.choice([-5.0, -30.0, -0.5])
        t = max(0.0, t + d); clock += abs(d)
        # Bewegung
        if r.random() < 0.05: tr = (tr + r.uniform(-60, 60)) % 360.0
        if r.random() < 0.02: gs = r.choice([0.0, 10.0, 25.0, 40.0, 60.0])
        dist = gs * max(d, 0.0)
        la += math.cos(math.radians(tr)) * dist / 111000.0
        lo += math.sin(math.radians(tr)) * dist / (111000.0 * max(0.2, math.cos(math.radians(la))))
        alt = max(0.0, alt + r.uniform(-30, 30))
        if r.random() < 0.01: alt = r.uniform(0, 3500)
        if r.random() < 0.01: qnh = r.choice([1013.25, 950.0, 1030.0, r.uniform(900, 1050)])
        if r.random() < 0.002: ds = r.randint(0, 6)
        b = bits
        def flip(bit, p):
            nonlocal b
            if r.random() < p: b ^= 1 << bit
        for bit, p in ((0, 0.01), (1, 0.01), (2, 0.01), (3, 0.05), (4, 0.01)):
            if r.random() < p: bits ^= 1 << bit
        b = bits
        if r.random() < 0.01: b |= 1 << 5
        if r.random() < 0.4: b |= 1 << 9
        if r.random() < 0.5: b |= 1 << 10
        ackid = r.randint(-1, nas)
        if r.random() < 0.06: b |= 1 << 6
        if r.random() < 0.01: b |= 1 << 7
        if r.random() < 0.02: b |= 1 << 8
        steps.append("%s %s %s %s %s %s %d %d %s %s %d" % (h(t), h(clock), h(la), h(lo), h(alt), h(qnh), b, ds, h(gs), h(math.radians(tr)), ackid))
    return "luft %d %s %d %d %d %d %s %d %s" % (nas, " ".join(parts), wt, at, margin, enable, h(mc), n, " ".join(steps))

if __name__ == "__main__":
    for i in range(N):
        print(luft_case(rnd) if i % 4 == 3 else mon_case(rnd))
