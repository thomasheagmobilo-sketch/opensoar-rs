#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-2.0-or-later
# Erzeugt Befehlsfolgen fuer drv_route (Differenztest Engine/Route). Aufruf: gen_route.py [anzahl] [startwert]
# Szenen: synthetisches Gelaende (tmap), Gelaende-Abfragen (th/tfi/tgi), RoutePolar/RoutePolars, ReachFan,
# TerrainRoute/AirspaceRoute Solve.
import math, random, struct, sys
N = int(sys.argv[1]) if len(sys.argv) > 1 else 2000
rnd = random.Random(int(sys.argv[2]) if len(sys.argv) > 2 else 20261130)
def h(x): return struct.pack('>d', float(x)).hex()
def gp(lon, lat): return "%s %s" % (h(lon), h(lat))
R = math.radians
SC = {'lon': (8.0, 9.0), 'lat': (47.0, 48.0)}
class Map:
    pass
def new_map():
    m = Map()
    m.size = rnd.choice([(64, 64), (128, 96), (128, 128), (160, 128), (96, 96)])
    ts = rnd.choice([(32, 32), (32, 16), (16, 16), (32, 32), (16, 32)])
    while m.size[0] % ts[0] or m.size[1] % ts[1]:
        ts = (32, 32)
        if m.size[0] % 32 or m.size[1] % 32: m.size = (128, 128)
    m.ts = ts
    nt = (m.size[0] // ts[0]) * (m.size[1] // ts[1])
    full = (1 << min(nt, 31)) - 1
    m.mask = rnd.choice([full, full, full, rnd.getrandbits(min(nt, 31)) | rnd.getrandbits(min(nt, 31)), 0]) & 0x7fffffff
    m.mode = rnd.choice([0, 0, 1, 2, 3])
    span = rnd.choice([0.1, 0.15, 0.2, 0.25, 0.4, 0.6, 1.0])
    m.lon0 = rnd.choice([8.0, 8.25, 7.5]); m.lat0 = rnd.choice([47.0, 47.25, 46.5])
    m.lon1 = m.lon0 + span; m.lat1 = m.lat0 + span * rnd.choice([0.75, 1.0])
    if rnd.random() < 0.15: m.lon0, m.lon1 = m.lon1, m.lon0
    if rnd.random() < 0.15: m.lat0, m.lat1 = m.lat1, m.lat0
    # 03.12. fix1: Grenzen mit -0.0/+0.0 (std::min/std::max waehlen bei Gleichheit den ersten Wert)
    if rnd.random() < 0.06:
        m.lon0, m.lon1 = rnd.choice([(-0.0, 0.0), (0.0, -0.0)]); m.lat0 = rnd.choice([47.0, 47.25]); m.lat1 = m.lat0 + 0.2
    elif rnd.random() < 0.06:
        m.lat0, m.lat1 = rnd.choice([(-0.0, 0.0), (0.0, -0.0)]); m.lon0 = rnd.choice([8.0, 8.25]); m.lon1 = m.lon0 + 0.2
    return m
def tmap_line(m):
    t = "tmap %d %d %d %d %d %d %s %s %s %s" % (m.size[0], m.size[1], m.ts[0], m.ts[1], m.mask, m.mode,
                                                  h(m.lon0), h(m.lon1), h(m.lat0), h(m.lat1))
    if 0.0 in (m.lon0, m.lon1, m.lat0, m.lat1) and m.lon0 == m.lon1 == 0.0 or m.lat0 == m.lat1 == 0.0:
        t += "\nrmisc 0 0 0 0 0 0 0"   # fix1: gibt GetBounds aus (west/east/nord/sued bitgenau)
    return t
def pt(m, grid=False, outside=0.05):
    lo, hi = min(m.lon0, m.lon1), max(m.lon0, m.lon1); la, lb = min(m.lat0, m.lat1), max(m.lat0, m.lat1)
    if rnd.random() < outside:
        return gp(R(rnd.uniform(lo - 0.2, hi + 0.2)), R(rnd.uniform(la - 0.2, lb + 0.2)))
    if grid or rnd.random() < 0.25:
        g = rnd.randint(0, 8)
        return gp(R(lo + (hi - lo) * g / 8.0), R(la + (lb - la) * rnd.randint(0, 8) / 8.0))
    return gp(R(rnd.uniform(lo, hi)), R(rnd.uniform(la, lb)))
def ptn(m, centre, rad_deg):
    return gp(R(centre[0] + rnd.uniform(-rad_deg, rad_deg)), R(centre[1] + rnd.uniform(-rad_deg, rad_deg)))
def ctx_line():
    mc = rnd.choice([0.0, 0.5, 1.0, 1.5, 2.0, 3.0, rnd.uniform(0, 4)])
    bugs = rnd.choice([1.0, 1.0, 0.95, 0.9])
    ballast = rnd.choice([0.0, 0.0, 0.3, 1.0])
    smc = rnd.choice([0.0, mc, mc, rnd.uniform(0, 3)])
    wind = (rnd.uniform(0, 6.3), rnd.choice([0.0, 0.0, 5.0, 10.0, rnd.uniform(0, 25), rnd.uniform(0, 25), rnd.uniform(25, 60), 40.0, 80.0]))
    mode = rnd.choice([0, 1, 1, 2, 3, 3])
    return "%d %s %s %s %s %s %s %d %d %d %s %d %d" % (
        rnd.choice([0, 1]), h(mc), h(bugs), h(ballast), h(smc), h(wind[0]), h(wind[1]),
        mode, rnd.choice([0, 1, 1]), rnd.choice([0, 0, 1]), h(rnd.choice([0.0, 150.0, 300.0, 100.0, rnd.uniform(0, 500)])),
        rnd.choice([0, 1, 1, 2]), rnd.choice([0, 1, 1]))
def alt(lo=200, hi=3500):
    return rnd.choice([rnd.randint(lo, hi), rnd.randint(lo, hi), 500, 1000, 1500, 2000, 2500, 3000])
def hmin(): return rnd.choice([0, 0, 200, 400, 600, 800, rnd.randint(0, 1200)])
def hceil(): return rnd.choice([0, 0, 3000, 3500, 4000, 2500, rnd.randint(1000, 5000)])

lines = []
def rpolar():
    lines.append("rpolar %d %s %s %s %s %s %d" % (rnd.choice([0, 1]),
        h(rnd.choice([0.0, 0.5, 1.0, 2.0, 3.0, rnd.uniform(0, 4)])), h(rnd.choice([1.0, 0.95, 0.9])),
        h(rnd.choice([0.0, 0.5, 1.0])), h(rnd.uniform(0, 6.3)),
        h(rnd.choice([0.0, 0.0, 3.0, 10.0, 20.0, 30.0, rnd.uniform(0, 40)])), rnd.choice([0, 1])))
def rpolars(m):
    nq = rnd.randint(2, 5)
    q = []
    for _ in range(nq):
        x1, y1 = rnd.randint(-3000, 3000), rnd.randint(-3000, 3000)
        if rnd.random() < 0.3:
            dx, dy = rnd.choice([(1, 0), (1000, 0), (0, 1000), (-1000, 1000), (700, 700), (3, 4), (-2000, 0)])
        else:
            dx, dy = rnd.randint(-4000, 4000), rnd.randint(-4000, 4000)
            if dx == 0 and dy == 0: dx = 1
        q.append("%d %d %d %d %d %d" % (x1, y1, alt(), x1 + dx, y1 + dy, alt()))
    lines.append("rpolars %s %d %d %d %s %d %s" % (ctx_line(), hmin(), rnd.choice([0, 1500, 2500, 3000]), rnd.choice([0, 3000, 3500, 4500]),
                 pt(m, outside=0), nq, " ".join(q)))
def box(m):
    lo, hi = min(m.lon0, m.lon1), max(m.lon0, m.lon1); la, lb = min(m.lat0, m.lat1), max(m.lat0, m.lat1)
    a = (rnd.uniform(lo - .1, hi + .1), rnd.uniform(lo - .1, hi + .1)); b = (rnd.uniform(la - .1, lb + .1), rnd.uniform(la - .1, lb + .1))
    return "%s %s %s %s" % (h(R(a[0])), h(R(a[1])), h(R(b[0])), h(R(b[1])))
def reach(m):
    nd = rnd.randint(2, 6)
    ds = " ".join("%s %d" % (pt(m, outside=0.1), alt(0, 2500)) for _ in range(nd))
    lines.append("reach %s %d %s %d %d %d %d %d %s %s" % (ctx_line(), hmin(), pt(m, outside=0.02), alt(800, 3500), hceil(),
                 rnd.choice([0, 1, 1, 1, 1, 2]), rnd.choice([0, 1]), nd, ds, box(m)))
def route_line(kind, m, near=True):
    c = [m.lon0 + m.lon1, m.lat0 + m.lat1]
    c = (c[0] / 2, c[1] / 2)
    sp = abs(m.lon1 - m.lon0) * 0.4
    o = ptn(m, c, sp); d = ptn(m, c, sp)
    return "%s %s %d %s %d %d %d %d" % (kind, ctx_line() if False else ctx_line(), hmin(), o, alt(300, 3500), 0, 0, 0)

def tr(m, kind):
    c = ((m.lon0 + m.lon1) / 2, (m.lat0 + m.lat1) / 2)
    sp = abs(m.lon1 - m.lon0) * rnd.choice([0.2, 0.35, 0.45])
    o = ptn(m, c, sp)
    d = o if rnd.random() < 0.03 else ptn(m, c, sp)
    cond = rnd.choice([0, 0, 2, 3, 5])
    if rnd.random() < 0.6:
        oa, da, hm = rnd.randint(600, 1700), rnd.randint(250, 1000), rnd.choice([0, 0, 300])
    else:
        oa, da, hm = alt(500, 3500), alt(300, 3000), hmin()
    lines.append("%s %s %d %s %d %s %d %d %d %d" % (kind, ctx_line(), hm, o, oa, d, da, hceil(), cond, rnd.choice([0, 0, 0, 1, 2, 3])))

AC = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 15, 20, 30]
def altair(lo, hi):
    ref = rnd.choice([0, 1, 1, 1, 2])
    a = rnd.choice([0, 300, 1000, 1500, 2500, rnd.randint(lo, hi)]); fl = 0.0; agl = 0.0
    if ref == 2: fl = rnd.choice([45, 65, 95, 100, 195])
    if ref == 0: agl = rnd.choice([0, 100, 300, 600])
    return "%d %s %s %s" % (ref, h(a), h(fl), h(agl))
