#!/usr/bin/env python3
# Generator k26_layout: InfoBoxLayout.cpp (Calculate, GetBorder). Aufruf: gen_k26_layout.py <n> [seed]
# Ausgelassen (C++ undefiniert): obsolete Geometrien (3,4,5,10,16,17).
import random, sys

OBSOLETE = {3, 4, 5, 10, 16, 17}
GEOMS = [g for g in range(31) if g not in OBSOLETE]

def dim(r):
    k = r.randint(0, 9)
    if k == 0: return r.choice([0, 1, 2, 3, 5, 7])
    if k == 1: return r.randint(0, 40)
    if k == 2: return r.choice([480, 640, 800, 854, 1080, 1280, 1920, 2400, 2560, 3200])
    if k == 3: return r.choice([2**31 - 1, 2**31 - 2, 2**30, 2**30 + 1, 3 * 10**8, 1431655765, 613566756, 330382099])   # Ueberlauf von 2*w, 3*w, 5*w, 7*w
    if k == 4: return r.randint(0, 100000)
    return r.randint(40, 4000)

def main():
    n = int(sys.argv[1]); seed = int(sys.argv[2]) if len(sys.argv) > 2 else 26
    r = random.Random(seed)
    out = []
    for i in range(n):
        k = r.randint(0, 9)
        if k < 7:
            w = dim(r); h = dim(r)
            if r.random() < 0.15: h = w                       # Hoch/Quer-Grenze
            elif r.random() < 0.1: h = max(0, w + r.choice([-1, 1]))
            l = r.choice([0, 0, 0, r.randint(-50, 50), r.randint(-2**30, 2**30)])
            t = r.choice([0, 0, 0, r.randint(-50, 50), r.randint(-2**30, 2**30)])
            if w > 0 and l + w > 2**31 - 1: l = 0
            if h > 0 and t + h > 2**31 - 1: t = 0
            if r.random() < 0.12: w = -w; l = 0                     # Breite negativ: right-left als unsigned = riesig
            if r.random() < 0.12: h = -h; t = 0                     # Hoehe negativ
            if r.random() < 0.08:                                    # Extremfall: eine Seite fast 2^32 (negative Ausdehnung), die andere klein oder gleich gross
                a = r.randint(0, 100); b = r.randint(0, 2**31 - 1)
                if r.random() < 0.5: w, h, l, t = -a, -b, 0, 0
                else: w, h, l, t = -b, -a, 0, 0
            g = r.choice(GEOMS) if r.random() < 0.9 else r.choice([31, 32, 100, 200, 255])
            if i < len(GEOMS) * 2 and i < 62: g = GEOMS[(i // 2) % len(GEOMS)]
            out.append("L %d %d %d %d %d" % (l, t, l + w, t + h, g))
        else:
            g = r.choice(GEOMS) if r.random() < 0.9 else r.choice([31, 40, 255])
            out.append("B %d %d %d" % (g, r.randint(0, 1), r.choice([0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 23, 24, 100, r.randint(0, 30)])))
    # Vollabdeckung: jede Geometrie, beide Ausrichtungen, jeder Index 0..23
    for g in GEOMS:
        for q in (0, 1):
            for i in range(24):
                out.append("B %d %d %d" % (g, q, i))
    print("\n".join(out))

main()
