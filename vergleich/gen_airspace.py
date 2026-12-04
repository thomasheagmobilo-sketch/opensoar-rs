#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-2.0-or-later
# Erzeugt Befehlsfolgen fuer drv_airspace (Differenztest Engine/Airspace). Aufruf: gen_airspace.py [szenen] [startwert]
# Je Szene: reset, Luftraeume auf grobem Gitter (Gleichstaende bei Namen, Hoehen, Abstaenden, Radien), optimise,
# Abfragen (qall/qrange/qinside/qint/vint/filter/soonest), Einzelmethoden je Luftraum, zweite Welle (Neuaufbau), Sync.
import math, random, struct, sys
N = int(sys.argv[1]) if len(sys.argv) > 1 else 2000
rnd = random.Random(int(sys.argv[2]) if len(sys.argv) > 2 else 20261130)
R = 6371000.0
LON0, LAT0 = 0.16, 0.82
def h(x): return struct.pack('>d', float(x)).hex()
def gp(lon, lat): return "%s %s" % (h(lon), h(lat))
def meters(cx, cy, r, a):
    return (cx + r * math.cos(a) / (R * math.cos(cy)), cy + r * math.sin(a) / R)
NAMES = ["Alpha", "alpha", "Beta", "TMA1", "TMA2", "tma1", "TMA10", "ED-R1", "Zulu", "A", "AB", "Alp"]
PREFIXES = ["A", "a", "TMA", "tma", "T", "Al", "alp", "Z", "ED", "B", "Q"]
HM = [0.0, 300.0, 1000.0, 1000.0, 1500.0, 2500.0, 3000.0, 4500.0]
FLS = [45.0, 65.0, 95.0, 100.0, 195.0]
AGLS = [0.0, 100.0, 300.0, 600.0]
def altitude():
    ref = rnd.choice([0, 1, 1, 1, 2])
    alt = rnd.choice(HM); fl = 0.0; agl = 0.0
    if ref == 2: fl = rnd.choice(FLS)
    if ref == 0: agl = rnd.choice(AGLS)
    if rnd.random() < 0.1: alt = rnd.uniform(0, 4000)
    return "%d %s %s %s" % (ref, h(alt), h(fl), h(agl))
def point(grid=False):
    if grid or rnd.random() < 0.3:
        return gp(LON0 + rnd.randint(-1, 8) * 0.0008, LAT0 + rnd.randint(-1, 8) * 0.0008)
    return gp(LON0 + rnd.uniform(-0.002, 0.008), LAT0 + rnd.uniform(-0.002, 0.008))
def state():
    alt = rnd.choice(HM + [rnd.uniform(0, 5000)]); agl = rnd.choice([0.0, 100.0, 300.0, rnd.uniform(0, 1500)])
    return "%s %s %s %s" % (point(), h(alt), h(agl), h(rnd.choice([0.0, 0.5, 1.0, rnd.random()])))
def perf():
    return " ".join(h(x) for x in (rnd.choice([0, 0.001, 0.01]), rnd.choice([30, 25.5, 40, rnd.uniform(15, 70)]),
        rnd.choice([2, 1.5, 0.8, rnd.uniform(0, 4)]), rnd.choice([2, 3, rnd.uniform(0.5, 6)]),
        rnd.choice([10, 5, 0, rnd.uniform(0, 8)]), rnd.choice([30, 50, 70, rnd.uniform(20, 80)])))
def common():
    cls = rnd.choice([0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 15, 20, 30, 46])
    typ = rnd.choice([0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 15, 20, 30, 46])
    return "%s %d %d %s %s %s" % (rnd.choice(NAMES), cls, typ, altitude(), altitude(), rnd.choice([255, 255, 100, 101, 0, 1, 2, 3, 4, 5, 6]))
def center():
    return LON0 + rnd.randint(0, 6) * 0.0008 + rnd.choice([0, 0, 0.0003]), LAT0 + rnd.randint(0, 6) * 0.0008
nid = [0]
AS = {}
def make():
    nid[0] += 1; i = nid[0]
    cx, cy = center()
    AS[i] = (cx, cy)
    kind = rnd.choice(['circle', 'circle', 'poly', 'poly', 'poly'])
    if kind == 'circle':
        return "circle %d %s %s %s" % (i, gp(cx, cy), h(rnd.choice([2000.0, 4000.0, 4000.0, 6000.0, rnd.uniform(1500, 15000)])), common())
    n = rnd.choice([3, 4, 4, 5, 6, 8, 12])
    r = rnd.choice([3000.0, 5000.0, 8000.0, rnd.uniform(2500, 15000)])
    mode = rnd.choice(['regel', 'konkav', 'zufall'])
    a0 = rnd.choice([0.0, 0.3, rnd.uniform(0, 6)])
    pts = []
    for k in range(n):
        a = a0 + 2 * math.pi * k / n
        rr = r
        if mode == 'konkav' and k % 2 == 1: rr = r * 0.5
        if mode == 'zufall': rr = r * rnd.uniform(0.5, 1.0)
        pts.append(meters(cx, cy, rr, a))
    return "poly %d %d %d %s %s" % (i, 1 if rnd.random() < 0.3 else 0, n, " ".join(gp(*p) for p in pts), common())
def pred():
    k = rnd.choice([0, 1, 2, 3, 4])
    lo = rnd.choice(HM); hi = lo + rnd.choice([0.0, 500.0, 2000.0, 4000.0])
    if k == 0: return "0"
    if k == 1: return "1 %s %s" % (h(lo), h(hi))
    if k == 2: return "2 %s %s" % (point(), h(rnd.choice(HM)))
    if k == 3: return "3 %s %s %s %s %s %s" % (h(lo), h(hi), point(), h(rnd.choice(HM)), point(), h(rnd.choice(HM)))
    return "4 %s %s %s %s" % (h(lo), h(hi), point(), h(rnd.choice(HM)))
