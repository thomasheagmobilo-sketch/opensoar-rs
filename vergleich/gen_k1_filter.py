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
    steps = [fmt_step(*s.step()) for _ in range(n)]
    print(" ".join([sc, str(aeff), str(qt), str(rnd.randint(0, 1)), str(rnd.randint(0, 1)), str(nwp)] + wps + [str(n)] + steps))