def airspaces(m, n):
    lines.append("areset")
    c = ((m.lon0 + m.lon1) / 2, (m.lat0 + m.lat1) / 2)
    sp = abs(m.lon1 - m.lon0) * 0.35
    for i in range(n):
        cx, cy = c[0] + rnd.uniform(-sp, sp), c[1] + rnd.uniform(-sp, sp)
        base = altair(0, 1500); top = "1 %s %s %s" % (h(rnd.choice([2000, 3000, 4000, rnd.randint(1500, 4500)])), h(0.0), h(0.0))
        common = "N%d %d %d %s %s %d" % (i, rnd.choice(AC), rnd.choice(AC), base, top, rnd.choice([100, 100, 101, 0, 3]))
        if rnd.random() < 0.5:
            lines.append("acircle %s %s %s" % (gp(R(cx), R(cy)), h(rnd.uniform(1000, sp * 111000 * 0.8)), common))
        else:
            k = rnd.randint(3, 6); r = rnd.uniform(1500, sp * 111000 * 0.9); a0 = rnd.uniform(0, 6.28)
            pts = []
            for j in range(k):
                a = a0 + 2 * math.pi * j / k + rnd.uniform(-0.3, 0.3)
                rr = r * rnd.uniform(0.6, 1.0)
                pts.append(gp(R(cx + rr * math.cos(a) / 111000 / math.cos(R(cy))), R(cy + rr * math.sin(a) / 111000)))
            lines.append("apoly %d %s %s" % (k, " ".join(pts), common))
    lines.append("aopt")
def th(m): lines.append("th %s" % pt(m))
def tfi(m):
    ho = rnd.choice([0, 500, 1000, 1500, 2500, rnd.randint(-100, 3000)]); hd = rnd.choice([0, 500, 1000, 1500, 2500, rnd.randint(-100, 3000)])
    lines.append("tfi %s %d %s %d %d %d %d" % (pt(m), ho, pt(m), hd, rnd.choice([0, 100, 1000, rnd.randint(0, 2000)]),
                 rnd.choice([0, 3000, 5000]), rnd.choice([0, 100, 150, 300])))
def tgi(m):
    lines.append("tgi %s %d %d %s %d" % (pt(m), rnd.choice([1000, 1500, 2000, 3000, rnd.randint(300, 4000)]),
                 rnd.choice([0, 500, 1000, 2000, 3000, rnd.randint(0, 5000)]), pt(m), rnd.choice([0, 200, 600, rnd.randint(0, 1200)])))