def queries(ids):
    for _ in range(rnd.randint(1, 3)):
        print("qrange %s %s" % (point(), h(rnd.choice([0.0, 500.0, 5000.0, 12000.0, 30000.0, rnd.uniform(0, 40000)]))))
    for _ in range(rnd.randint(1, 3)): print("qinside %s" % point())
    for _ in range(2): print("qinsideac %s" % state())
    for _ in range(rnd.randint(1, 3)):
        a = point(); print("qint %s %s" % (a, rnd.choice([a, point(), point()])))
    for _ in range(rnd.randint(1, 3)):
        a = point(); print("vint %s %s %d %s %s" % (a, rnd.choice([a, point(), point()]), rnd.randint(0, 1), state(), perf()))
    for _ in range(rnd.randint(2, 4)):
        cls = rnd.choice([47, 47, 47, 47, 0, 1, 2, 3, 4, 5, 46])
        pre = rnd.choice(["-"] * 6 + PREFIXES)
        dirn = rnd.choice([-1.0] * 5 + [0.0, 1.0, 3.0, rnd.uniform(0, 6.2)])
        dist = rnd.choice([-1.0, -1.0, 5000.0, 20000.0, 60000.0, rnd.uniform(0, 80000)])
        print("filter %s %d %s %s %s" % (point(), cls, pre, h(dirn), h(dist)))
    for _ in range(rnd.randint(1, 3)):
        print("soonest %s %s %s %s" % (state(), perf(), h(rnd.choice([600.0, 1200.0, 3600.0, rnd.uniform(100, 4000)])), pred()))
    for i in rnd.sample(ids, min(len(ids), rnd.randint(1, 6))):
        print("info %d" % i)
        print("bbox %d" % i)
        print("clr %d" % i)
        print("inside %d %s" % (i, point()))
        print("insideac %d %s" % (i, state()))
        cx, cy = AS[i]; a1 = rnd.uniform(0, 6.28); rr = rnd.choice([2000.0, 7000.0, 20000.0])
        pa = meters(cx, cy, rr, a1); pb = meters(cx, cy, rr, a1 + math.pi + rnd.choice([0, 0, 0.4]))
        for _ in range(2):
            print("isect %d %s %s" % (i, gp(*pa), rnd.choice([gp(*pb), gp(*pb), point(), gp(*pa)])))
        print("closest %d %s" % (i, point()))
        print("icept %d %s %s %s %s" % (i, state(), perf(), point(), point()))
        print("iceptto %d %s %s %s" % (i, state(), point(), perf()))
        print("alt %d %s %s" % (i, state(), h(rnd.choice([0.0, 50.0, 100.0, -10.0]))))
        print("prefix %d %s" % (i, rnd.choice(PREFIXES)))
        print("predchk %d %s" % (i, pred()))
        n = rnd.choice([0, 1, 2, 3, 5, 8])
        print("isort %d %s %d %s" % (i, point(), n, " ".join("%s %s" % (h(rnd.choice([-1.0, 0.0, 100.0, 100.0, 250.0, 500.0, rnd.uniform(0, 3000)])), rnd.choice([point(), point(True), gp(*meters(AS[i][0], AS[i][1], rnd.choice([1000.0, 3000.0, 3000.0]), rnd.choice([0.0, 1.0, 2.0])))])) for _ in range(n))))
        r = rnd.random()
        if r < 0.3: print("setgl %d %s" % (i, h(rnd.choice([0.0, 200.0, 700.0, 1013.0]))))
        elif r < 0.6: print("setfl %d %s" % (i, h(rnd.choice([1013.25, 1000.0, 980.0, 1030.0]))))
        elif r < 0.8: print("setact %d %d" % (i, rnd.choice([255, 100, 101, 0, 3, 6])))
        if r < 0.8:
            print("info %d" % i)
            print("alt %d %s %s" % (i, state(), h(rnd.choice([0.0, 100.0]))))
def scene():
    print("reset")
    k = rnd.choice([1, 2, 3, 5, 8, 10, 17, 18, 25, 40, 60]) if rnd.random() < 0.9 else rnd.randint(1, 120)
    for _ in range(k): print(make())
    if rnd.random() < 0.3: print("qall")
    print("optimise")
    queries(list(range(nid[0] - k + 1, nid[0] + 1)))
    if rnd.random() < 0.5:
        for _ in range(rnd.randint(1, 3)): print(rnd.choice(["setfls %s" % h(rnd.choice([1013.25, 990.0, 1030.0])), "setacts %d" % rnd.choice([255, 100, 101, 2, 6]), "clrclrs"]))
        print("qall")
    ids = list(range(nid[0] - k + 1, nid[0] + 1))
    # Synchronisation in einen zweiten Luftraumbestand (zweimal gleich: zweites Mal unveraendert)
    for _ in range(rnd.randint(1, 2)):
        s = "sync %s %s %s" % (point(), h(rnd.choice([5000.0, 15000.0, 30000.0, 100000.0])), pred())
        print(s); print(s)
    # zweite Welle: Neuaufbau des Baums (Projektion aendert sich)
    if rnd.random() < 0.5:
        k2 = rnd.choice([1, 3, 10, 20])
        for _ in range(k2): print(make())
        if rnd.random() < 0.5: print("qrange %s %s" % (point(), h(20000.0)))
        print("optimise")
        ids = list(range(nid[0] - k - k2 + 1, nid[0] + 1))
        print("qall")
        queries(ids)
        print("optimise")
    for _ in range(rnd.randint(1, 3)):
        print("pgen %s %s %s" % (perf(), h(rnd.choice([0.0, 100.0, 5000.0, rnd.uniform(0, 30000)])), h(rnd.choice([0.0, -500.0, 500.0, rnd.uniform(-2000, 2000)]))))
        lo = rnd.choice(HM)
        print("pvert %s %s %s %s %s" % (perf(), h(rnd.choice([0.0, 100.0, 5000.0, rnd.uniform(0, 30000)])), h(rnd.choice(HM + [rnd.uniform(0, 4000)])), h(lo), h(lo + rnd.choice([0.0, 500.0, 3000.0]))))
        d0 = rnd.choice([0.0, 1000.0, 5000.0])
        print("phor %s %s %s %s %s" % (perf(), h(d0), h(d0 + rnd.choice([0.0, 2000.0, 20000.0])), h(rnd.choice(HM + [rnd.uniform(0, 4000)])), h(rnd.choice(HM))))
    print("actm %d %d" % (rnd.choice([255, 100, 101, 0, 1, 6]), rnd.choice([255, 100, 101, 0, 1, 6])))
    print("rf %d %d %d %d %s" % (rnd.choice([118000, 118005, 118020, 118025, 121500, 136975, 137000, 100000, 123456, 118010]), rnd.choice([-25, -5, 5, 25, 50, 0]),
        rnd.choice([118, 121, 136, 140]), rnd.choice([0, 5, 20, 25, 500, 975]), h(rnd.choice([118.0, 121.5, 122.8, 136.975, 118.02, 118.025, 99.0]))))
for _ in range(N): scene()

# ===== w5.2: warn / perf / setgls (neu gesaeter Zufall, damit die Ausgabe der Szenen oben unveraendert bleibt) =====
rnd = random.Random((int(sys.argv[2]) if len(sys.argv) > 2 else 20261130) + 52)
UMAX = 4294967295
NCLS = 47
FULLC = 2 * math.pi
def hi(x): return h(x)
def wcfg_tokens(initial=False):
    # Filter::Design scheitert fuer Grenzwellenlaenge <= ca. 12,43 s (Kriechdaempfung); der erste Entwurf muss gelingen
    # (sonst bleiben die Koeffizienten unbelegt = undefiniertes Verhalten): Anfangs-Warnzeit >= 26 s. Spaeter (cfg-Befehl) auch kleiner:
    # dann bleiben die alten Koeffizienten (definiert, im Original-Release ohne assert).
    wt = rnd.choice([26, 30, 30, 60, 120, 300, rnd.randint(26, 600)]) if initial else rnd.choice([0, 1, 5, 10, 25, 26, 30, 30, 60, 120, 300, rnd.randint(0, 600)])
    ack = rnd.choice([0, 1, 5, 30, 30, 60, 600, UMAX])
    margin = rnd.choice([0, 100, 100, 500, 1000, 5000])
    mode = rnd.choice(['default', 'default', 'alle', 'zufall', 'wenige'])
    bits = []
    for k in range(NCLS):
        if mode == 'default': v = k not in (5, 6, 7, 24, 25, 26) if False else (k not in (4, 5, 6, 30, 31))
        elif mode == 'alle': v = True
        elif mode == 'wenige': v = rnd.random() < 0.15
        else: v = rnd.random() < 0.6
        bits.append('1' if v else '0')
    return "%d %d %d %d %s" % (wt, rnd.randint(0, 1), ack, margin, "".join(bits))
