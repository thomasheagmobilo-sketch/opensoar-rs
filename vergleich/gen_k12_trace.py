#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-2.0-or-later
# Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
# Erzeugt Szenarien für drv_k12_trace / drv_k12_contest (TraceComputer, ContestComputer).
# Modus trace (Vorgabe): lange Flüge, Zeitsprünge, ungültige Daten, Teilkopien. Modus contest (MODE='contest'):
# kürzere Flüge mit Solve/SolveExhaustive/SetPredicted/Reset; Zeit streng aufsteigend.
import math, random, struct, sys
MODE = globals().get('MODE', 'trace')
N = int(sys.argv[1]) if len(sys.argv) > 1 else 2000
_src = open(__file__.replace('gen_k12_trace.py', 'gen_contest.py') if 'gen_k12_trace' in __file__ else 'gen_contest.py').read()
_src = _src.split('# cova: zweiter Zufallsstrom')[0]
_src = _src.replace("N = int(sys.argv[1]) if len(sys.argv) > 1 else 2000", "")
exec(_src)
random.seed(1212 if MODE == 'trace' else 2121)
H = lambda x: struct.pack('>d', x).hex()

def scenario():
    if MODE == 'trace':
        n = random.choice([1, 3, 10, 40, 150, 400, 900, 1500, 2600])
        dt0 = random.choice([1, 1, 2, 5, 10])
        kind = random.choice(['walk', 'tri', 'outret', 'zig', 'static'])
        pts = track(kind, n)
        base = 1000 + random.randint(0, 5000)
    else:
        n = random.choice([3, 8, 30, 80, 150, 250, 400])
        dt0 = random.choice([1, 2, 5, 10, 30])
        kind = random.choice(['tri', 'tri', 'outret', 'outret', 'zig', 'walk', 'ties', 'static', 'pent'])
        pts = track(kind, n)
        base = 1000 + random.randint(0, 5000)
    pl = mk_points(pts, dt0)
    clean = MODE == 'trace' and n >= 1500 and random.random() < 0.5   # lange Laeufe ohne Stoerungen: erreicht die Ausduennung (Spurgroesse 1024)
    en = 1 if random.random() < 0.85 else 0
    hc = random.choice([100, 100, 70, 85, 115, 130])
    c = random.randint(0, 14)
    toks = ['K12', str(en), str(hc), str(c), str(len(pl))]
    warp = 0
    for i, (t, lon, lat, alt, va, noise) in enumerate(pl):
        tt = float(t)
        fl = 0x1f  # time, loc, gps, baro, flying; noise-Bit 5 siehe unten
        if MODE == 'trace' and not clean:
            r = random.random()
            if r < 0.02: tt = tt - random.choice([30, 400, 4000, 100000]) if tt > 5000 else tt
            if r > 0.02 and r < 0.05: fl &= ~0x01
            elif r < 0.08: fl &= ~0x02
            elif r < 0.11: fl &= ~0x0c
            elif r < 0.13: fl &= ~0x04
            elif r < 0.15: fl &= ~0x08
            elif r < 0.25: fl &= ~0x10
            tt += random.choice([0.0, 0.0, 0.5, 0.99, 0.25])
        else:
            if random.random() < 0.03: fl &= ~0x10
        if random.random() < 0.6: fl |= 0x20
        a = alt if random.random() > 0.01 else -50.0 + random.random()
        op = ['-']
        if MODE == 'trace':
            r = random.random()
            if r < 0.04 and not clean:
                op = ['LC', str(max(0, int(t) - random.choice([0, 50, 500, 5000, 100000]))), H(lat + random.uniform(-.1, .1)), H(lon + random.uniform(-.1, .1)), H(random.choice([0.0, 50.0, 500.0, 3000.0, 20000.0]))]
            elif r < 0.06: op = ['LA']
            elif r < 0.07 and not clean: op = ['R']
        else:
            r = random.random()
            if r < 0.12: op = ['S']
            elif r < 0.15: op = ['E']
            elif r < 0.20:
                op = ['PD', str(int(pl[-1][0]) + random.randint(20, 400)), H(lon + random.uniform(-.01, .01)), H(lat + random.uniform(-.01, .01)), H(alt), H(va), str(random.randint(0, 255))]
            elif r < 0.215: op = ['R']
            elif r < 0.25: op = ['CS', str(1 if random.random() < 0.9 else 0), str(random.choice([70, 100, 120])), str(random.randint(0, 14))]
        toks += [H(tt), H(lat), H(lon), H(a), H(va), str(noise), str(fl)] + op
    if MODE == 'contest' and random.random() < 0.8:
        # Schluss immer mit Wettbewerbslauf (letzter Schritt ersetzt durch S oder E)
        pass
    return ' '.join(toks)

for _ in range(N):
    print(scenario())
