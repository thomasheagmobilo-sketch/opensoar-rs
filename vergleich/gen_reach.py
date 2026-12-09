#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-2.0-or-later
# Erzeugt Befehlsfolgen fuer drv_reach (tempo5, Differenztest ReachFan auf der echten RasterMap).
# Aufruf: gen_reach.py [anzahl] [startwert]
import math, random, struct, sys
N = int(sys.argv[1]) if len(sys.argv) > 1 else 2000
rnd = random.Random(int(sys.argv[2]) if len(sys.argv) > 2 else 20261208)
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
def box(m):
    lo, hi = min(m.lon0, m.lon1), max(m.lon0, m.lon1); la, lb = min(m.lat0, m.lat1), max(m.lat0, m.lat1)
    a = (rnd.uniform(lo - .1, hi + .1), rnd.uniform(lo - .1, hi + .1)); b = (rnd.uniform(la - .1, lb + .1), rnd.uniform(la - .1, lb + .1))
    return "%s %s %s %s" % (h(R(a[0])), h(R(a[1])), h(R(b[0])), h(R(b[1])))
def reach(m):
    nd = rnd.randint(2, 6)
    ds = " ".join("%s %d" % (pt(m, outside=0.1), alt(0, 2500)) for _ in range(nd))
    lines.append("reach %s %d %s %d %d %d %d %d %s %s" % (ctx_line(), hmin(), pt(m, outside=0.02), alt(800, 3500), hceil(),
                 rnd.choice([0, 1, 1, 1, 1, 2]), rnd.choice([0, 1]), nd, ds, box(m)))
m = None
for i in range(N):
    if i % 8 == 0:
        m = new_map()
        lines.append(tmap_line(m).split("\n")[0])
    else:
        reach(m)
print("\n".join(lines))