def wpol_tokens():
    inv = 1 if rnd.random() < 0.1 else 0
    return "%d %s %s %s" % (inv, h(rnd.choice([0.0, 0.5, 1.0, 1.5, 2.0, rnd.uniform(0, 4)])), h(rnd.choice([1.0, 1.0, 0.9, 0.8])), h(rnd.choice([0.0, 0.0, 0.2, 0.4])))
def wstate(lon, lat, t, alt, gs, trk, vario):
    return "%s %s %s %s %s %s %s %s" % (gp(lon, lat), h(alt), h(rnd.choice([0.0, 100.0, 300.0, alt * 0.5])), h(rnd.choice([0.0, 0.5, 1.0])), h(t), h(gs), h(trk), h(vario))
def wgr_tokens(vdist=None):
    v = rnd.choice([0, 0, 0, 0, 1, 2, 3])
    te = rnd.choice([0.0, 1.0, 60.0, 300.0, 600.0, 3600.0, rnd.uniform(0, 4000)])
    hc = rnd.choice([0.0, 0.0, 50.0, 300.0, rnd.uniform(0, 600)])
    hg = rnd.choice([0.0, -300.0, -50.0, 200.0, rnd.uniform(-800, 400)])
    d = rnd.choice([0.0, 500.0, 5000.0, 20000.0, 60000.0, rnd.uniform(0, 80000)]) if vdist is None else vdist
    return "%d %s %s %s %s" % (v, h(te), h(hc), h(hg), h(d))
def wscene_warn(ids, extra=False):
    k = len(ids)
    cx, cy = AS[rnd.choice(ids)]
    lon = cx + rnd.choice([-0.02, -0.005, 0.0, 0.0, 0.003, 0.01]) ; lat = cy + rnd.choice([-0.005, 0.0, 0.0, 0.002, 0.006])
    if rnd.random() < 0.3: lon, lat = cx, cy
    trk = rnd.choice([0.0, 1.0, 1.5708, 3.14159, 4.7, rnd.uniform(0, FULLC)])
    gs = rnd.choice([0.0, 20.0, 30.0, 40.0, 55.0, rnd.uniform(5, 70)])
    alt = rnd.choice(HM + [rnd.uniform(200, 4000), 1000.0, 3000.0])
    if extra and rnd.random() < 0.3: alt = rnd.choice([-1500.0, -3000.0, -1001.0])
    t = rnd.choice([0.0, 36000.0, 3600.5, 86000.0])
    vario = rnd.choice([0.0, 1.0, -1.0, -2.0, rnd.uniform(-5, 5)])
    cfg = wcfg_tokens(True)
    parts = ["warn", cfg, wpol_tokens(), h(rnd.choice([0.0, 5.0, 10.0, 30.0, 60.0, 120.0, 29.5])), h(rnd.choice([26.0, 30.0, 60.0, 120.0, 27.5])), wstate(lon, lat, t, alt, gs, trk, vario)]
    ops = []
    nops = rnd.choice([3, 8, 15, 25, 40])
    for _ in range(nops):
        r = rnd.random()
        if r < 0.62:
            dtr = rnd.choice([1.0] * 6 + [2.0, 5.0, 10.0, 0.0, 0.0, -5.0, 70.0, 1000.0])
            t += dtr
            if rnd.random() < 0.5: trk += rnd.uniform(-0.3, 0.3)
            if rnd.random() < 0.15: trk = rnd.choice([trk + 3.14159, rnd.uniform(0, FULLC)])
            step = gs * max(dtr, 0.0)
            if rnd.random() < 0.05: step = rnd.choice([2000.0, 50000.0])
            lon += step * math.sin(trk) / (R * math.cos(lat)); lat += step * math.cos(trk) / R
            if rnd.random() < 0.08: alt += rnd.choice([-300.0, 300.0, 1000.0, -1000.0])
            if rnd.random() < 0.15: alt = rnd.choice(HM)
            if alt < 0 and not extra: alt = 0.0
            gs = max(0.0, gs + rnd.choice([0.0, 0.0, 1.0, -1.0, 5.0]))
            vario = rnd.choice([vario, 0.0, rnd.uniform(-5, 5)])
            if rnd.random() < 0.06:
                lon, lat = AS[rnd.choice(ids)]
            dt = max(0, int(dtr)) if rnd.random() < 0.85 else rnd.choice([0, 1, 3, 29, 30, 31, 60, 61, 300, UMAX])
            if rnd.random() < 0.55:
                if rnd.random() < 0.08: loc = "%s %s" % (h(0.0), h(FULLC))
                else:
                    ax, ay = AS[rnd.choice(ids)]
                    loc = rnd.choice([gp(ax, ay), gp(lon + 0.005 * math.sin(trk), lat + 0.005 * math.cos(trk)), point()])
                ts = "1 %d %s %s" % (rnd.choice([1, 1, 1, 0]), loc, wgr_tokens())
            else:
                ts = "0"
            ops.append("u %s %d %d %s" % (wstate(lon, lat, t, alt, gs, trk, vario), rnd.randint(0, 1), dt, ts))
        elif r < 0.68: ops.append("ack %d" % rnd.choice(ids))
        elif r < 0.74: ops.append("ackw %d %d" % (rnd.choice(ids), rnd.randint(0, 1)))
        elif r < 0.80: ops.append("acki %d %d" % (rnd.choice(ids), rnd.randint(0, 1)))
        elif r < 0.85: ops.append("ackd %d %d" % (rnd.choice(ids), rnd.randint(0, 1)))
        elif r < 0.88: ops.append("acka")
        elif r < 0.90: ops.append("clear")
        elif r < 0.94: ops.append("cfg %s" % wcfg_tokens())
        elif r < 0.96: ops.append("ptg %s" % h(rnd.choice([0.0, 10.0, 30.0, 60.0])))
        elif r < 0.975: ops.append("ptf %s" % h(rnd.choice([0.0, 4.0, 10.0, 25.0, 26.0, 30.0, 60.0])))
        elif r < 0.99: ops.append("rst %s" % wstate(lon, lat, t, alt, gs, trk, vario))
        else: ops.append("pol %s" % wpol_tokens())
    if extra: ops += ["gcfg", "gproj %s" % point(), "gnew %d" % rnd.choice(ids)]
    parts.append(str(len(ops)))
    print(" ".join(parts) + " " + " ".join(ops))
