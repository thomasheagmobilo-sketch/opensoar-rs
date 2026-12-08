#!/usr/bin/env python3
# Erzeugt Eingaben fuer drv_k13_glide (GlideComputer). Zeile:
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
_src = _src.replace("k = n % 120", "k = n % 200")
_src = _src.replace("            else: gs = 0.0\n        if sc == \"v0\"", "            else: gs = 0.0\n            if gs == 0.0 and k >= 90: tas_n = 0.0   # k15: Fahrtmesser folgt dem Stillstand\n        if sc == \"v0\"")   # k15: Landephase 90 s statt 10 s, damit nach dem Ziel wirklich Landung erkannt wird (60 s Stillstand)
exec(compile(_src, "gen_k1_flug_kopf", "exec"))
sys.argv = _argv
N = int(sys.argv[1]) if len(sys.argv) > 1 else 2000
r = random.Random(int(os.environ.get("SEED", "12")))
r3 = random.Random(int(os.environ.get("SEED", "12")) + 13)
r2 = random.Random(int(os.environ.get("SEED", "12")) + 7)   # eigener Zufallsstrom: Aufgabe-entlang-Flugweg aendert die uebrigen Faelle nicht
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
    goto = (r.choice([0, 1, 1, 2, 3, 4, 4, 4, 5]) if nwp >= 2 else r.choice([0, 1, 1, 2, 3])) if nwp else 0
    team_ref = r.choice([-1, 0, 1, 2, 3, 5])
    if nwp >= 2 and goto >= 4 and r2.random() < 0.5:
        # Aufgabe entlang des Flugwegs legen (Start am Anfang, Wende in der Mitte, Ziel am Ende): erreicht Start/Wende/Ziel (Finish-Pfade)
        wps = []
        for k in range(nwp):
            q = st[min(len(st) - 1, int(round(k / (nwp - 1) * (len(st) - 1) * r2.choice([0.6, 0.9, 1.0]))))].split()
            wps.append(" ".join([q[2], q[3], h(r2.uniform(-50, 1500)), "1", str(r2.choice([0, 1, 1, 2, 3, 15, 19]))]))
    # k15: Landung nach Zielankunft: im Szenario start_landung Aufgabe (Start/Wende/Ziel) auf den ersten Flugabschnitt legen; Ziel kurz vor der Landung.
    # Eigener Zufallsstrom r3: die uebrigen Faelle bleiben unveraendert.
    nores = False   # k15: in den Zielflug-Faellen keine Zuruecksetz-Operationen, damit die Landung nach dem Ziel erreicht wird
    if sc == "start_landung" and r3.random() < 0.9 and len(st) > 130:
        nores = True
        nwp = r3.choice([2, 2, 3]); goto = r3.choice([4, 4, 5])
        seed = (seed & ~(15 << 11)) | (r3.choice([11, 15, 15]) << 11)   # kleine Start-/Zielzonen (Radius 400/150 m)
        f0 = r3.choice([34, 38, 42]); f1 = r3.choice([80, 84, 88])   # Start loest ~34 Schritte nach dem Startpunkt aus (Zylinder ~1 km), Zielzone liegt ~34 Schritte vor dem Zielpunkt
        wps = []
        for k in range(nwp):
            q = st[int(round(f0 + (f1 - f0) * k / (nwp - 1)))].split()
            wps.append(" ".join([q[2], q[3], h(r3.uniform(-50, 1500)), "1", str(r3.choice([0, 1, 1, 2, 3, 15, 19]))]))
    tcb = r.choice(["-", "-", h(r.uniform(0, 6.28)), h(r.uniform(-7, 7))]); tcd = h(r.choice([0.0, 100.0, r.uniform(0, 50000)]))
    mmode = r.choice([0, 0, 1, 2, 3]); mmask = r.choice([0, 15, 0xFFFF, r.randint(0, 0xFFFF), r.randint(0, 0xFFFF)])
    rmode = r.choice([0, 1, 1, 2, 3, 3]); reach = r.choice([0, 1, 2, 2])
    sft = h(r.choice([0.0, 150.0, 300.0, r.uniform(0, 600)])); sfa = h(r.choice([0.0, 300.0, 100.0, r.uniform(0, 600)]))
    lo0 = h(lon - r.choice([0.3, 0.6, 1.0])); lo1 = h(lon + r.choice([0.3, 0.6, 1.0])); la0 = h(lat - r.choice([0.3, 0.6, 1.0])); la1 = h(lat + r.choice([0.3, 0.6, 1.0]))
    year = r.choice([2026, 2024, 1999, 2038, 0, 2026]); month = r.choice([1, 3, 6, 9, 12, 7]); day = r.choice([1, 15, 28, 21, 31])
    ext_b = r.uniform(0, 360); ext_n = r.uniform(0, 20); man_b = r.uniform(0, 360); man_n = r.uniform(0, 20)
    vrb = r.uniform(0, 360); nlb = r.uniform(0, 360)
    # Zeitspruenge: Trace des Originals (NDEBUG) laeuft bei kleinen Rueckspruengen mit gebrochenen Invarianten (Absturz in Trace::Thin)
    cen = r.choice([0, 0, 0, 0, 0, 0, 0, 1]) if sc not in ("zeitsprung", "dt0") else 0; cpred = r.choice([0, 1, 1]); ctype = r.choice([0, 1, 2, 3]); chand = r.choice([100, 90, 120])
    tfid = r.choice([0, 0, 4660, 11259375])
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
        f2 |= 0
        f2 |= 0
        f2 |= 0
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
        out.append(" ".join(t[0:19] + [f] + [h(v) for v in ge] + [str(f2)] + [h(v) for v in x] + ["0"] + [str(v) for v in dts] + [str(r.choice([1000000000] * 6 + [0, 500000000, 3000000000, 600000000, 20000000000, 450000000, 499999999, 9500000000, 10500000000])), str(((1 if r.random() < 0.3 else 0) | (2 if r.random() < 0.05 else 0) | (4 if r.random() < 0.1 else 0) | (8 if r.random() < 0.004 else 0) | (16 if r.random() < 0.004 else 0) | (32 if r3.random() < 0.02 else 0) | (64 if r3.random() < 0.01 else 0) | (128 if r3.random() < 0.01 else 0) | (512 if r3.random() < 0.004 else 0)) & (~(8 | 16 | 512) if nores else -1)), str(r.choice([0, 1, 1, 2, 3])), h(lat + r.uniform(-0.05, 0.05)), h(lon + r.uniform(-0.05, 0.05))]))
    print(" ".join(["glide", str(nwp)] + wps + [str(pk), h(bugs), h(ballast), str(circ), str(zig), str(ext), str(wave_on), h(cth), h(rth), str(utc), str(aeff), str(ht), str(seed), str(goto), str(team_ref), tcb, tcd, str(mmode), str(mmask), lo0, lo1, la0, la1, str(rmode), str(reach), sft, sfa, str(cen), str(cpred), str(ctype), str(chand), str(tfid), str(len(out))] + out))
