#!/usr/bin/env python3
# Erzeugt Eingaben fuer drv_k11_basic. Zeile: basic navbaro qnh_hpa(hex) qnh_avail nsteps Schritte (Format: drv_k11_basic.cpp)
import random, os, sys, math
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from k1_gen_common import h, fmt_step, Sim, SCEN, BITS, ALLF, nsteps
rnd = random.Random(int(os.environ.get("SEED", "111")))
N = int(sys.argv[1]) if len(sys.argv) > 1 else 2000
NAN = float("nan")

for i in range(N):
    sc = rnd.choice(SCEN + ["kurs359", "v0", "nanbaro", "wind", "druckhoehe", "nur_gps", "boden", "kurs359"])
    base = "kreis_l" if sc in ("wind", "nur_gps", "druckhoehe", "nanbaro") and rnd.random() < 0.5 else (sc if sc in SCEN else "gerade")
    sim = Sim(rnd, base)
    qnh = rnd.choice([1013.25, rnd.uniform(950, 1050), 0.0, 1013.25, 300.0, 1100.0, -5.0, NAN])
    qa = 1 if rnd.random() < 0.7 else 0
    navbaro = 1 if rnd.random() < 0.6 else 0
    n = nsteps(rnd, N)
    wb = rnd.uniform(0, 360); wn = rnd.choice([0.0, rnd.uniform(0, 8), rnd.uniform(5, 25)])
    dynp = rnd.random() < 0.35
    parts = []
    for k in range(n):
        c, f, e, f2 = sim.step()
        # Eigene Felder: e[0..4] = Wind-Richtung, Wind-Betrag, Gier-Rate, Sinkrate, Druckhoehe
        wb = (wb + rnd.uniform(-5, 5)) % 360.0
        if rnd.random() < 0.05: wn = rnd.choice([0.0, rnd.uniform(0, 8), rnd.uniform(5, 25)])
        e = [wb, wn, rnd.choice([0.0, rnd.uniform(-20, 20), rnd.uniform(-90, 90)]),
             rnd.choice([rnd.uniform(0.3, 1.5), 0.0, -0.2]), rnd.uniform(-300, 5000), 0, 0, 0]
        # Staudruck/Pitot/Nicht-kompensiertes Vario (e5..e7, f2 Bit 8..10)
        if dynp and rnd.random() < 0.5: f &= ~((1 << 6) | (1 << 17))
        e[5] = rnd.choice([0.0, 0.1, 0.31, 0.30999, 0.5, rnd.uniform(0.2, 8.0), 25.0])
        e[6] = c[15] + rnd.choice([0.0, 0.3, 0.31, 0.5, 2.0, -1.0, rnd.uniform(0.2, 8.0)])
        e[7] = rnd.choice([0.0, rnd.uniform(-5, 5), 2.5])
        f2n = 0
        if rnd.random() < (0.5 if dynp else 0.1): f2n |= 256
        if rnd.random() < (0.6 if dynp else 0.1): f2n |= 512
        if rnd.random() < (0.5 if dynp else 0.1): f2n |= 1024
        flying = (f2 & 1) != 0 or sc != "boden"
        if sc == "boden": flying = (f2 & 1) != 0
        f2n |= 1 if flying else 0
        f2n |= 2 if rnd.random() < (0.85 if sc == "wind" else 0.6) else 0
        f2n |= 4 if rnd.random() < 0.85 else 0
        f2n |= 8 if rnd.random() < (0.7 if sc == "druckhoehe" else 0.3) else 0
        f2n |= 16 if rnd.random() < 0.3 else 0
        f2n |= 32 if rnd.random() < 0.01 else 0
        f2n |= 64 if rnd.random() < 0.3 else 0
        f2n |= 128 if rnd.random() < 0.4 else 0
        # Verfuegbarkeits-Bits: gezielt Baro-Ausfall / NaN
        if sc == "nanbaro" and rnd.random() < 0.5:
            c[5] = NAN
        if sc == "nanbaro" and rnd.random() < 0.3:
            c[4] = NAN
        if sc == "nur_gps":
            f &= ~((1 << 3) | (1 << 9) | (1 << 11))
        if sc == "druckhoehe" and rnd.random() < 0.5:
            f &= ~(1 << 11)
        if rnd.random() < 0.03: c[10] = rnd.choice([0.0, 359.9, 360.0, 0.1, -0.1, 720.5])
        if rnd.random() < 0.03: c[9] = rnd.choice([0.0, 0.001, 0.2])
        if rnd.random() < 0.02: c[13] = rnd.choice([359.9, 0.1, 360.0, -10.0])
        parts.append(fmt_step(c, f, e, f2n))
    print("basic %d %s %d %d %s" % (navbaro, h(qnh), qa, n, " ".join(parts)))