def wscene_airspaces(lo, hi_):
    print("reset")
    k = rnd.randint(lo, hi_)
    for _ in range(k): print(make())
    print("optimise")
    return list(range(nid[0] - k + 1, nid[0] + 1))
NW = max(300, N // 2)
cnt = 0
while cnt < NW:
    ids = wscene_airspaces(3, 25)
    for _ in range(rnd.randint(1, 3)):
        wscene_warn(ids); cnt += 1
def perfq():
    d = rnd.choice([0.0, 0.0, 100.0, 1000.0, 5000.0, rnd.uniform(0, 30000)])
    dh = rnd.choice([0.0, -500.0, 500.0, 100.0, rnd.uniform(-2000, 2000)])
    alt = rnd.choice(HM + [rnd.uniform(0, 4000)])
    base = rnd.choice(HM); top = base + rnd.choice([0.0, 0.0, 500.0, 3000.0])
    dmin = rnd.choice([0.0, 1000.0, 5000.0]); dmax = dmin + rnd.choice([0.0, 0.0, 2000.0, 20000.0])
    hh = rnd.choice(HM + [rnd.uniform(0, 4000)])
    return " ".join(h(x) for x in (d, dh, alt, base, top, dmin, dmax, hh))
for _ in range(max(300, N // 2)):
    kind = rnd.choice([0, 1, 1, 2, 2, 3])
    pol = "0 %s %s %s" % (h(rnd.choice([0.0, 0.5, 1.0, 2.0, rnd.uniform(0, 4)])), h(rnd.choice([1.0, 0.9])), h(rnd.choice([0.0, 0.3])))
    if kind == 0: head = "perf 0 %s" % pol
    elif kind == 1:
        n = rnd.choice([1, 2, 3, 5, 8])
        lon, lat = LON0 + 0.003, LAT0 + 0.003
        trk = rnd.uniform(0, FULLC); gs = rnd.choice([0.0, 20.0, 40.0, 60.0]); t = rnd.choice([0.0, 100.0, 36000.0])
        alt = rnd.choice(HM); sts = []
        for _k in range(n):
            sts.append(wstate(lon, lat, t, alt, gs, trk, rnd.uniform(-3, 3)))
            dtr = rnd.choice([1.0, 1.0, 1.0, 2.0, 5.0, 0.0, -3.0, 61.0])
            t += dtr; step = gs * max(dtr, 0.0) * rnd.choice([1.0, 1.0, 1.0, 30.0])
            lon += step * math.sin(trk) / (R * math.cos(lat)); lat += step * math.cos(trk) / R
            alt += rnd.choice([0.0, 5.0, -5.0, 20.0])
        head = "perf 1 %s %d %s" % (h(rnd.choice([15.0, 20.0, 30.0, 60.0, 100.0])), n, " ".join(sts))
    elif kind == 2:
        v, te, hc, hg, d = wgr_tokens().split()
        head = "perf 2 %s 0 %s %s %s %s" % (pol, h(rnd.choice([0.0, 1.0, 100.0, 600.0, rnd.uniform(0, 3000)])), h(rnd.choice([0.0, 0.0, 100.0, 300.0])), h(rnd.choice([0.0, -200.0, 300.0])), h(rnd.choice([0.0, 1000.0, 5000.0, 30000.0])))
    else: head = "perf 3"
    nq = rnd.randint(2, 6)
    print("%s %d %s" % (head, nq, " ".join(perfq() for _ in range(nq))))
NG = max(300, N // 2)
cnt = 0
while cnt < NG:
    ids = wscene_airspaces(2, 30)
    print("setgls %d" % rnd.choice([0, 1, 2, 3])); cnt += 1
    if rnd.random() < 0.6:
        k2 = rnd.choice([1, 3, 10])
        for _ in range(k2): print(make())
        print("optimise")
        print("setgls %d" % rnd.choice([0, 1, 2, 3])); cnt += 1
# --- covb: Zusatzaufrufe (SetRadioFrequency, SetDefaults, SetInvalid, SortHighest, TerrainHeight, Clear) ---
for _ in range(300):
    print("reset")
    print("circle 1 %s %s %s" % (gp(LON0, LAT0), h(3000.0), common()))
    print("amisc rfset 1 %d" % rnd.choice([0, 1, 118000, 121500, 136975, 137000, 999999, rnd.randint(0, 200000)]))
    print("amisc wcdef")
    print("amisc isinv %s %s %s" % (h(rnd.uniform(0, 1e4)), h(rnd.uniform(0, 100)), h(rnd.uniform(0, 1e4))))
    print("amisc shigh %s %s" % (altitude(), altitude()))
    print("amisc th %d" % rnd.choice([-32768, -30500, -30000, -29999, -1, 0, 1, 5000, 32767, rnd.randint(-32768, 32767)]))
    if rnd.random() < 0.5:
        print("amisc clrall")
        print("qall")
        print("optimise")
        print("qrange %s %s" % (point(), h(5000.0)))
        print("qinside %s" % point())
        print("qinsideac %s" % state())
        a = point(); print("qint %s %s" % (a, point()))
        a = point(); print("vint %s %s %d %s %s" % (a, point(), rnd.randint(0, 1), state(), perf()))
# ---- covd: Rand- und Zugriffsfaelle (Abdeckung 100 %) ----
for v in (-32768, -1, 0, 1, 100, 32767): print("mterr %d" % v)
for v in (-500, -30500, -9999): print("mterr %d" % v)
for v in (0, 1, 5, 4294967295 % 100000): print("mser %d" % v)
for v in (-1, 0, 1, 2, 3, 4, 5, 6, 7, 100, 255): print("mact %d" % v)
for v in (0, 100000, 117999, 118000, 118005, 136975, 137000, 137001, 150000): print("mrf %d" % v)
print("mwcfg")
for _ in range(4): print("msol %s %s %s %s" % (point(), h(rnd.choice([-1.0, 0.0, 5.0])), h(rnd.uniform(0, 3000)), h(rnd.choice([-1.0, 0.0, 12.0]))))
for _ in range(6):
    print("msort %s %s" % (altitude(), altitude()))
print("msort 1 %s 0 0 1 %s 0 0" % (h(100.0), h(100.0)))
print("mfd")
for _ in range(6):
    print("reset")
    ids = []
    for _k in range(rnd.randint(1, 4)): print(make()); ids.append(nid[0])
    print("optimise")
    for i in ids:
        print("msel %d %s" % (i, point()))
        print("msel %d %s" % (i, gp(*AS[i])))
        for khz in (0, 118000, 125000, 137000, 99999):
            print("msrf %d %d" % (i, khz))
    print("aclr")
    print("qall")
print("reset"); print("optimise"); print("qall"); print("aclr")
for q in ("qrange %s %s" % (point(), h(5000.0)), "qinside %s" % point(), "qinsideac %s" % state(), "qint %s %s" % (point(), point()),
          "vint %s %s 0 %s %s" % (point(), point(), state(), perf()), "filter %s 47 - %s %s" % (point(), h(-1.0), h(-1.0)),
          "soonest %s %s %s %s" % (state(), perf(), h(600.0), "0")):
    print(q)

# ---- covd: warn-Randfaelle, geschlossene Polygone, Beruehrung, Vorwahl-Vergleich, leere Besucher ----
def xcirc(i, cls, typ, act=255):
    cx, cy = center(); AS[i] = (cx, cy)
    return "circle %d %s %s %s %d %d %s %s %d" % (i, gp(cx, cy), h(rnd.choice([3000.0, 6000.0, 9000.0])), rnd.choice(NAMES), cls, typ, altitude(), altitude(), act)
for _ in range(max(60, N // 10)):
    print("reset")
    k = rnd.randint(3, 10)
    for _k in range(k): print(make())
    ids = list(range(nid[0] - k + 1, nid[0] + 1))
    for cls, typ in rnd.sample([(18, 0), (18, 3), (18, 18), (3, 0), (0, 3), (18, 1), (1, 18), (0, 0)], 3):
        nid[0] += 1; ids.append(nid[0]); print(xcirc(nid[0], cls, typ, rnd.choice([255, 255, 100, 101, 2, 6])))
    print("optimise")
    for i in rnd.sample(ids, max(1, len(ids) // 3)): print("setact %d %d" % (i, rnd.choice([0, 1, 2, 3, 4, 5, 6])))
    for _k in range(rnd.randint(1, 3)): wscene_warn(ids, True)
    if rnd.random() < 0.5: print("setacts %d" % rnd.choice([0, 3, 6]))
    wscene_warn(ids, True)
for _ in range(20):
    print("reset"); print("optimise")
    ops = ["u %s %d %d 0" % (wstate(LON0, LAT0, 100.0 * k, 1000.0, 30.0, 1.0, 0.0), rnd.randint(0, 1), rnd.choice([0, 1, 30])) for k in range(rnd.randint(1, 3))]
    print("warn %s %s %s %s %s %d %s" % (wcfg_tokens(True), wpol_tokens(), h(30.0), h(30.0), wstate(LON0, LAT0, 0.0, 1000.0, 30.0, 1.0, 0.0), len(ops), " ".join(ops)))
for _ in range(20):
    print("reset")
    nid[0] += 1; i = nid[0]; cx, cy = center(); AS[i] = (cx, cy)
    pts = [meters(cx, cy, 5000.0, a) for a in (0.0, 1.5, 3.0, 4.5)]
    pts = pts + [pts[0]]
    print("poly %d %d %d %s %s" % (i, rnd.randint(0, 1), len(pts), " ".join(gp(*q) for q in pts), common()))
    print("optimise"); print("info %d" % i); print("bbox %d" % i); print("qall")
    print("isect %d %s %s" % (i, gp(*meters(cx, cy, 9000.0, 0.2)), gp(*meters(cx, cy, 9000.0, 3.3))))
    print("inside %d %s" % (i, gp(cx, cy)))
for _ in range(30):
    print("reset")
    nid[0] += 1; i = nid[0]; cx, cy = center(); AS[i] = (cx, cy)
    r = rnd.uniform(1500, 15000)
    print("circle %d %s %s %s" % (i, gp(cx, cy), h(r), common()))
    print("optimise")
    for sg in (1.0, -1.0):
        for k in range(-20, 21):
            lat = cy + sg * r / R + k * 1.1102230246251565e-16
            print("isect %d %s %s" % (i, gp(cx - 0.01, lat), gp(cx + 0.01, lat)))
for _ in range(6):
    print("reset")
    nid[0] += 1; i = nid[0]; cx, cy = center(); AS[i] = (cx, cy)
    print("circle %d %s %s %s" % (i, gp(cx, cy), h(0.0), common()))
    print("optimise")
    print("isect %d %s %s" % (i, gp(cx - 0.01, cy), gp(cx + 0.01, cy)))
    print("isect %d %s %s" % (i, gp(cx + 0.01, cy), gp(cx - 0.01, cy)))
for _ in range(30):
    print("reset"); print(make()); print("optimise")
    i = nid[0]
    for _k in range(40):
        st = state(); loc = " ".join(st.split()[:2])
        print("icept %d %s %s %s %s" % (i, st, perf(), point(), loc))
for _ in range(40):
    print("reset"); print(make()); print("optimise")
    i = nid[0]; st = state(); loc = " ".join(st.split()[:2])
    print("icept %d %s %s %s %s" % (i, st, perf(), point(), loc))
    print("icept %d %s %s %s %s" % (i, st, perf(), loc, loc))
    print("icept %d %s %s %s %s" % (i, st, perf(), loc, point()))
    print("iceptto %d %s %s %s" % (i, st, loc, perf()))
    print("vemp %d %s %s" % (i, st, perf()))
for cl, kh, off in ((118025, 118025, -5), (118045, 118045, -25), (118030, 118030, -10), (118050, 118050, -30), (118025, 118025, -50), (136975, 136975, 5), (136975, 136975, 25), (118015, 118015, 5), (118040, 118040, 5), (118015, 118015, 30)):
    print("rf %d %d 118 25 %s" % (kh, off, h(118.025)))
print("reset")
print("circle 1 %s %s %s %d %d %s %s 255" % (gp(LON0, LAT0), h(3000.0), "AB\0C", 3, 3, altitude(), altitude()))
print("circle 2 %s %s %s %d %d %s %s 255" % (gp(LON0, LAT0), h(3000.0), "ab", 3, 3, altitude(), altitude()))
print("optimise")
for pr in ("AB", "ab", "ABC", "AB\0", "AB\0D", "AB\0C", "A\0", "\0", "ABCD", "b"):
    for i in (1, 2): print("prefix %d %s" % (i, pr))
print("filter %s 47 AB\0Z %s %s" % (point(), h(-1.0), h(-1.0)))

# ===== grz2: Konfigurations-Grenzwerte engine_airspace (eigener Zufallsstrom 70932) =====
# Grenzwerte jenseits des UI-/Profilbereichs: Warnzeit/Warnabstand, Hoehen 0/-0.0/+-1e9/1e300,
# AltitudeReference 0/1/2, Klassen/Typen 0..46 (47 schaltet den Filter ab), Radius 0 und riesig,
# entartete 3-Punkt-Polygone sowie Schnitt-/Naehefragen an der Grenze.
# Bewusst nicht enthalten (Original bricht ab oder UB): Klassen/Typen >=47 im Warnfilter
# (AirspaceWarningConfig.hpp:33, assert), Polygone <3 Punkte (AirspacePolygon.cpp:13), Radius >=1e12
# (double->int ausserhalb int, UB:
# iround in Math/Util.hpp:15 via ProjectRangeFloat = EarthDistanceToAngle(range)*57296; ab ca. 2.4e11),
# Radius >=1e20 (Referenz-Treiber terminiert nicht, Zeitlimit). AltitudeReference ist nur 0..2:
# der Parser setzt ausschliesslich AGL/MSL/STD (AirspaceParser.cpp:415-464). rnd3 beruehrt die alte Ausgabe nicht.
rnd3 = random.Random(70932)
GID = [0]
GH = [0.0, -0.0, 1.0, -1.0, 5e-324, -5e-324, 1e-300, -1e-300, 100.0, -100.0,
      1000.0, -1000.0, 1e9, -1e9, 1e300, -1e300]
GR = [0.0, -0.0, 5e-324, 1e-300, 1.0, -1.0, 1e9, -1e9, 1e11, -1e11]
GUMAX = 4294967295
def g_hv(): return rnd3.choice(GH)
def g_alt_tokens(ref=None, a=None, fl=None, agl=None):
    r = rnd3.choice([0, 1, 2]) if ref is None else ref
    return "%d %s %s %s" % (r, h(g_hv() if a is None else a),
                            h(g_hv() if fl is None else fl),
                            h(g_hv() if agl is None else agl))
def g_point():
    return gp(LON0 + rnd3.uniform(-0.01, 0.01), LAT0 + rnd3.uniform(-0.01, 0.01))
def g_state():
    return "%s %s %s %s" % (g_point(), h(rnd3.choice([g_hv(), 1000.0])),
                            h(rnd3.choice([g_hv(), 0.0])), h(rnd3.choice([0.0, -0.0, 0.5, 1.0])))
def g_fstate():
    return "%s %s %s %s %s %s %s %s" % (g_point(), h(rnd3.choice([g_hv(), 1000.0])),
        h(rnd3.choice([g_hv(), 0.0])), h(rnd3.choice([0.0, 1.0])),
        h(rnd3.choice([0.0, 3600.0, 1e9])), h(rnd3.choice([0.0, -0.0, 30.0, 100.0])),
        h(rnd3.choice([0.0, -0.0, 1.0, 1e9])), h(rnd3.choice([0.0, -0.0, -1.0, 1e9])))
def g_perf():
    return " ".join(h(x) for x in (rnd3.choice([0.0, -0.0, 0.001, 1e9, -1e9]),
        rnd3.choice([0.0, -0.0, 30.0, -1.0, 1e9, -1e9]),
        rnd3.choice([0.0, -0.0, 2.0, -1.0, 1e9, -1e9]),
        rnd3.choice([0.0, -0.0, 2.0, -1.0, 1e9, -1e9]),
        rnd3.choice([0.0, -0.0, 10.0, -1.0, 1e9, -1e9]),
        rnd3.choice([0.0, -0.0, 30.0, -1.0, 1e9, -1e9])))
def g_perf_sane():
    return " ".join(h(x) for x in (0.0, 30.0, 2.0, 2.0, 10.0, 30.0))
def g_pred():
    k = rnd3.choice([0, 1, 2, 3, 4])
    if k == 0: return "0"
    if k == 1: return "1 %s %s" % (h(g_hv()), h(g_hv()))
    if k == 2: return "2 %s %s" % (gp(LON0, LAT0), h(g_hv()))
    if k == 3: return "3 %s %s %s %s %s %s" % (h(g_hv()), h(g_hv()), gp(LON0, LAT0), h(g_hv()), gp(LON0, LAT0), h(g_hv()))
    return "4 %s %s %s %s" % (h(g_hv()), h(g_hv()), gp(LON0, LAT0), h(g_hv()))
def g_common(cls=None, typ=None, days=None, b=None, t=None):
    return "%s %d %d %s %s %s" % (rnd3.choice(["A", "Alpha", "TMA1", "ED-R1"]),
        rnd3.randrange(47) if cls is None else cls,
        rnd3.randrange(47) if typ is None else typ,
        g_alt_tokens() if b is None else b,
        g_alt_tokens() if t is None else t,
        rnd3.choice([255, 0, 1, 2, 6, 100, 101]) if days is None else days)
def g_reset():
    GID[0] = 0
    print("reset")
def g_circle(cx, cy, r, cls=None, typ=None, days=None, b=None, t=None):
    GID[0] += 1
    print("circle %d %s %s %s" % (GID[0], gp(cx, cy), h(r), g_common(cls, typ, days, b, t)))
    return GID[0]
def g_poly(pts, convex=0, cls=None, typ=None, days=None, b=None, t=None):
    GID[0] += 1
    print("poly %d %d %d %s %s" % (GID[0], convex, len(pts),
        " ".join(gp(*p) for p in pts), g_common(cls, typ, days, b, t)))
    return GID[0]
def g_queries(i, cx, cy):
    print("info %d" % i)
    print("bbox %d" % i)
    print("clr %d" % i)
    print("inside %d %s" % (i, gp(cx, cy)))
    print("inside %d %s" % (i, gp(cx + 0.01, cy + 0.01)))
    print("insideac %d %s" % (i, g_state()))
    print("closest %d %s" % (i, gp(cx + 0.01, cy + 0.005)))
    print("closest %d %s" % (i, gp(cx, cy)))
    print("isect %d %s %s" % (i, gp(cx - 0.01, cy), gp(cx + 0.01, cy)))
    print("isect %d %s %s" % (i, gp(cx, cy), gp(cx + 0.01, cy + 0.01)))
    print("qrange %s %s" % (gp(cx, cy), h(rnd3.choice([0.0, -0.0, 1.0, -1.0, 1e9, 1e11]))))
    print("qinside %s" % gp(cx, cy))
    print("qinsideac %s" % g_state())
    print("qint %s %s" % (gp(cx - 0.01, cy), gp(cx + 0.01, cy)))
    print("vint %s %s 0 %s %s" % (gp(cx - 0.01, cy), gp(cx + 0.01, cy), g_state(), g_perf()))
    print("predchk %d %s" % (i, g_pred()))
    print("alt %d %s %s" % (i, g_state(), h(rnd3.choice([0.0, -0.0, 100.0, -1e9, 1e9]))))

# ---- A: Kreisradius 0, -0.0, winzig, riesig (bis 1e11; 1e12+ ist UB, siehe Kopf) ----
for r in GR:
    g_reset()
    i = g_circle(LON0 + 0.002, LAT0 + 0.002, r)
    print("optimise")
    g_queries(i, LON0 + 0.002, LAT0 + 0.002)
    print("setgl %d %s" % (i, h(g_hv())))
    print("setfl %d %s" % (i, h(rnd3.choice([0.0, -0.0, 1013.25, 1e9, 1e-300]))))
    print("setfls %s" % h(rnd3.choice([0.0, -0.0, 1013.25, 1e9, 1e-300])))
    print("setacts %d" % rnd3.choice([255, 0, 1, 2, 6, 100, 101]))
    print("info %d" % i)
    print("alt %d %s %s" % (i, g_state(), h(g_hv())))

# ---- B: Polygone mit 3 Punkten, geschlossen, kollinear, doppelt, entartet ----
cx0, cy0 = LON0 + 0.003, LAT0 + 0.003
gpolys = [
    [meters(cx0, cy0, 3000.0, a) for a in (0.0, 2.0944, 4.1888)],
    [(cx0, cy0), (cx0 + 0.001, cy0), (cx0 + 0.002, cy0)],
    [(cx0, cy0)] * 3,
    [(cx0, cy0), (cx0, cy0), (cx0 + 0.002, cy0)],
    [(cx0, cy0), (cx0 + 0.002, cy0), (cx0, cy0)],
    [(cx0, cy0), (cx0 + 1e-12, cy0), (cx0, cy0 + 1e-12)],
    [(cx0, cy0), (cx0 + 1.0, cy0), (cx0, cy0 + 1.0)],
    [meters(cx0, cy0, 3000.0, a) for a in (0.0, 1.5708, 3.1416, 0.0)],
]
for pts in gpolys:
    g_reset()
    i = g_poly(pts, convex=0)
    print("optimise")
    g_queries(i, cx0, cy0)
for pts, cv in [(gpolys[0], 1), (gpolys[7], 1)]:
    g_reset()
    i = g_poly(pts, convex=cv)
    print("optimise")
    g_queries(i, cx0, cy0)

# ---- C: AltitudeReference und Hoehen (0, -0.0, +-1e9, 1e300, winzig) ----
GAV = [0.0, -0.0, 1e9, -1e9, 1e300, -1e300, 1e-300, 5e-324, 1000.0, -1000.0]
for ref in (0, 1, 2):
    for a in GAV:
        g_reset()
        i = g_circle(LON0 + 0.002, LAT0 + 0.002, rnd3.choice([0.0, 4000.0, 1e9]),
                     b=g_alt_tokens(ref, a, a, a), t=g_alt_tokens(ref, a, a, a))
        print("optimise")
        print("info %d" % i)
        print("alt %d %s %s" % (i, g_state(), h(rnd3.choice([0.0, -0.0, 1e9, -1e9]))))
        print("insideac %d %s" % (i, g_state()))
        print("setgl %d %s" % (i, h(rnd3.choice([0.0, -0.0, 1e9, -1e9, 1e300, -1e300]))))
        print("setfl %d %s" % (i, h(rnd3.choice([0.0, -0.0, 1013.25, 1e9, 1e-300]))))
        print("info %d" % i)
        print("alt %d %s %s" % (i, g_state(), h(g_hv())))
        print("setgls %d" % rnd3.choice([0, 1, 2, 3]))
        print("info %d" % i)
for br, tr in ((0, 1), (1, 0), (0, 2), (2, 0), (1, 2), (2, 1)):
    g_reset()
    i = g_circle(LON0 + 0.002, LAT0 + 0.002, 4000.0,
                 b=g_alt_tokens(br, rnd3.choice(GAV), rnd3.choice(GAV), rnd3.choice(GAV)),
                 t=g_alt_tokens(tr, rnd3.choice(GAV), rnd3.choice(GAV), rnd3.choice(GAV)))
    print("optimise")
    print("info %d" % i)
    print("alt %d %s %s" % (i, g_state(), h(rnd3.choice([0.0, -0.0, 1e9, -1e9]))))
    print("setgls %d" % rnd3.choice([0, 1, 2, 3]))
    print("info %d" % i)
for a in GH:
    for b in (0.0, -0.0, 1e9, -1e9):
        print("msort %d %s %s %s %d %s %s %s" % (rnd3.choice([0, 1, 2]), h(a), h(g_hv()), h(g_hv()),
            rnd3.choice([0, 1, 2]), h(b), h(g_hv()), h(g_hv())))

# ---- D: Klassen- und Typgrenzen 0..46 (47 = Filter aus) ----
g_reset()
ids = []
for c in range(47):
    ids.append(g_circle(LON0 + 0.0008 * (c % 8), LAT0 + 0.0008 * (c // 8), rnd3.choice([0.0, 3000.0, 1e9]),
                        cls=c, typ=rnd3.choice([0, 1, 46]), days=rnd3.choice([255, 0, 100, 101])))
print("optimise")
for i in ids:
    print("info %d" % i)
    print("filter %s %d - %s %s" % (g_point(), rnd3.choice([47, 0, 1, 46]), h(rnd3.choice([-1.0, 0.0, 3.0])), h(rnd3.choice([-1.0, 0.0, 1e9]))))
    print("predchk %d %s" % (i, g_pred()))
    print("inside %d %s" % (i, g_point()))
g_reset()
ids = []
for t in range(47):
    ids.append(g_circle(LON0 + 0.0008 * (t % 8), LAT0 + 0.0008 * (t // 8), rnd3.choice([0.0, 3000.0, 1e9]),
                        cls=18, typ=t, days=rnd3.choice([255, 0, 100, 101])))
print("optimise")
for i in ids:
    print("info %d" % i)
    print("filter %s %d - %s %s" % (g_point(), rnd3.choice([47, 2, 18, 46]), h(rnd3.choice([-1.0, 0.0, 3.0])), h(rnd3.choice([-1.0, 0.0, 1e9]))))
    print("inside %d %s" % (i, g_point()))

# ---- E: Warnzeit, Warnabstand, Quittungszeit, Klassenbits an den Grenzen ----
def g_wcfg(wt=30, ack=30, margin=100, mode='alt'):
    bits = []
    for k in range(47):
        if mode == 'all': v = True
        elif mode == 'none': v = False
        elif mode == 'alt': v = (k % 2 == 0)
        elif mode == 'exact': v = (k == (wt % 47))
        else: v = rnd3.random() < 0.5
        bits.append('1' if v else '0')
    return "%d %d %d %d %s" % (wt, rnd3.choice([0, 1]), ack, margin, "".join(bits))
def g_wpol():
    inv = rnd3.choice([0, 0, 0, 0, 1])
    return "%d %s %s %s" % (inv, h(rnd3.choice([0.0, 0.0, 5.2, 10.0])),
        h(rnd3.choice([1.0, 0.999999, 1e-9])), h(rnd3.choice([0.0, 1.0, 1e9])))
def g_wgr():
    return "%d %s %s %s %s" % (rnd3.choice([0, 1, 2, 3]), h(rnd3.choice([0.0, -0.0, 1e9, -1e9])),
        h(g_hv()), h(g_hv()), h(rnd3.choice([0.0, -0.0, 1000.0, 1e9, 1e300])))
def g_uop(ids):
    if rnd3.random() < 0.5:
        ts = "1 %d %s %s" % (rnd3.choice([0, 1]), g_point(), g_wgr())
    else:
        ts = "0"
    return "u %s %d %d %s" % (g_fstate(), rnd3.choice([0, 1]), rnd3.choice([0, 1, 29, 30, 31, 60, GUMAX]), ts)
def g_warn_scene(cfg, ptg, ptf, nops=3):
    g_reset()
    ids = []
    for _ in range(rnd3.randint(1, 4)):
        ids.append(g_circle(LON0 + rnd3.uniform(-0.005, 0.005), LAT0 + rnd3.uniform(-0.005, 0.005),
                            rnd3.choice([0.0, -0.0, 500.0, 1e9]), cls=rnd3.randrange(47), typ=rnd3.randrange(47)))
    print("optimise")
    ops = []
    for _ in range(nops):
        r = rnd3.random()
        if r < 0.55: ops.append(g_uop(ids))
        elif r < 0.65: ops.append("ack %d" % rnd3.choice(ids))
        elif r < 0.72: ops.append("ackw %d %d" % (rnd3.choice(ids), rnd3.choice([0, 1])))
        elif r < 0.79: ops.append("acki %d %d" % (rnd3.choice(ids), rnd3.choice([0, 1])))
        elif r < 0.86: ops.append("ackd %d %d" % (rnd3.choice(ids), rnd3.choice([0, 1])))
        elif r < 0.89: ops.append("acka")
        elif r < 0.92: ops.append("clear")
        elif r < 0.96: ops.append("cfg %s" % g_wcfg(wt=rnd3.choice([0, 1, 10, 25, 26, 30, 60, GUMAX]),
                                                    ack=rnd3.choice([0, 1, 30, GUMAX]),
                                                    margin=rnd3.choice([0, 1, 100, 1000, GUMAX]),
                                                    mode=rnd3.choice(['all', 'none', 'alt', 'exact', 'rand'])))
        elif r < 0.98: ops.append("ptg %s" % h(rnd3.choice([0.0, -0.0, 26.0, 1e9, -1e9])))
        else: ops.append("ptf %s" % h(rnd3.choice([0.0, -0.0, 26.0, 1e9, -1e9])))
    print("warn %s %s %s %s %s %d %s" % (cfg, g_wpol(), h(ptg), h(ptf), g_fstate(), len(ops), " ".join(ops)))
for wt in (0, 1, 10, 25, 26, 30, 60, GUMAX):
    for j, (ack, margin, mode) in enumerate(((0, 0, 'none'), (1, 1, 'all'), (30, 1000, 'alt'), (GUMAX, GUMAX, 'exact'))):
        cfg = g_wcfg(wt=wt, ack=ack, margin=margin, mode=mode)
        g_warn_scene(cfg, rnd3.choice([0.0, -0.0, 26.0, 1e9, -1e9]), rnd3.choice([0.0, -0.0, 26.0, 1e9, -1e9]), rnd3.randint(2, 5))
for _ in range(40):
    cfg = g_wcfg(wt=rnd3.choice([0, 1, 10, 25, 26, 30, 60, GUMAX]),
                 ack=rnd3.choice([0, 1, 30, GUMAX]), margin=rnd3.choice([0, 1, 100, 1000, GUMAX]),
                 mode=rnd3.choice(['all', 'none', 'alt', 'exact', 'rand']))
    g_warn_scene(cfg, rnd3.choice([0.0, -0.0, 26.0, 1e9, -1e9]), rnd3.choice([0.0, -0.0, 26.0, 1e9, -1e9]), rnd3.randint(1, 6))

# ---- F: sync, filter, soonest, isort, qrange an der Grenze ----
for _ in range(30):
    g_reset()
    ids = []
    for _ in range(rnd3.randint(1, 4)):
        ids.append(g_circle(LON0 + rnd3.uniform(-0.003, 0.003), LAT0 + rnd3.uniform(-0.003, 0.003),
                            rnd3.choice([0.0, -0.0, 1000.0, 1e9]), cls=rnd3.randrange(47), typ=rnd3.randrange(47)))
    print("optimise")
    for _ in range(rnd3.randint(2, 5)):
        print("sync %s %s %s" % (g_point(), h(rnd3.choice([0.0, -0.0, 1.0, -1.0, 1e9, 1e11])), g_pred()))
        print("filter %s %d %s %s %s" % (g_point(), rnd3.choice([47, 0, 1, 4, 12, 26, 45, 46]),
            rnd3.choice(["-", "A", "a", "TMA", "Z"]), h(rnd3.choice([-1.0, 0.0, -0.0, 1.0, 3.0, 1e9, -1e9])),
            h(rnd3.choice([-1.0, 0.0, -0.0, 1.0, 1e9, -1e9]))))
        print("soonest %s %s %s %s" % (g_state(), g_perf_sane(),
            h(rnd3.choice([0.0, -0.0, 1.0, 600.0, 1e6, 1e9])), g_pred()))
        i = rnd3.choice(ids)
        cnt = rnd3.choice([0, 1, 2, 3, 5])
        print("isort %d %s %d %s" % (i, g_point(), cnt,
            " ".join("%s %s" % (h(rnd3.choice([-1.0, 0.0, -0.0, 1e9, -1e9])), g_point()) for _ in range(cnt))))
        print("qrange %s %s" % (g_point(), h(rnd3.choice([0.0, -0.0, 1.0, -1.0, 1e9, 1e11]))))

# ---- G: Leistungsgrenzen, globale Konfiguration, Aktivitaet ----
for _ in range(20):
    g_reset()
    i = g_circle(LON0, LAT0, rnd3.choice([0.0, 4000.0, 1e9]), cls=rnd3.randrange(47), typ=rnd3.randrange(47),
                 days=rnd3.choice([0, 1, 2, 6, 100, 101, 255]))
    print("optimise")
    for _ in range(rnd3.randint(2, 5)):
        d = h(rnd3.choice([0.0, -0.0, 1.0, -1.0, 1e9, -1e9]))
        dh = h(rnd3.choice([0.0, -0.0, 1.0, -1.0, 1e9, -1e9]))
        alt = h(rnd3.choice([0.0, -0.0, 1000.0, 1e9, -1e9]))
        print("pgen %s %s %s" % (g_perf(), d, dh))
        print("pvert %s %s %s %s %s" % (g_perf(), d, alt, h(rnd3.choice([0.0, -0.0, 1e9, -1e9])), h(rnd3.choice([0.0, -0.0, 1e9, -1e9]))))
        print("phor %s %s %s %s %s" % (g_perf(), d, h(rnd3.choice([0.0, -0.0, 1e9, -1e9])), alt, dh))
    print("setfls %s" % h(rnd3.choice([0.0, -0.0, 1e-300, 1013.25, 1e9, 1e300])))
    print("setacts %d" % rnd3.choice([0, 255, 100, 101, 1, 2, 3, 6, 7, 127, 128]))
    print("info %d" % i)
    print("alt %d %s %s" % (i, g_state(), h(rnd3.choice([0.0, -0.0, 100.0, 1e9, -1e9]))))
    print("qall")
