#!/usr/bin/env python3
# Erzeugt Eingaben fuer drv_k12_airdata (GlideComputerAirData). Zeile:
# airdata nwp [wp: lat lon elev has_elev typ]* polar_kind bugs ballast circ zig ext wave cthr rthr utc_min aeff has_terrain seed nsteps Schritte
# Schritt = Standardschritt (29 Felder, aus gen_k1_flug.sim) umgebaut: e = gps_vario energy_height te_altitude ext_b ext_n man_b man_n noise
# + x[6] (g_load vr_bearing vr_dist nl_bearing nl_dist flight_mode) + xf + 6 Datumszahlen
import os, sys, math, random, struct
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from k1_gen_common import h
N = int(sys.argv[1]) if len(sys.argv) > 1 else 2000
_argv = sys.argv; sys.argv = [_argv[0], "1"]
_src = open(os.path.join(os.path.dirname(os.path.abspath(__file__)), "gen_k1_flug.py")).read()
_src = _src[:_src.index("\nfor i in range(N):")]
exec(compile(_src, "gen_k1_flug_kopf", "exec"))
sys.argv = _argv
N = int(sys.argv[1]) if len(sys.argv) > 1 else 2000
r = random.Random(int(os.environ.get("SEED", "12")))
SCEN = [s for s in SC if s != "hoehe"]

def unh(x):
    return struct.unpack('>d', struct.pack('>Q', int(x, 16)))[0]

for i in range(N):
    sc = SCEN[i % len(SCEN)]
    st, wave_on = sim(r, sc)
    first = st[0].split()
    lat = math.degrees(0) + unh(first[2]); lon = unh(first[3])
    nwp = r.choice([0, 0, 1, 2, 4])
    wps = []
    for k in range(nwp):
        wps.append(" ".join([h(lat + (r.uniform(-0.01, 0.01) if r.random() < 0.6 else r.uniform(-1, 1))), h(lon + (r.uniform(-0.01, 0.01) if r.random() < 0.6 else r.uniform(-1, 1))), h(r.uniform(-50, 1500)), str(r.randint(0, 1)), str(r.choice([0, 1, 1, 2, 3, 15, 19]))]))
    pk = r.choice([0, 1, 1, 1])
    bugs = r.choice([1.0, 0.9, 0.8, 1.1]); ballast = r.choice([0.0, 0.3, 1.0])
    circ = r.randint(0, 1); zig = r.randint(0, 1); ext = r.randint(0, 1)
    cth = r.choice([15.0, 15.0, 0.0, 5.0, 30.0]); rth = r.choice([10.0, 10.0, 0.0, 3.0, 20.0])
    utc = r.choice([0, 60, -300, 120, 330, -720, 840])
    aeff = r.choice([15, 30, 60, 90, 120, 180, 7, 255])
    ht = r.choice([0, 1, 1, 1])
    seed = r.randint(1, 10**9)
    year = r.choice([2026, 2024, 1999, 2038, 0, 2026]); month = r.choice([1, 3, 6, 9, 12, 7]); day = r.choice([1, 15, 28, 21, 31])
    ext_b = r.uniform(0, 360); ext_n = r.uniform(0, 20); man_b = r.uniform(0, 360); man_n = r.uniform(0, 20)
    vrb = r.uniform(0, 360); nlb = r.uniform(0, 360)
    out = []
    for s in st:
        t = s.split()
        c = t[0:19]; f = t[19]; e = [unh(x) for x in t[20:28]]; f2o = int(t[28])
        secs = int(unh(c[0])) % 86400 if unh(c[0]) == unh(c[0]) else 0
        ge = [e[1], e[2], r.uniform(-50, 3000) if r.random() < 0.8 else 0.0, ext_b + r.uniform(-3, 3), ext_n, man_b, man_n, e[3]]
        f2 = 0
        f2 |= 1 if r.random() < 0.8 else 0       # acc available
        f2 |= 2 if r.random() < 0.6 else 0       # acc real
        f2 |= 4 if r.random() < 0.4 else 0       # ext wind
        f2 |= 8 if r.random() < 0.3 else 0       # man wind
        f2 |= 16 if r.random() < 0.03 else 0     # replay
        f2 |= 32 if r.random() < 0.004 else 0    # ResetFlight(true)
        f2 |= 64 if r.random() < 0.006 else 0    # ResetFlight(false)
        f2 |= 128 if r.random() < 0.004 else 0   # ResetStats
        f2 |= 256 if r.random() < 0.85 else 0    # vr valid
        f2 |= 512 if r.random() < 0.85 else 0    # nl valid
        f2 |= 1024 if r.random() < 0.15 else 0   # ext trigger
        f2 |= 2048 if r.random() < 0.5 else 0    # pressure available
        f2 |= 4096 if f2o & 4 or r.random() < 0.2 else 0  # noise available
        g = r.choice([1.0, 1.0, 0.5, 1.4, 2.0, 0.0, 1.99, 2.01, 3.0, 4.0, -1.0, 1.22, 0.78, 1.25, 0.75])
        vrb = (vrb + r.uniform(-5, 5)) % 360; nlb = (nlb + r.uniform(-5, 5)) % 360
        x = [g, vrb, r.choice([0.0, 100.0, 5000.0, r.uniform(0, 60000)]), nlb, r.choice([0.0, 100.0, r.uniform(0, 60000)]), float(r.choice([0, 0, 1, 2]))]
        sunsec = secs
        dts = [year, month, day, sunsec // 3600, (sunsec // 60) % 60, sunsec % 60]
        out.append(" ".join(t[0:19] + [f] + [h(v) for v in ge] + [str(f2)] + [h(v) for v in x] + ["0"] + [str(v) for v in dts]))
    print(" ".join(["airdata", str(nwp)] + wps + [str(pk), h(bugs), h(ballast), str(circ), str(zig), str(ext), str(wave_on), h(cth), h(rth), str(utc), str(aeff), str(ht), str(seed), str(len(out))] + out))