weights = [("th", 10), ("tfi", 10), ("tgi", 10), ("rpolar", 10), ("rpolars", 10), ("reach", 12), ("troute", 11), ("aroute", 11)]
total = sum(w for _, w in weights)
per = {k: max(800 if k in ("troute", "aroute") else 250, N * w // total) for k, w in weights}
m = new_map(); lines.append(tmap_line(m))
sc = {k: 0 for k, _ in weights}
order = []
for k, _ in weights:
    order += [k] * per[k]
rnd.shuffle(order)
i = 0
for k in order:
    i += 1
    if i % 25 == 0:
        m = new_map(); lines.append(tmap_line(m))
        if rnd.random() < 0.08: lines.append("tmap none")
    if k == "th": th(m)
    elif k == "tfi": tfi(m)
    elif k == "tgi": tgi(m)
    elif k == "rpolar": rpolar()
    elif k == "rpolars": rpolars(m)
    elif k == "reach": reach(m)
    elif k == "troute": tr(m, "troute")
    elif k == "aroute":
        if sc[k] % 6 == 0: airspaces(m, rnd.randint(2, 9))
        tr(m, "aroute")
    sc[k] += 1
# covd: ReachResult-Methoden (direct==0 mit Delta >= 10 wird vom Treiber nicht aufgerufen: Division durch 0 im Original)
for _ in range(300):
    dr = rnd.choice([0, 1, 5, 9, 10, 100, -50, 1000, rnd.randint(-3000, 3000)])
    tr_ = rnd.choice([0, dr, dr + 5, dr - 5, dr + 10, dr - 10, dr + 100, dr * 2, -dr, rnd.randint(-3000, 3000)])
    lines.append("rres %d %d %d %d" % (dr, tr_, rnd.choice([0, 1, 1, 1, 2]), rnd.choice([0, 1, -1, 100, -250, rnd.randint(-5000, 5000)])))
for _ in range(60):
    nn = rnd.choice([0, 1, 5, 63, 64, 65, 70, rnd.randint(0, 100)])
    pts = " ".join("%s %s %d" % (h(rnd.uniform(0, 20)), h(rnd.uniform(40, 50)), rnd.randint(-100, 4000)) for _ in range(nn))
    lines.append("rmisc %d %s%s%d %d %d %d %d %d" % (nn, pts, " " if nn else "", rnd.randint(-500, 500), rnd.randint(-500, 500), rnd.randint(0, 3000), rnd.randint(-500, 500), rnd.randint(-500, 500), rnd.randint(0, 3000)))
# covd2: tgi am Wasserpixel (h_int==0), AirspaceRoute::SolveReach
for _ in range(400):
    mm = new_map()
    if rnd.random() < 0.8: mm.mode = rnd.choice([2, 3, 2])
    lines.append(tmap_line(mm))
    for _ in range(3):
        lines.append("tgi %s %d %d %s %d" % (pt(mm, grid=True, outside=0), rnd.choice([0, 0, 0, -1, 1]), rnd.choice([0, 500, 2000]), pt(mm, outside=0), 0))
for _ in range(150):
    mm = new_map(); lines.append(tmap_line(mm))
    lines.append("areach %s %d %s %d %d %d %d %s" % (ctx_line(), hmin(), pt(mm, outside=0.02), alt(800, 3500), hceil(), rnd.choice([1, 1, 1, 0]), rnd.choice([0, 1]), box(mm)))
# covd2: Dummy-Reach (do_solve=0) mit Ziel genau im Ursprung -> FlatTriangleFan::IsInside mit leerer Huelle
for _ in range(120):
    mm = new_map(); lines.append(tmap_line(mm))
    P = pt(mm, outside=0)
    nd = rnd.randint(1, 3)
    ds = " ".join("%s %d" % (P if i == 0 or rnd.random() < 0.4 else pt(mm, outside=0.1), alt(0, 2500)) for i in range(nd))
    lines.append("reach %s %d %s %d %d %d %d %d %s %s" % (ctx_line(), hmin(), P, alt(800, 3500), hceil(), 0, rnd.choice([0, 1]), nd, ds, box(mm)))
# covd2: RoutePolars zweimal initialisieren (Windwechsel)
for _ in range(300):
    mm = new_map()
    nq = rnd.randint(3, 8)
    q = []
    for _ in range(nq):
        x1, y1 = rnd.randint(-3000, 3000), rnd.randint(-3000, 3000)
        dx, dy = rnd.randint(-4000, 4000), rnd.randint(-4000, 4000)
        if dx == 0 and dy == 0: dx = 1
        a1 = rnd.randint(0, 1500)
        q.append("%d %d %d %d %d %d" % (x1, y1, a1, x1 + dx, y1 + dy, a1 + rnd.choice([100, 800, 3000, 9000, rnd.randint(1, 5000)])))
    c1 = ctx_line().split(" ")
    c1[5] = h(rnd.uniform(0, 6.3)); c1[6] = h(rnd.choice([0.0, 3.0, 10.0]))
    lines.append("rpolars2 %s %s %s %d %s %d %s" % (" ".join(c1), h(rnd.uniform(0, 6.3)), h(rnd.choice([30.0, 40.0, 60.0, 80.0, 25.0])), hmin(), pt(mm, outside=0), nq, " ".join(q)))
# covd2: RoutePolar mit eigenen Polar-Koeffizienten (Sinken <= 0 bei bester Gleitzahl)
for _ in range(150):
    pa, pb, pc = rnd.choice([(0.001, -0.12, 1.4), (0.0008, -0.1, 1.0), (0.00157, -0.0734, 1.48), (0.002, -0.2, 2.0), (0.0005, -0.06, 0.8)])
    lines.append("rpolarx %d %s %s %s %s %s %s %s %s %d" % (rnd.choice([0, 1]), h(rnd.choice([0.0, 0.5, 1.0, 2.0, rnd.uniform(0, 4)])), h(rnd.choice([1.0, 0.95])),
        h(rnd.choice([0.0, 0.5])), h(pa), h(pb), h(pc), h(rnd.uniform(0, 6.3)), h(rnd.choice([0.0, 0.0, 3.0, 10.0, 20.0, rnd.uniform(0, 40)])), rnd.choice([0, 1])))
# covd2: mehr Routenszenen (Planer-Pfade link_cleared/e_rem, Kegel-Grenzen)
for j in range(2500):
    if j % 25 == 0:
        m = new_map(); lines.append(tmap_line(m))
    if j % 2 == 0:
        tr(m, "troute")
    else:
        if (j // 2) % 6 == 0: airspaces(m, rnd.randint(2, 9))
        tr(m, "aroute")
# covd2: sehr hohe Startpunkte (Kegel-Grenzen MAX_VERTICES/MAX_FANS)
for j in range(200):
    if j % 5 == 0:
        m = new_map(); lines.append(tmap_line(m))
    nd = rnd.randint(2, 6)
    ds = " ".join("%s %d" % (pt(m, outside=0.1), alt(0, 2500)) for _ in range(nd))
    lines.append("reach %s %d %s %d %d %d %d %d %s %s" % (ctx_line(), hmin(), pt(m, outside=0.02), rnd.choice([6000, 9000, 12000, 20000]), hceil(),
                 rnd.choice([1, 1, 2]), 1, nd, ds, box(m)))
# covd2: viele weitere reach-Szenen (Kegelgrenzen MAX_VERTICES / MAX_FANS)
for j in range(2500):
    if j % 10 == 0:
        m = new_map(); lines.append(tmap_line(m))
    reach(m)
# covd2: ohne Steigen (mc=0 / allow_climb=0), Ziel hoeher als Start, starker Wind (link_cleared / e_rem nicht erreichbar)
def ctx_noclimb():
    mc = rnd.choice([0.0, 0.0, 1.0])
    bugs = rnd.choice([1.0, 0.9])
    ballast = rnd.choice([0.0, 1.0])
    wind = (rnd.uniform(0, 6.3), rnd.choice([0.0, 20.0, 40.0, rnd.uniform(30, 60)]))
    return "%d %s %s %s %s %s %s %d %d %d %s %d %d" % (
        rnd.choice([0, 1]), h(mc), h(bugs), h(ballast), h(rnd.choice([0.0, mc])), h(wind[0]), h(wind[1]),
        rnd.choice([1, 2, 3, 3]), rnd.choice([0, 1]), rnd.choice([0, 1]), h(rnd.choice([0.0, 150.0, 300.0])),
        rnd.choice([0, 1, 2]), rnd.choice([0, 1]))
for j in range(1500):
    if j % 25 == 0:
        m = new_map(); lines.append(tmap_line(m))
    c = ((m.lon0 + m.lon1) / 2, (m.lat0 + m.lat1) / 2)
    sp = abs(m.lon1 - m.lon0) * rnd.choice([0.2, 0.35, 0.45])
    o = ptn(m, c, sp); d = ptn(m, c, sp)
    kind = "troute" if j % 2 == 0 else "aroute"
    if kind == "aroute" and (j // 2) % 6 == 0: airspaces(m, rnd.randint(2, 9))
    oa = rnd.randint(300, 1500); da = rnd.randint(oa, 3500)
    lines.append("%s %s %d %s %d %s %d %d %d %d" % (kind, ctx_noclimb(), rnd.choice([0, 0, 300]), o, oa, d, da, hceil(), rnd.choice([0, 0, 2, 3, 5]), rnd.choice([0, 0, 0, 1, 2, 3])))
# cova11: Hoehen unter 0 m MSL (GenerateIntermediate: C++ schneidet (vhd + dest.alt) ab, nicht vhd allein)
import os
if os.environ.get('C11ONLY'): lines = []
def altneg(): return rnd.choice([-1, -50, -300, -500, -1000, -2000, rnd.randint(-2500, -1)])
for j in range(400):
    m = new_map()
    x1, y1 = rnd.randint(-3000, 3000), rnd.randint(-3000, 3000)
    q = []
    for _ in range(4):
        dx, dy = rnd.randint(-4000, 4000), rnd.randint(-4000, 4000)
        if dx == 0 and dy == 0: dx = 1
        q.append("%d %d %d %d %d %d" % (x1, y1, rnd.choice([altneg(), altneg(), rnd.randint(-100, 100)]), x1 + dx, y1 + dy, altneg()))
    c = ctx_noclimb()
    lines.append("rpolars %s %d %d %d %s %d %s" % (c, hmin(), rnd.choice([0, 1500, 3000]), rnd.choice([0, 3500]), pt(m, outside=0), 4, " ".join(q)))
# cova11: Luftraumrouten ohne Steigen unter 0 m MSL (route_planner.rs:179/226, Kette ueber Luftraumecken plus freie Abkuerzung)
def airspaces_neg(m, n):
    lines.append("areset")
    c = ((m.lon0 + m.lon1) / 2, (m.lat0 + m.lat1) / 2)
    sp = abs(m.lon1 - m.lon0) * 0.3
    for i in range(n):
        cx, cy = c[0] + rnd.uniform(-sp, sp), c[1] + rnd.uniform(-sp, sp)
        base = "1 %s %s %s" % (h(rnd.choice([-3000, -2500, -2000, rnd.randint(-3000, -1500)])), h(0.0), h(0.0))
        top = "1 %s %s %s" % (h(rnd.choice([-1000, -600, -300, 0, rnd.randint(-1200, 400)])), h(0.0), h(0.0))
        common = "N%d %d %d %s %s %d" % (i, rnd.choice(AC), rnd.choice(AC), base, top, rnd.choice([100, 100, 101, 0, 3]))
        if rnd.random() < 0.4:
            lines.append("acircle %s %s %s" % (gp(R(cx), R(cy)), h(rnd.uniform(1000, sp * 111000 * 0.7)), common))
        else:
            k = rnd.randint(3, 6); r = rnd.uniform(1500, sp * 111000 * 0.8); a0 = rnd.uniform(0, 6.28)
            pts = []
            for jj in range(k):
                a = a0 + 2 * math.pi * jj / k + rnd.uniform(-0.3, 0.3)
                rr = r * rnd.uniform(0.6, 1.0)
                pts.append(gp(R(cx + rr * math.cos(a) / 111000 / math.cos(R(cy))), R(cy + rr * math.sin(a) / 111000)))
            lines.append("apoly %d %s %s" % (k, " ".join(pts), common))
    lines.append("aopt")
def ctx_neg():
    mc = rnd.choice([0.0, 0.0, 1.0])
    bugs = rnd.choice([1.0, 0.9])
    wind = (rnd.uniform(0, 6.3), rnd.choice([0.0, 10.0, 20.0, rnd.uniform(0, 40)]))
    return "%d %s %s %s %s %s %s %d %d %d %s %d %d" % (
        rnd.choice([0, 1]), h(mc), h(bugs), h(rnd.choice([0.0, 1.0])), h(rnd.choice([0.0, mc])), h(wind[0]), h(wind[1]),
        2, 0, rnd.choice([0, 1]), h(rnd.choice([0.0, 150.0, 300.0])), rnd.choice([0, 1, 2]), rnd.choice([0, 1]))
for j in range(1500):
    if j % 25 == 0:
        m = new_map(); lines.append(tmap_line(m))
    if j % 3 == 0: airspaces_neg(m, rnd.randint(2, 9))
    c = ((m.lon0 + m.lon1) / 2, (m.lat0 + m.lat1) / 2)
    sp = abs(m.lon1 - m.lon0) * rnd.choice([0.2, 0.35, 0.45])
    ang = rnd.uniform(0, 2 * math.pi); rr = sp * rnd.uniform(0.5, 1.0)
    o = gp(R(c[0] + rr * math.cos(ang)), R(c[1] + rr * math.sin(ang) * 0.8)); d = gp(R(c[0] - rr * math.cos(ang)), R(c[1] - rr * math.sin(ang) * 0.8))
    oa = rnd.choice([-1500, -2500, rnd.randint(-2800, -200)]); da = oa + rnd.choice([300, 600, 1000, 1500, rnd.randint(100, 2500)])
    lines.append("aroute %s %d %s %d %s %d %d %d %d" % (ctx_neg(), rnd.choice([0, 0, 300]), o, oa, d, da, rnd.choice([0, 0, 500, 3500]), 0, rnd.choice([0, 0, 0, 1, 2, 3])))
# cove: kurzer, nicht freier Link in RoutePlanner::AddEdges (route_planner.rs, Zweig this_short bei !IsClear): feste Szene (tmap + troute, aus Zufallslauf Startwert 3 gefunden) plus Abwandlungen von Start/Ziel/Hoehen
COVE250_MAP = "tmap 160 128 32 32 1048575 0 4020333333333333 401e000000000000 4047b9999999999a 4047800000000000"
COVE250_TR = "troute 1 4000000000000000 3ff0000000000000 0000000000000000 3fe3d23696e1e5be 3fc1119922cf5bbd 0000000000000000 3 1 0 4062c00000000000 0 0 0 3fc17b47d745702a 3fea501328bc9c03 744 3fc14871dd8c7aba 3fea6e7596dc114e 253 2500 0 3"
def unh(x): return struct.unpack('>d', bytes.fromhex(x))[0]
lines.append(COVE250_MAP); lines.append(COVE250_TR)
for j in range(300):
    t = COVE250_TR.split(" ")
    if j % 2 == 0:
        for k in (15, 16, 18, 19):
            t[k] = h(unh(t[k]) + rnd.uniform(-0.0004, 0.0004))
    else:
        for k in (15, 16, 18, 19):
            t[k] = h(unh(t[k]) + rnd.uniform(-0.003, 0.003))
        t[17] = str(rnd.randint(500, 1100)); t[20] = str(rnd.randint(200, 600))
    lines.append(" ".join(t))
# covf: engine_route flat_triangle_fan_tree.rs MAX_FANS (300): synthetisches Gelaende mit radialen Kaemmen (tmap-Mode Bit 2, Randwall Bit 13) um einen Startpunkt in der Kartenmitte;
# feste Szene aus einer Klettersuche (Zielgroesse: mehr als 300 Faecher bei hoechstens 2000 Eckpunkten) plus 200 kleine Abwandlungen von Hoehe (+-5 m) und Startpunkt (+-0.0002); das Ergebnis ist dort empfindlich (rund jede sechste Abwandlung erreicht die Grenze)
def covf_scene(mode, span, mc, bugs, alt, ox, oy, wind, hceil):
    lon0, lat0 = 8.0, 47.0
    t = "tmap 128 128 32 32 65535 %d %s %s %s %s" % (mode, h(lon0), h(lon0 + span), h(lat0), h(lat0 + span))
    c = (lon0 + span / 2, lat0 + span / 2)
    o = (R(c[0] + ox * span), R(c[1] + oy * span))
    ctx = "%d %s %s %s %s %s %s %d %d %d %s %d %d" % (0, h(mc), h(bugs), h(0.0), h(mc), h(0.0), h(wind), 2, 1, 0, h(150.0), 2, 1)
    r = "reach %s %d %s %s %d %d %d %d %d %s %s %s %s" % (ctx, 0, h(o[0]), h(o[1]), alt, hceil, 1, 0, 0, h(R(lon0 - .1)), h(R(lon0 + span + .1)), h(R(lat0 - .1)), h(R(lat0 + span + .1)))
    return t + "\n" + r
COVF = [271908, 0.8, 0.5, 1.0, 2970, -0.006396560601781914, -0.007017031686408759, 0.0, 4000]
lines.append(covf_scene(*COVF))
rf = random.Random(20261204)
for j in range(200):
    q = list(COVF)
    q[4] = COVF[4] + rf.randint(-5, 5)
    q[5] = COVF[5] + rf.uniform(-0.0002, 0.0002); q[6] = COVF[6] + rf.uniform(-0.0002, 0.0002)
    lines.append(covf_scene(*q))
# covi: kurzer, nicht freier Link in RoutePlanner::AddEdges fuer AirspaceRoute (route_planner.rs, Zweig this_short bei !IsClear): feste Szene (tmap + 3 Luftraeume + aroute,
# aus Zufallssuche mit kleinen Luftraeumen nahe dem Ziel gefunden) plus 150 Abwandlungen von Start/Ziel/Hoehen (Luftraeume bleiben)
COVI_SC = ['tmap 128 128 16 32 2147483647 0 4020800000000000 4020b33333333333 4047a00000000000 4047a9999999999a', 'areset', 'apoly 5 3fc2805bbd9a35f5 3fea69bb5d45e351 3fc282913ca610e7 3fea698001f6a616 3fc2858aba083c11 3fea698fc9446f4a 3fc284bb258e2c98 3fea6a1f93ce3ae9 3fc28206e0b78b6a 3fea6a3396dc74ba N0 10 4 1 408f400000000000 0000000000000000 0000000000000000 1 40af400000000000 0000000000000000 0000000000000000 3', 'acircle 3fc28881b3c2b52a 3fea6a15fe89b2f8 4059000000000000 N1 3 20 1 0000000000000000 0000000000000000 0000000000000000 1 40af400000000000 0000000000000000 0000000000000000 100', 'acircle 3fc28580f4c7aea6 3fea69ec1396fc07 4069000000000000 N2 15 7 1 4072c00000000000 0000000000000000 0000000000000000 1 40a7700000000000 0000000000000000 0000000000000000 100', 'aopt']
COVI_AR = 'aroute 1 4000000000000000 3ff0000000000000 0000000000000000 4000000000000000 401081c59032ae52 4014000000000000 3 1 0 4062c00000000000 1 1 0 3fc28c8ca948c275 3fea6ab0b5744ed3 1000 3fc28ca69a02a341 3fea6bd57b021413 476 0 2 0'
lines.extend(COVI_SC); lines.append(COVI_AR)
rv = random.Random(4242)
for j in range(150):
    t = COVI_AR.split(" ")
    if j % 2 == 0:
        for k in (15, 16, 18, 19):
            t[k] = h(unh(t[k]) + rv.uniform(-0.0004, 0.0004))
    else:
        for k in (15, 16, 18, 19):
            t[k] = h(unh(t[k]) + rv.uniform(-0.003, 0.003))
        t[17] = str(rv.randint(500, 1500)); t[20] = str(rv.randint(300, 800))
    lines.append(" ".join(t))
# covj (mut4): kurzer, nicht freier Link in RoutePlanner::AddEdges, add_nearby bei this_short (route_planner.rs:248): ohne den Aufruf (`if true` bzw. Weglassen der Bedingung) aendert sich die Route; feste Szene aus Zufallssuche (Startwert 201 von gen_route.py 2000) plus 150 Abwandlungen von Start/Ziel/Hoehen
COVJ_SC = ['tmap 128 96 32 32 4095 0 401e000000000000 401e666666666666 4047400000000000 404749999999999a', 'areset', 'apoly 5 3fc0d661a406157b 3fe9fb4355c7feb2 3fc0d226a5438020 3fe9fa4c2f41c9d0 3fc0dc0c1f4d09aa 3fe9f9099401ee78 3fc0e4bb862c4b8c 3fe9f9a152b5aac2 3fc0e11f2fb0cbc0 3fe9fbda1cc69c3a N0 0 7 2 408f400000000000 4068600000000000 0000000000000000 1 40994c0000000000 0000000000000000 0000000000000000 101', 'acircle 3fc0eeb53e61ef21 3fea01c701f1f174 409953ebbdc14118 N1 8 1 1 4097700000000000 0000000000000000 0000000000000000 1 40a18e0000000000 0000000000000000 0000000000000000 3', 'acircle 3fc0e7e4341a02e4 3fe9f917923a6933 40a497395db52bb6 N2 20 15 1 4097700000000000 0000000000000000 0000000000000000 1 40af400000000000 0000000000000000 0000000000000000 0', 'acircle 3fc0d1fb5f2ec7ca 3fea01ce889ba71f 409af0d5fd271492 N3 30 8 1 408f400000000000 0000000000000000 0000000000000000 1 40af400000000000 0000000000000000 0000000000000000 3', 'acircle 3fc0e21fef7e8ee0 3fe9f8e46249a507 4098d56facd093f0 N4 15 10 1 4097700000000000 0000000000000000 0000000000000000 1 409f400000000000 0000000000000000 0000000000000000 101', 'acircle 3fc0e0a3690561fd 3fe9f8f70c5bd76a 4094e86bef00cd8c N5 15 30 0 4097700000000000 0000000000000000 4059000000000000 1 40a02c0000000000 0000000000000000 0000000000000000 100', 'apoly 5 3fc0ec8de1dd2db4 3fe9fe636baf7403 3fc0ee673bc15066 3fea0074e56aa3a4 3fc0e6c27a350eb7 3fea0080cd1df0f0 3fc0e092305fc2a9 3fe9ffa25764e4fc 3fc0e418f7e7d09f 3fe9fdb268c0c6fd N6 10 15 1 40a3880000000000 0000000000000000 0000000000000000 1 40a7700000000000 0000000000000000 0000000000000000 3', 'aopt']
COVJ_AR = 'aroute 1 3ff8000000000000 3ff0000000000000 0000000000000000 0000000000000000 3fe90e6a66b5477f 4014000000000000 3 1 0 4072c00000000000 1 0 300 3fc0e1d77d433d07 3fe9fecddbe5459a 1224 3fc0da29912987f2 3fea009f849c8a81 747 0 0 0'
lines.extend(COVJ_SC); lines.append(COVJ_AR)
rj = random.Random(777)
for j in range(150):
    t = COVJ_AR.split(" ")
    if j % 2 == 0:
        for k in (15, 16, 18, 19):
            t[k] = h(unh(t[k]) + rj.uniform(-0.0004, 0.0004))
    else:
        for k in (15, 16, 18, 19):
            t[k] = h(unh(t[k]) + rj.uniform(-0.003, 0.003))
        t[17] = str(rj.randint(500, 1500)); t[20] = str(rj.randint(300, 800))
    lines.append(" ".join(t))
# covk (mut4): Szene aus Seed-Suche (Seed 301), macht airspace_route.rs:109 `visit_intersecting(.., false, ..)` -> `true` rot (nach Seed-Suche mit Mutantenbinary)
COVK_SC = ['tmap 64 64 32 32 0 0 401e000000000000 401f000000000000 4047400000000000 4047580000000000', 'aroute 0 3ff0000000000000 3ff0000000000000 3ff0000000000000 0000000000000000 4015ed6ad3d579e9 0000000000000000 2 0 1 4072c00000000000 2 1 0 3fc11d1158870d55 3fea08cfa8a26d06 -1016 3fc0f48d4ce66e5f 3fea02e4891127d4 484 0 0 3', 'areset', 'acircle 3fc0fd698a8eb9bd 3fea0192a0b89aff 4092e73180e21da5 N0 9 3 1 c0a7700000000000 0000000000000000 0000000000000000 1 0000000000000000 0000000000000000 0000000000000000 100', 'acircle 3fc0e6358b5236f3 3fea0bcbc0cecfe8 40a3c2b913c06339 N1 9 10 1 c0a3880000000000 0000000000000000 0000000000000000 1 c08f400000000000 0000000000000000 0000000000000000 3', 'aopt', 'aroute 1 0000000000000000 3feccccccccccccd 0000000000000000 0000000000000000 4017d733819a7036 4024000000000000 2 0 0 4072c00000000000 0 1 0 3fc10766bee5fc4b 3fea0ae604c46045 -1500 3fc10a37e6877f6a 3fea00ce2cef3494 0 0 0 3', 'aroute 1 0000000000000000 3ff0000000000000 0000000000000000 0000000000000000 400d0598c8281440 4024000000000000 2 0 0 4072c00000000000 0 0 0 3fc0f2381453f245 3fea0320d4e14dae -714 3fc11f6691198970 3fea08935cd2472b 1682 0 0 0', 'aroute 1 0000000000000000 3feccccccccccccd 0000000000000000 0000000000000000 3fe7ac9df265f0b4 4005b786128c2af2 2 0 1 4062c00000000000 1 0 300 3fc11149dcf0624d 3fea08d27c2f6f8b -1500 3fc10054c87d1968 3fea02e1b584254e 0 0 0 1', 'areset', 'acircle 3fc114422acd9ead 3fea000c79ae00fc 40925d73d07df2a1 N0 8 1 1 c0a7700000000000 0000000000000000 0000000000000000 1 c072c00000000000 0000000000000000 0000000000000000 100', 'acircle 3fc1279a13d6e8db 3fea0d27223b644f 40afd22fc50540c1 N1 7 30 1 c0a3880000000000 0000000000000000 0000000000000000 1 c092000000000000 0000000000000000 0000000000000000 100', 'aopt', 'aroute 1 0000000000000000 3feccccccccccccd 3ff0000000000000 0000000000000000 40137216d747b54a 4024000000000000 2 0 1 4062c00000000000 1 1 0 3fc107fe098ba4e6 3fea0a825c5a50f9 -1500 3fc109a09be1d6cf 3fea0131d55943e0 -1200 0 0 0', 'aroute 1 3ff0000000000000 3feccccccccccccd 0000000000000000 0000000000000000 400c237ca6539cde 4024000000000000 2 0 1 4062c00000000000 0 1 0 3fc1011d8424aec0 3fea0070d54000f8 -1089 3fc110812148ccf5 3fea0b435c7393e2 -489 0 0 2', 'aroute 1 0000000000000000 3ff0000000000000 3ff0000000000000 0000000000000000 40121ed26d011e20 403d93b439f5398a 2 0 0 4072c00000000000 1 0 300 3fc1020b98a6d2a4 3fea0b0e419ab0e0 -1500 3fc10f930cc6a911 3fea00a5f018e3fa 0 500 0 0', 'areset', 'apoly 5 3fc136e1af8ce9b5 3fe9fcb4d6ad2fb5 3fc130a695c25afb 3fea019e3099e036 3fc1101c9211e51e 3fea0088810ad772 3fc105e946f5db8f 3fe9fbfbdbc5c7c8 3fc1215657da2428 3fe9fafa50ae6269 N0 0 15 1 c0a7700000000000 0000000000000000 0000000000000000 1 c072c00000000000 0000000000000000 0000000000000000 101', 'apoly 6 3fc0ecb3ada54f9d 3fea039d28d324ab 3fc10f6900fb437a 3fea00beb8ecc7d7 3fc1256a4f7c75cf 3fea049f2351e758 3fc12812f705b61f 3fea0b9bcf87fb28 3fc1166c67f0cd14 3fea0d0813df23c9 3fc0f3aec402d4ce 3fea0b1e35c58664 N1 2 3 1 c0a7700000000000 0000000000000000 0000000000000000 1 4031000000000000 0000000000000000 0000000000000000 3', 'acircle 3fc0f9a8cee4303e 3fea0c3ec89025b8 40aaa0e3c7606475 N2 30 30 1 c0a4180000000000 0000000000000000 0000000000000000 1 0000000000000000 0000000000000000 0000000000000000 3', 'apoly 4 3fc0fb5e0e5426ac 3fea06b0e358c877 3fc0fecd7fa4974e 3fea1230600df317 3fc0c83017b648f3 3fea0f8b10428692 3fc0cf14bf9d8a3e 3fea04ba88da2905 N3 20 15 1 c09f400000000000 0000000000000000 0000000000000000 1 0000000000000000 0000000000000000 0000000000000000 0', 'acircle 3fc0e18b8966fd3f 3fea07da222f0c48 40b288e7d1433dac N4 6 3 1 c09f400000000000 0000000000000000 0000000000000000 1 405bc00000000000 0000000000000000 0000000000000000 100', 'apoly 5 3fc0c80008d18fed 3fe9fe5a6550956e 3fc0ec5d900ff516 3fe9fd879160c980 3fc107ba4a2f1709 3fea035ecd8b4816 3fc0ee3c5e3d0568 3fea08fa8a722aa1 3fc0bff8666562e4 3fea05874fee9021 N5 4 1 1 c0a0d00000000000 0000000000000000 0000000000000000 1 c08f400000000000 0000000000000000 0000000000000000 100', 'aopt', 'aroute 1 3ff0000000000000 3feccccccccccccd 0000000000000000 3ff0000000000000 401824a7187cddb1 4024000000000000 2 0 0 4062c00000000000 1 0 300 3fc0e45679850ba6 3fea0a9bc7062acf -1500 3fc12d482be8700f 3fea01186aad6a0a -1200 500 0 0', 'aroute 0 0000000000000000 3feccccccccccccd 3ff0000000000000 0000000000000000 4017ff0340439053 4024000000000000 2 0 1 4062c00000000000 0 1 0 3fc1161894cde32b 3fea08719ed5d506 -2500 3fc0fb86109f988a 3fea034292ddbfd3 -96 3500 0 0', 'aroute 0 0000000000000000 3ff0000000000000 0000000000000000 0000000000000000 4007e73e51d340c9 400f75fff15f029a 2 0 0 4072c00000000000 1 1 0 3fc1175a4c85484a 3fea059ee7ca9f4f -1500 3fc0fa4458e8336b 3fea061549e8f58a -1200 500 0 0', 'areset', 'acircle 3fc10a98ba5d7687 3fe9ff1f8cf3957b 40b46c0d67ffe465 N0 6 5 1 c0a3880000000000 0000000000000000 0000000000000000 1 c072c00000000000 0000000000000000 0000000000000000 101', 'apoly 3 3fc1114b92f3a280 3fea0a3fabdae447 3fc134c010736c61 3fea0b1a30f6cd74 3fc11ec6a23a47e2 3fea0f3c9c0bae1a N1 8 5 1 c0a7700000000000 0000000000000000 0000000000000000 1 0000000000000000 0000000000000000 0000000000000000 100', 'acircle 3fc132b986988a6e 3fea0317a43491ba 40b11ddc3d51bc44 N2 8 15 1 c0a3880000000000 0000000000000000 0000000000000000 1 0000000000000000 0000000000000000 0000000000000000 3', 'apoly 6 3fc117ecba73c922 3fea07064014be4c 3fc111d57e550a69 3fea09df623119d6 3fc1048fa351e3c0 3fea0ab7a564599c 3fc0fba8c62528e6 3fea0891964f9c36 3fc0fdb3d7273c74 3fea0666efe18d66 3fc11279dd6f4754 3fea05ffb656eff9 N3 20 4 1 c09f400000000000 0000000000000000 0000000000000000 1 c072c00000000000 0000000000000000 0000000000000000 100', 'apoly 3 3fc10aad38e04c74 3fe9fe4ba6e45af6 3fc0fd9f0b28e54e 3fea051e1de60efb 3fc0ea61a6867964 3fe9ff1803684cd2 N4 7 8 1 c09e540000000000 0000000000000000 0000000000000000 1 404e800000000000 0000000000000000 0000000000000000 3', 'acircle 3fc12dddc05e09c4 3fe9fcc8926c1c08 409071b863b3e1a1 N5 2 3 1 c0a7700000000000 0000000000000000 0000000000000000 1 c082c00000000000 0000000000000000 0000000000000000 100', 'acircle 3fc0eaa5f892d315 3fe9ffcd6e4f54b8 40a4af704e424c1a N6 2 4 1 c09f400000000000 0000000000000000 0000000000000000 1 c072c00000000000 0000000000000000 0000000000000000 100', 'acircle 3fc0e023233ba01a 3fe9ff98a02fe221 40ad85bbd17b2508 N7 9 5 1 c0a7700000000000 0000000000000000 0000000000000000 1 c082c00000000000 0000000000000000 0000000000000000 100', 'aopt', 'aroute 0 0000000000000000 3ff0000000000000 0000000000000000 0000000000000000 3fd04427c784c437 4035acef5cf50edc 2 0 0 4072c00000000000 2 0 0 3fc119831b81c971 3fea000ea28879a3 -1500 3fc0f81b89ebb244 3fea0ba58f2b1b37 -1200 500 0 2', 'aroute 1 0000000000000000 3feccccccccccccd 0000000000000000 0000000000000000 4011dcb4d093adaf 4024000000000000 2 0 1 4072c00000000000 2 0 0 3fc1118ec1b61346 3fea037cc01a88ab -2500 3fc1000fe3b7686f 3fea083771990c2f -2200 0 0 0', 'aroute 1 0000000000000000 3feccccccccccccd 0000000000000000 0000000000000000 3ffc78b32342bb0e 4034000000000000 2 0 0 4062c00000000000 0 0 300 3fc121b37baa54f9 3fea0b61536a6b1e -1500 3fc0efeb29c326bc 3fea0052de4929bc -500 3500 0 3', 'areset', 'acircle 3fc0ea001b91b983 3fea0472ace7d257 40a7d242b5b4dae1 N0 30 15 1 c0a7700000000000 0000000000000000 0000000000000000 1 c072c00000000000 0000000000000000 0000000000000000 101', 'acircle 3fc1019cd56223c8 3fe9fd5a149768b4 40b1b0d85a786382 N1 30 7 1 c09f400000000000 0000000000000000 0000000000000000 1 0000000000000000 0000000000000000 0000000000000000 3', 'apoly 6 3fc12a58418f0e04 3fea07bb6f99a7eb 3fc116f02935f9da 3fea0ceb8e93c437 3fc0f59194843a8e 3fea0dab72f6b036 3fc0e8807abe96ea 3fea097ff0f0a081 3fc0eeb50487e769 3fea041cca10b47b 3fc11ae33158e9c0 3fea0604ecb17a09 N2 7 2 1 c09f400000000000 0000000000000000 0000000000000000 1 c072c00000000000 0000000000000000 0000000000000000 101', 'apoly 5 3fc12b6007803ecb 3fea0452d07f1196 3fc13c0a6556de28 3fea05836ce1fe92 3fc13a9ca11ddc8e 3fea08d24aebcd79 3fc12e525a8d3564 3fea0962ddc8c8c0 3fc1209fc0f48384 3fea06dc506ee2cb N3 6 5 1 c0a42c0000000000 0000000000000000 0000000000000000 1 c07e900000000000 0000000000000000 0000000000000000 3', 'aopt', 'aroute 1 3ff0000000000000 3feccccccccccccd 0000000000000000 3ff0000000000000 3fef3028d7c9fb9c 4034000000000000 2 0 0 4062c00000000000 0 0 0 3fc11e2d354cacf5 3fe9fea74d69018a -2500 3fc0f3717020cec0 3fea0d0ce44a9350 -1500 0 0 1', 'aroute 1 3ff0000000000000 3feccccccccccccd 0000000000000000 3ff0000000000000 40153a9c2f18f14f 4024000000000000 2 0 1 0000000000000000 0 1 0 3fc0e19f760945b1 3fea0a7d29b9f25f -1379 3fc12fff2f643603 3fea013707f9a27b 311 3500 0 1', 'aroute 1 3ff0000000000000 3ff0000000000000 3ff0000000000000 0000000000000000 3fcd5d10323c486b 403c090ef621e0fb 2 0 0 4072c00000000000 0 1 300 3fc0fda66f0a00c3 3fea037600756ef2 -1171 3fc113f836637af2 3fea083e313e25e7 -171 0 0 0', 'areset', 'acircle 3fc0e13b63b6d22e 3fea01d609a6a29e 40b205e729f36cff N0 1 20 1 c097a00000000000 0000000000000000 0000000000000000 1 4053800000000000 0000000000000000 0000000000000000 101', 'apoly 4 3fc0d68b6c3b1829 3fea1084d227bb53 3fc0edda6f02ecea 3fea098e23c879ab 3fc11c4276f72349 3fea0d4224c0cb6b 3fc0f46711211976 3fea1620a6d33ef9 N1 15 10 1 c0a7700000000000 0000000000000000 0000000000000000 1 c072c00000000000 0000000000000000 0000000000000000 100', 'acircle 3fc0f56a5e76361f 3fea09a63b29ca12 409ee4c1630ebbe6 N2 15 6 1 c0a3600000000000 0000000000000000 0000000000000000 1 c082c00000000000 0000000000000000 0000000000000000 0', 'apoly 4 3fc111bba0c1a854 3fe9fc311f70be5f 3fc1068593281239 3fe9fff1c9d20edf 3fc0efb61a3a911c 3fe9fdf3c1f87ee6 3fc0fc18ada9f300 3fe9fb8f15cefa8f N3 20 2 1 c09ba00000000000 0000000000000000 0000000000000000 1 c082c00000000000 0000000000000000 0000000000000000 101', 'apoly 5 3fc0ff082ca0595d 3fea0bd68b26a593 3fc1164f72397649 3fea0c1a9dd22aa3 3fc1199d5673d14e 3fea0fddf42cd916 3fc102603c9076e5 3fea11da520783b9 3fc0f8d4a06b2f44 3fea0e383aa9bb75 N4 5 10 1 c0a5e80000000000 0000000000000000 0000000000000000 1 c08f400000000000 0000000000000000 0000000000000000 0', 'apoly 6 3fc0e419a62d0784 3fea07d2938bfc64 3fc10059f2140b6b 3fea08070ca90122 3fc103eca2d1eb10 3fea0d83333007ac 3fc0e4be405eca93 3fea104e7de71629 3fc0cf788a8649ea 3fea0d770497a37b 3fc0d16908b87cee 3fea0ab42af063d1 N5 3 5 1 c0a1d00000000000 0000000000000000 0000000000000000 1 c072c00000000000 0000000000000000 0000000000000000 100', 'acircle 3fc10e745761cf39 3fea06d37dff947f 40946ac240782994 N6 0 0 1 c0a4a20000000000 0000000000000000 0000000000000000 1 c072c00000000000 0000000000000000 0000000000000000 100', 'aopt', 'aroute 1 0000000000000000 3ff0000000000000 3ff0000000000000 0000000000000000 400e17caf15c0217 4034000000000000 2 0 1 4062c00000000000 2 0 300 3fc102813eb2d3f6 3fea0073aa06aaed -1500 3fc10f1d66baa7be 3fea0b4087ace9ec -766 3500 0 0', 'aroute 0 3ff0000000000000 3feccccccccccccd 0000000000000000 0000000000000000 3fff4cbf1fb76f14 400581de9ad51212 2 0 0 0000000000000000 0 1 300 3fc0db6e5c4c07a8 3fea07f816d68790 -1421 3fc136304921740d 3fea03bc1add0d49 79 0 0 2', 'aroute 0 3ff0000000000000 3feccccccccccccd 0000000000000000 0000000000000000 3fe04fbc55a164d3 402c12014e3423b7 2 0 0 0000000000000000 2 0 0 3fc10f10ac62d6a9 3fea005f483b0a15 -2500 3fc1028df90aa50c 3fea0b54e9788ac5 -1500 3500 0 2']
lines.extend(COVK_SC)
# covl (mut5): wiederverwendeter Planer wie im Betrieb (ProtectedRoutePlanner: SolveRoute = Synchronise + Solve; ResetFlight = Reset).
# troute2/aroute2: Solve A, dann modus 0 Reset / modus 1 kein Reset, dann (Synchronise +) Solve B; Ausgabe nur B. Eigener Zufallsstrom (rl), die Zeilen davor bleiben unveraendert.
# Familien fuer B: same (gleiche Eingabe: ohne Reset waere Solve trivial), move/new (andere Endpunkte), low (A hoch, B tief: h_max aus Solve A wirkt in Synchronise von B),
# zero (Start = Ziel, Hoehe 0: nach Reset sind origin_last/destination_last = (0,0,0), dirty entscheidet)
rl = random.Random(5555)
def airspaces_l(m, n, rr):
    lines.append("areset")
    c = ((m.lon0 + m.lon1) / 2, (m.lat0 + m.lat1) / 2)
    sp = abs(m.lon1 - m.lon0) * 0.35
    for i in range(n):
        cx, cy = c[0] + rr.uniform(-sp, sp), c[1] + rr.uniform(-sp, sp)
        base = "1 %s %s %s" % (h(rr.choice([400, 700, 1000, 1300, 1600, 2000, 2400, rr.randint(300, 2600)])), h(0.0), h(0.0)); top = "1 %s %s %s" % (h(rr.choice([3000, 4000, rr.randint(2800, 4500)])), h(0.0), h(0.0))
        common = "L%d %d %d %s %s %d" % (i, rr.choice(AC), rr.choice(AC), base, top, rr.choice([100, 100, 101, 0, 3]))
        if rr.random() < 0.5:
            lines.append("acircle %s %s %s" % (gp(R(cx), R(cy)), h(rr.uniform(1000, sp * 111000 * 0.6)), common))
        else:
            k = rr.randint(3, 6); r = rr.uniform(1500, sp * 111000 * 0.7); a0 = rr.uniform(0, 6.28)
            pts = []
            for j in range(k):
                a = a0 + 2 * math.pi * j / k + rr.uniform(-0.3, 0.3)
                q = r * rr.uniform(0.6, 1.0)
                pts.append(gp(R(cx + q * math.cos(a) / 111000 / math.cos(R(cy))), R(cy + q * math.sin(a) / 111000)))
            lines.append("apoly %d %s %s" % (k, " ".join(pts), common))
    lines.append("aopt")
def reuse_line(kind, m, rr):
    c = ((m.lon0 + m.lon1) / 2, (m.lat0 + m.lat1) / 2)
    sp = abs(m.lon1 - m.lon0) * rr.choice([0.2, 0.35, 0.45])
    def P(): return ptn_r(c, sp, rr)
    fam = rr.choice(['same', 'same', 'move', 'new', 'low', 'low', 'low', 'zero'])
    o, d = P(), P()
    oa, da = rr.randint(600, 2800), rr.randint(300, 2000)
    o2, d2, oa2, da2 = o, d, oa, da
    if fam == 'move':
        d2 = P()
    elif fam == 'new':
        o2, d2, oa2, da2 = P(), P(), rr.randint(600, 2800), rr.randint(300, 2000)
    elif fam == 'low':
        oa, da = rr.randint(1800, 3500), rr.randint(1500, 3000)
        o2, d2, oa2, da2 = (o if rr.random() < 0.5 else P()), P(), rr.randint(300, 900), rr.randint(300, 900)
    elif fam == 'zero':
        o2 = d2 = o; oa2 = da2 = 0
    cond = rr.choice([0, 0, 2, 3, 5])
    hc = hceil(); hc2 = hc if rr.random() < 0.7 else hceil()
    if rr.random() < 0.5: hm = 0
    else: hm = hmin()
    return "%s2 %s %d %s %d %s %d %d %d %d %s %d %s %d %d" % (kind, ctx_line(), hm, o, oa, d, da, hc, cond, rr.choice([0, 0, 1]), o2, oa2, d2, da2, hc2)
def ptn_r(centre, rad_deg, rr):
    return gp(R(centre[0] + rr.uniform(-rad_deg, rad_deg)), R(centre[1] + rr.uniform(-rad_deg, rad_deg)))
for j in range(1200):
    if j % 20 == 0:
        m = new_map(); lines.append(tmap_line(m))
    lines.append(reuse_line("troute", m, rl))
for j in range(2400):
    if j % 20 == 0:
        m = new_map(); lines.append(tmap_line(m))
    if j % 6 == 0: airspaces_l(m, rl.randint(2, 9), rl)
    lines.append(reuse_line("aroute", m, rl))
# mut6 (04.12.): Sicherheitshoehe (cfg.safety_height_terrain, double) und weitere Konfigurationswerte jenseits des UI-Bereichs.
# Original: Profile/RouteProfile.cpp laedt SafetyAltitudeTerrain ohne Bereichspruefung (ProfileMap::Get double = ParseDouble/strtod), UI begrenzt nur 0..1000.
# Eigener Zufallsstrom (rnd wird neu gebunden), steht am Ende: alle Zeilen davor bleiben unveraendert.
rnd = random.Random(0x6D757436 + (int(sys.argv[2]) if len(sys.argv) > 2 else 20261130))
SAFE = [0.0, 1.0, 999.0, 1000.0, -1.0, -100.0, -500.0, 1001.0, 10000.0, 0.5, -0.5, 150.0, 300.0, -1000.0, -5000.0, 100000.0, -100000.0, 1e9, -1e9, -0.0, 1e-9, 5e-324, 1e300, -1e300, 250.5, -250.5]
SAFE_NONFINITE = [float('nan'), float('inf'), float('-inf')]
SAFE_ON = [True]
_ctx_alt = ctx_line
def ctx_line():
    t = _ctx_alt().split(' ')
    if SAFE_ON[0]:
        r = rnd.random()
        t[10] = h(rnd.choice(SAFE_NONFINITE) if r < SAFE_NF else (rnd.choice(SAFE) if r < 0.85 else rnd.uniform(-1500, 1500)))
        # MC / MC-Sicherheitspolare jenseits des UI-Bereichs; nur >= 0 (Original GlidePolar.cpp:176 assert(mc >= 0), bugs in (0,1], ballast >= 0 sind Vorbedingungen)
        if rnd.random() < 0.3:
            t[1] = h(rnd.choice([0.0, 5.0, 10.0, 50.0, 0.01, rnd.uniform(0, 12)]))
            t[4] = h(rnd.choice([0.0, 5.0, 10.0, 0.01, rnd.uniform(0, 12)]))
        if rnd.random() < 0.1:
            t[2] = h(rnd.choice([0.5, 0.7, 0.99, 0.2]))
            t[3] = h(rnd.choice([1.5, 2.0, 5.0]))
    return ' '.join(t)
SAFE_NF = 0.03
for j in range(1400):
    if j % 12 == 0:
        m = new_map(); lines.append(tmap_line(m))
    if j % 4 == 0 and j % 12 == 0: airspaces(m, rnd.randint(2, 9))
    k = j % 7
    if k == 0: tr(m, "troute")
    elif k == 1: tr(m, "aroute")
    elif k == 2: reach(m)
    elif k == 3: lines.append(reuse_line("troute", m, rnd))
    elif k == 4: lines.append(reuse_line("aroute", m, rnd))
    elif k == 5: rpolars(m)
    else:
        mm = m
        lines.append("areach %s %d %s %d %d %d %d %s" % (ctx_line(), hmin(), pt(mm, outside=0.02), alt(800, 3500), hceil(), rnd.choice([1, 1, 1, 0]), rnd.choice([0, 1]), box(mm)))
# mut6: Polarkoeffizienten jenseits der Handelspolaren (PolarCoefficients, Original IsValid: a > 0 && b < 0 && c > 0) und Extremwerte fuer MC/Wind
for _ in range(300):
    pa = rnd.choice([1e-9, 1e-6, 1e-4, 0.00157, 0.01, 0.1, 1.0, 10.0, rnd.uniform(1e-5, 0.05)])
    pb = rnd.choice([-1e-6, -1e-3, -0.0734, -0.5, -2.0, -10.0, -100.0, rnd.uniform(-1.0, -1e-4)])
    pc = rnd.choice([1e-6, 0.01, 0.5, 1.48, 5.0, 50.0, 1000.0, rnd.uniform(0.1, 10)])
    lines.append("rpolarx %d %s %s %s %s %s %s %s %s %d" % (rnd.choice([0, 1]), h(rnd.choice([0.0, 0.5, 1.0, 5.0, 50.0, rnd.uniform(0, 12)])), h(rnd.choice([1.0, 0.95, 0.5, 0.1])),
        h(rnd.choice([0.0, 0.5, 3.0])), h(pa), h(pb), h(pc), h(rnd.uniform(-10, 100)), h(rnd.choice([0.0, 10.0, 80.0, 150.0, 300.0, rnd.uniform(0, 400)])), rnd.choice([0, 1])))
# w30: Direktaufruf add_nearby_terrain (tnear). approx_scale 0/-0/negativ erreicht "nicht kurz, aber nicht d > 0"
# (ueber Solve nicht erreichbar: dort ist der Massstab rund 111 m); positive Werte sind die Kontrolle (Ausweichkanten werden angelegt).
# Kein NaN: (int)NaN ist in C++ undefiniert. p liegt 100 km unter e1, damit die Funktion vor link_cleared zurueckkehrt.
rnd = random.Random(0x773330)
for j in range(300):
    sc = [0.0, -0.0, 0.0, -111.2, 111.2, 111.2][j % 6]
    bx, by = rnd.randint(-2000, 2000), rnd.randint(-2000, 2000)
    gx, gy = bx + rnd.choice([-1, 1]) * rnd.randint(200, 900), by + rnd.randint(-900, 900)
    t = rnd.uniform(0.2, 0.8)
    px, py = int(bx + t * (gx - bx)) + rnd.randint(-5, 5), int(by + t * (gy - by)) + rnd.randint(-5, 5)
    a1 = rnd.randint(1500, 2500)
    e2 = (gx, gy) if j % 4 else (bx + (gx - bx) // 2, by + (gy - by) // 2)
    lines.append("tnear %s %s %s %s %s %d %d %d %d %d %d %d %d %d %d %d %d" % (ctx_line(), gp(R(8.0), R(47.0)), h(39000.0), h(1.0 / 39000.0), h(sc),
        bx, by, a1, e2[0], e2[1], a1 - rnd.randint(0, 300), px, py, a1 - 100000 - rnd.randint(0, 300), gx, gy, rnd.randint(0, 800)))
print("\n".join(lines))
