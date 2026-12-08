#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-2.0-or-later
# Erzeugt Faelle fuer drv_k17_nearest (NearestAirspace). Aufruf: gen_k17_nearest.py [anzahl] [startwert]
# Randfaelle: Abstandsgleichstand (symmetrische Luftraeume), Antimeridian, Polnaehe, Hoehe exakt auf Grenze, leere Datenbank,
# (ohne Optimise ist die Projektion ungueltig: ausserhalb des Vertrags, nur bei leerer DB) fehlender Fix/Hoehe, Warnmanager mit Klassen/Ack, Aktivitaetstage.
import math, random, struct, sys
N = int(sys.argv[1]) if len(sys.argv) > 1 else 2000
rnd = random.Random(int(sys.argv[2]) if len(sys.argv) > 2 else 20261207)
R = 6371000.0
def h(x): return struct.pack('>d', float(x)).hex()
def gp(lon, lat): return "%s %s" % (h(lon), h(lat))
ORIG = [(0.16, 0.82), (0.16, 0.82), (math.pi - 0.0004, 0.5), (-math.pi + 0.0004, -0.3), (0.2, math.pi / 2 - 0.0175),
        (0.0, 0.0), (1.0, -math.pi / 2 + 0.0175), (3.14159, 0.9)]
HM = [0.0, 300.0, 1000.0, 1000.0, 1500.0, 2500.0, 3000.0, 4500.0]
FLS = [45.0, 65.0, 95.0, 100.0]
AGLS = [0.0, 100.0, 300.0]
MSLALT = []
def altitude(grid):
    ref = rnd.choice([0, 1, 1, 1, 2])
    alt = rnd.choice(HM); fl = 0.0; agl = 0.0
    if ref == 2: fl = rnd.choice(FLS)
    if ref == 0: agl = rnd.choice(AGLS)
    if not grid and rnd.random() < 0.2: alt = rnd.uniform(0, 4000)
    if rnd.random() < 0.3: alt = max(0.0, alt + rnd.choice([-61.0, -60.0, -51.0, -50.0, -49.0, -45.0, -41.0, -40.0, -39.0, 39.0, 40.0, 41.0, 45.0, 49.0, 50.0, 51.0, 60.0, 61.0]))   # Luftraumgrenze nahe am 50-m-Band
    if ref == 1: MSLALT.append(alt)
    return "%d %s %s %s" % (ref, h(alt), h(fl), h(agl))
def off(o, dx, dy):  # Meter -> Winkel
    lon = o[0] + dx / (R * max(math.cos(o[1]), 1e-3)); lat = o[1] + dy / R
    if lon > math.pi: lon -= 2 * math.pi   # normalisiert wie echte Eingaben (Antimeridian: Sprung -pi/+pi)
    if lon < -math.pi: lon += 2 * math.pi
    return (lon, max(-1.5533, min(1.5533, lat)))
def common(grid):
    cls = rnd.choice([0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 15, 20, 30, 46])
    typ = rnd.choice([0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 15, 20, 30, 46])
    return "%s %d %d %s %s %s" % (rnd.choice(["A", "B", "TMA"]), cls, typ, altitude(grid), altitude(grid), rnd.choice([255, 255, 255, 100, 101, 0, 1, 2, 3, 4, 5, 6]))
FAR = [False]
def circle(o, grid, fern=True):
    d = (rnd.choice([0, 2000, 4000, 8000, 12000, 25000, 40000]) if grid else rnd.uniform(0, 45000)) if fern else (rnd.choice([0, 2000, 4000, 8000]) if grid else rnd.uniform(0, 9000))
    a = rnd.choice([0, math.pi / 2, math.pi, 3 * math.pi / 2]) if grid else rnd.uniform(0, 6.3)
    c = off(o, d * math.cos(a), d * math.sin(a))
    r = rnd.choice([1000.0, 2000.0, 4000.0, 8000.0]) if grid else rnd.uniform(500, 15000)
    return "0 %s %s %s" % (gp(*c), h(r), common(grid))
