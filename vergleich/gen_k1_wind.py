#!/usr/bin/env python3
# Erzeugt Eingaben fuer drv_k1_wind. Zeile: TYP circ zig ext polar_kind bugs ballast nsteps Schritte
# Eigene Physik: Boden-Vektor = Eigen-Vektor (TAS, Kurs) + Wind; Kreisen mit 10-24 Grad/s. e/f2 siehe drv_k1_wind.cpp
import random, os, sys, math
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from k1_gen_common import h, fmt_step, ALLF, BITS
rnd = random.Random(int(os.environ.get("SEED", "43")))
N = int(sys.argv[1]) if len(sys.argv) > 1 else 2000
SC = ["gerade", "kreis_l", "kreis_r", "einaus", "wechsel2s", "zeitsprung", "dt0", "luecke", "teilgueltig",
      "kurs359", "v0", "teleport", "kurz", "viele", "boden", "stark"]

def sim(r, sc):
    t = r.choice([0.0, 3600.0, 43200.0, r.uniform(0, 80000)])
    clock = t + r.choice([0.0, 0.0, 5.0, 1000.0])
    lat = r.uniform(-60, 70); lon = r.uniform(-170, 170)
    alt = r.uniform(0, 4000)
    hd = r.uniform(0, 360)
    tas = r.choice([r.uniform(20, 45), r.uniform(0.0, 15), r.uniform(25, 35)])
    wb = r.uniform(0, 360); wv = r.choice([r.uniform(0, 12), r.uniform(0, 25), 0.0])
    if sc == "stark": wv = r.uniform(25, 45)
    if sc == "kurs359": hd = r.choice([358.0, 359.5, 0.5, 1.0])
    rate = r.uniform(10, 24)
    dirn = -1 if sc == "kreis_l" else (1 if sc == "kreis_r" else 0)
    flying = sc != "boden"
    n = 0
    n_steps = r.choice([r.randint(60, 140), r.randint(150, 400), r.randint(3, 60), r.randint(1, 2)]) if sc != "viele" else r.randint(300, 400)
    steps = []
    circ = dirn != 0
    for n in range(n_steps):
        dt = 1.0
        if sc == "dt0" and r.random() < 0.5: dt = 0.0
        if sc == "luecke" and r.random() < 0.08: dt = r.choice([60.0, 3600.0, 31.0, 29.0, 300.0])
        if sc == "zeitsprung" and r.random() < 0.08: dt = r.choice([-1.0, -30.0, -3600.0, -0.5, -400.0])
        if sc == "kurz": dt = r.choice([1.0, 2.0])
        if r.random() < 0.02: dt = r.choice([0.0, 2.0, 5.0, 0.2, 2.5])
        if sc == "einaus":
            if n % 70 == 10: dirn = r.choice([-1, 1])
            if n % 70 == 50: dirn = 0
        elif sc == "wechsel2s":
            dirn = (1 if (n // 4) % 2 else -1) if (n // 2) % 2 == 1 else 0
        elif sc in ("gerade", "boden", "v0"):
            dirn = 0
        elif sc not in ("kreis_l", "kreis_r"):
            if r.random() < 0.03: dirn = r.choice([-1, 0, 1])
        circ = dirn != 0
        trate = dirn * rate * (1 if dt > 0 else 0)
        hd = (hd + trate * dt) % 360.0 if dt != 0 else hd
        if not circ: hd = (hd + r.uniform(-1, 1)) % 360.0
        if sc == "kurs359": hd = r.choice([359.0, 1.0, 0.0, 359.5, 0.5, 359.99])
        tas_n = max(0.0, tas + r.uniform(-0.6, 0.6)) if sc != "v0" else r.choice([0.0, 0.5, 0.0])
        if r.random() < 0.01: tas_n = r.choice([0.0, 0.9999, 1.0, 1.0001, 3.0])
        hr = math.radians(hd); wr = math.radians(wb + 180.0)
        gx = tas_n * math.sin(hr) + wv * math.sin(wr); gy = tas_n * math.cos(hr) + wv * math.cos(wr)
        gs = math.hypot(gx, gy)
        track = math.degrees(math.atan2(gx, gy)) % 360.0
        if sc == "boden": gs = r.choice([0.0, 0.0, 2.0])
        if sc == "teleport" and r.random() < 0.05:
            lat = r.uniform(-60, 70); lon = r.uniform(-170, 170)
        t = max(0.0, t + dt); clock = max(0.0, clock + dt)
        lat = max(-89.9, min(89.9, lat + gs * dt * math.cos(math.radians(track)) / 111320.0))
        lon += gs * dt * math.sin(math.radians(track)) / (111320.0 * max(0.05, math.cos(math.radians(lat))))
        alt = max(-400.0, alt + r.uniform(-3, 4) * dt)
        c = [t, clock, lat, lon, alt, alt, 0.0, 0.0, 0.0, gs, track, tas_n, tas_n * 0.9, hd, 0.0, 900.0, 280.0, 0.5, alt]
        f = ALLF
        if sc == "teilgueltig" or r.random() < 0.03:
            for _ in range(r.randint(1, 3)): f &= ~(1 << r.randrange(BITS))
        if r.random() < 0.01: f = 0
        # Bit 17 airspeed_real; ueberwiegend gesetzt, Bit 5 track, 4 gs, 6 airspeed
        f = (f | (1 << 17)) if r.random() < 0.93 else (f & ~(1 << 17))
        trn = trate if circ else r.choice([0.0, 0.5, -0.5, 3.0])
        if r.random() < 0.03: trn = r.choice([21.0, -21.0, 20.0, 19.999, 30.0])
        g = r.choice([1.0, 1.0, 1.1, 1.29, 1.31, 0.69, 0.71, 1.0 + 0.3])
        e = [trn, g, r.uniform(0, 360), r.uniform(0, 15), r.uniform(0, 360), r.uniform(0, 15), 0.0, 0.0]
        f2 = 0
        fl = flying if sc != "boden" else (r.random() < 0.3)
        f2 |= 1 if fl else 0
        f2 |= 4 if circ else 0
        f2 |= 8 if r.random() < 0.15 else 0
        f2 |= 16 if r.random() < 0.7 else 0
        f2 |= 32 if r.random() < 0.15 else 0
        f2 |= 64 if (r.random() < (0.5 if n > n_steps // 2 else 0.05)) else 0
        f2 |= 128 if r.random() < 0.008 else 0
        steps.append(fmt_step(c, f, e, f2))
    return steps

for i in range(N):
    sc = SC[i % len(SC)]
    st = sim(rnd, sc)
    pk = rnd.choice([1, 1, 1, 0])
    circ = rnd.choice([1, 1, 1, 0]); zig = rnd.choice([1, 1, 1, 0]); ext = rnd.choice([1, 1, 0])
    bugs = rnd.choice([1.0, 0.9, 0.7]); ballast = rnd.choice([0.0, 0.3, 1.0])
    print(" ".join([sc, str(circ), str(zig), str(ext), str(pk), h(bugs), h(ballast), str(len(st))] + st))
