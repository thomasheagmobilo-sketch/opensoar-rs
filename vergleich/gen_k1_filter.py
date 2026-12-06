#!/usr/bin/env python3
# Erzeugt Eingaben fuer drv_k1_filter. Zeile: TYP aeff qnh_time cac_init grc_init nwp [wp: lat lon elev has_elev typ]* nsteps Schritte
import random, os, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from k1_gen_common import *
rnd = random.Random(int(os.environ.get("SEED", "41")))
N = int(sys.argv[1]) if len(sys.argv) > 1 else 2000
for i in range(N):
    sc = SCEN[i % len(SCEN)]
    s = Sim(rnd, sc)
    aeff = rnd.choice([15, 30, 60, 90, 120, 180, 7, 255])
    qt = rnd.choice([0, 1, 3, 10, 10, 20])
    nwp = rnd.choice([0, 0, 1, 2, 4])
    wps = []
    for k in range(nwp):
        near = rnd.random() < 0.6
        lat = s.lat + (rnd.uniform(-0.01, 0.01) if near else rnd.uniform(-1, 1))
        lon = s.lon + (rnd.uniform(-0.01, 0.01) if near else rnd.uniform(-1, 1))
        wps.append(" ".join([h(lat), h(lon), h(rnd.uniform(-50, 1500)), str(rnd.randint(0, 1)), str(rnd.choice([0, 1, 1, 2, 3, 15, 19]))]))
    n = nsteps(rnd, N)
    # k1d (Widerleger X6): jede 9. Zeile prueft ClimbAverageCalculator::Expired genau auf der Grenze:
    # max_age (e[1]) = clock - time, nur wenn time + max_age == clock exakt gilt (kein Epsilon); dazu Nachbarn +1 / -1
    grenz = i % 9 == 4
    steps = []
    for k in range(n):
        c, f, e, f2 = s.step()
        if grenz and k % 4 != 3:
            d = c[1] - c[0]
            if d >= 0 and c[0] + d == c[1]:
                if k % 4 == 0: e[1] = d
                elif k % 4 == 1 and c[0] + (d + 1.0) > c[1]: e[1] = d + 1.0
                elif k % 4 == 2 and d >= 1.0 and c[0] + (d - 1.0) < c[1]: e[1] = d - 1.0
        steps.append(fmt_step(c, f, e, f2))
    print(" ".join([sc, str(aeff), str(qt), str(rnd.randint(0, 1)), str(rnd.randint(0, 1)), str(nwp)] + wps + [str(n)] + steps))
