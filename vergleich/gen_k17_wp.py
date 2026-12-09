#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-2.0-or-later
# Erzeugt Faelle fuer drv_k17_wp (WaypointFilter/-List/-ListBuilder). Aufruf: gen_k17_wp.py [anzahl] [startwert]
# Randfaelle: Abstandsgleichstand (Duplikate, symmetrische Lagen), Antimeridian, Polnaehe, Richtung 0/+-180 Grad (negativ = aus),
# leere Datenbank, leeres Praefix, Sonderzeichen/Hochbytes/Gross-Klein im Praefix, ueberlanges Praefix, alle Typ- (0..12) und Sortier-/Unique-Kombinationen.
import math, random, struct, sys
N = int(sys.argv[1]) if len(sys.argv) > 1 else 2000
rnd = random.Random(int(sys.argv[2]) if len(sys.argv) > 2 else 20261207)
R = 6371000.0
def h(x): return struct.pack('>d', float(x)).hex()
def hx(b):
    if isinstance(b, str): b = b.encode('latin-1')
    return 'x' + b.hex()
ORIG = [(0.16, 0.82)] * 3 + [(math.pi - 0.0003, 0.4), (-math.pi + 0.0003, -0.3), (0.2, 1.5533), (1.0, -1.5533), (0.0, 0.0), (-0.1, 1.55)]
def off(o, d, a):
    lon = o[0] + d * math.sin(a) / (R * max(math.cos(o[1]), 1e-3)); lat = o[1] + d * math.cos(a) / R   # a = Peilung (0 = Nord)
    if lon > math.pi: lon -= 2 * math.pi
    if lon < -math.pi: lon += 2 * math.pi
    return (lon, max(-1.5533, min(1.5533, lat)))
NAMES = [b'', b'Alpha', b'alpha', b'ALPHA', b'Alp', b'Al', b'A', b'a', b'Mont Blanc', b'Montblanc 2', b'Seeeeeeeeeeeeeeeee', b'Seeeeeeeeee', b'Seeeeeeeex', b'Seeeeeeeeeex',
         b'K\xf6ln', b'k\xd6ln', b'\xff\xfe', b'*', b'%d', b'a b', b'\x80', b'Z\xfcrich', b'-', b'.A']
PREFIX = [b'', b'', b'A', b'a', b'al', b'ALP', b'Alp', b'Mont', b'Seeeeeeeeee', b'Seeeeeeeeeeeeeeeee', b'K', b'k\xf6', b'K\xd6', b'\xff', b'*', b'%',
          b'a b', b'\x80', b'-', b'.', b'Z\xfc', b'z\xfc', b'\xfc', b'xyz']
def wps_for(o):
    n = rnd.choice([0, 0, 1, 2, 3, 5, 8, 12, 20])
    grid = rnd.random() < 0.5
    out = []
    for _ in range(n):
        if grid:
            d = rnd.choice([0, 1000, 5000, 5000, 20000, 100000]); a = rnd.choice([0, math.pi / 2, math.pi, 3 * math.pi / 2, math.pi / 4])
        else:
            d = rnd.uniform(0, 300000); a = rnd.uniform(0, 2 * math.pi)
        lon, lat = off(o, d, a)
        out.append("%s %s %s %d %d %d" % (h(lon), h(lat), hx(rnd.choice(NAMES)), rnd.choice([0, 0, 1, 1, 2, 2, 3, 4, 7, 11, 19]),
                                        rnd.choice([0, 1, 1, 1, 4, 8, 12, 5, 9, 2, 16, 31, 0]), rnd.choice([0, 1, 2, 2, 3, 4, 5])))
    if out and rnd.random() < 0.3:   # exaktes Duplikat -> Abstandsgleichstand
        out.append(rnd.choice(out))
    if len(out) >= 2 and rnd.random() < 0.3:
        out.append(out[0].split(" ")[0] + " " + out[0].split(" ")[1] + " " + hx(rnd.choice(NAMES)) + " 0 1 1")
    return out
def fall():
    o = rnd.choice(ORIG)
    ws = wps_for(o)
    ftype = rnd.randrange(13) if rnd.random() < 0.7 else rnd.choice([0, 1, 2, 3, 6, 7])
    dist = rnd.choice([0.0, 0.0, 0.0, 50000.0, 200000.0, 1000000.0, -5.0, 1e-300])
    d = rnd.choice([-1.0, -1.0, -1.0, 0.0, math.pi, -math.pi, 2 * math.pi, math.pi / 2, 3.14159, 0.3, 1.5, 4.0, 6.0, -0.0])
    d0 = rnd.random() < 0.15
    if d0: d = rnd.uniform(0, 6.28)
    # Filter einzeln zuschalten, sonst bleibt fast nie ein Wegpunkt uebrig
    if rnd.random() < 0.6: ftype = 0
    if rnd.random() < 0.6: dist = rnd.choice([0.0, 1e-300, -5.0])
    if rnd.random() < 0.6: d = rnd.choice([-1.0, -1.0, -0.0])
    pfx = rnd.choice(PREFIX) if rnd.random() < 0.4 else b''
    loc = off(o, rnd.choice([0, 0, 1000, 50000]), rnd.uniform(0, 6.28))
    return "%d %d %d %d %s %s %s %s %s %d %s" % (rnd.randrange(3), rnd.randrange(3), rnd.randrange(4), ftype, hx(pfx),
                                                  h(dist), h(d), h(loc[0]), h(loc[1]), len(ws), " ".join(ws))
for _ in range(N):
    print(fall().strip())