def poly(o, grid):
    n = rnd.choice([3, 4, 4, 5, 6, 8])
    d = rnd.choice([0, 3000, 6000, 9000]) if grid else rnd.uniform(0, 9000)
    a0 = rnd.choice([0, math.pi / 2, math.pi]) if grid else rnd.uniform(0, 6.3)
    c = off(o, d * math.cos(a0), d * math.sin(a0))
    r = rnd.choice([2000.0, 3000.0, 5000.0]) if grid else rnd.uniform(1500, 6000)
    mode = rnd.choice(['regel', 'konkav', 'zufall'])
    pts = []
    for k in range(n):
        a = 2 * math.pi * k / n + (0 if grid else rnd.uniform(-0.1, 0.1))
        rr = r * (0.4 if mode == 'konkav' and k % 2 else (rnd.uniform(0.5, 1.2) if mode == 'zufall' else 1.0))
        pts.append(gp(*off(c, rr * math.cos(a), rr * math.sin(a))))
    return "1 %d %d %s %s" % (rnd.choice([0, 1]), n, " ".join(pts), common(grid))
def symmetrisch(o):  # zwei gleich weit entfernte Kreise (Gleichstand)
    r = rnd.choice([1000.0, 2000.0]); d = rnd.choice([5000, 10000])
    out = []
    for a in rnd.sample([0, math.pi / 2, math.pi, 3 * math.pi / 2], 2):
        c = off(o, d * math.cos(a), d * math.sin(a))
        out.append("0 %s %s %s" % (gp(*c), h(r), "S %d 0 %s %s 255" % (rnd.choice([1, 2, 3]), "1 %s %s %s" % (h(0.0), h(0), h(0)), "1 %s %s %s" % (h(10000.0), h(0), h(0)))))
    return out
def fall():
    del MSLALT[:]
    o = rnd.choice(ORIG)
    grid = rnd.random() < 0.5
    mode = rnd.choice([0, 0, 1])
    nas = rnd.choice([0, 1, 2, 3, 3, 4, 6, 10])
    spec = []
    if mode == 0 and rnd.random() < 0.25:
        spec = symmetrisch(o)
    kreise_nur = rnd.random() < 0.5   # nur dann weit entfernte Luftraeume/Positionen
    for _ in range(nas):
        spec.append(circle(o, grid, kreise_nur) if (kreise_nur or rnd.random() < 0.5) else poly(o, grid))
    rnd.shuffle(spec)
    nas = len(spec)
    warn = rnd.choice([0, 0, 1])
    w = ""
    if warn:
        bits = "".join(rnd.choice("0111") for _ in range(47))
        w = "1 %d %d %d %s" % (rnd.choice([30, 60]), rnd.choice([0, 600]), rnd.choice([0, 100, 250]), bits)
        w = "1 %s" % w.split(" ", 1)[1]
        acks = [rnd.randrange(max(nas, 1)) for _ in range(rnd.choice([0, 1, 2]))]
        w = "1 %s %d %s" % (w.split(" ", 1)[1], len(acks), " ".join(map(str, acks)))
        w = w.strip()
    else:
        w = "0"
    # Position: nahe am Ursprung, teils exakt auf Luftraumgrenze/-mitte
    d = rnd.choice([0, 0, 1000, 3000, 9000, rnd.uniform(0, 12000)] + ([rnd.uniform(0, 30000), 35000] if kreise_nur else [])); a = rnd.uniform(0, 6.3)
    loc = off(o, d * math.cos(a), d * math.sin(a))
    loc_av = rnd.choice([1, 1, 1, 1, 0])
    baro, gps = rnd.choice([(1, 0), (0, 1), (1, 1), (1, 1), (0, 0)])
    nav = rnd.choice(HM + [h_ for h_ in FLS] + [rnd.uniform(-50, 5000)])
    if MSLALT and rnd.random() < 0.4: nav = rnd.choice(MSLALT) + rnd.choice([-51.0, -50.0, -49.0, -45.0, -41.0, -40.0, -39.0, 0.0, 39.0, 40.0, 41.0, 45.0, 49.0, 50.0, 51.0])   # Hoehe nahe am 50-m-Band einer Luftraumgrenze
    agl = rnd.choice([0.0, 100.0, 300.0, rnd.uniform(0, 1500)])
    qnh = rnd.choice([1013.25, 1013.25, 1000.0, 1030.0, rnd.uniform(950, 1050)])
    act = rnd.choice([255, 255, 255, 100, 101, 0, 1, 2, 3, 4, 5, 6])
    return "%d %s %d %d %d %s %s %d %s %d %d %s %s" % (
        mode, h(qnh), act, (1 if nas else rnd.choice([0, 1])), nas, " ".join(spec), w, loc_av, gp(*loc), baro, gps, h(nav), h(agl))
for _ in range(N):
    print(fall())
