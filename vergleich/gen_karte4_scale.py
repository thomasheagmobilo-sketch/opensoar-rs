#!/usr/bin/env python3
# Generator karte4_scale: Zufall + Grenzfaelle (Zeilenformat siehe drv_karte4_scale.cpp).
import random, struct, math, sys

N = int(sys.argv[1]) if len(sys.argv) > 1 else 2000
R = random.Random(20261208 + N)

def h(x):
    return '%016x' % struct.unpack('>Q', struct.pack('>d', x))[0]

def scale():
    c = R.random()
    if c < 0.05: return 1e-9
    if c < 0.10: return 1e3
    if c < 0.15: return 1.0
    if c < 0.2: return 0.1
    return 10 ** R.uniform(-4.5, 1.5)

def geo():
    c = R.random()
    if c < 0.12: return float('nan'), float('nan')      # ungueltig
    if c < 0.18: return 0.0, 0.0
    if c < 0.22: return 4.0, 0.2                        # Laenge ausserhalb
    return R.uniform(-3.1, 3.1), R.uniform(-1.5, 1.5)

def one():
    mode = R.choice([0, 0, 0, 1])
    s1024 = R.choice([1024, 1024, 512, 1536, 2048, 768, 3000, 100, 0])
    pen = R.choice([1024, 1024, 512, 2048, 0, 700])
    vpt = R.choice([1024, 1024, 512, 2048, 1536, 0, 700, 100000])
    vdpi = R.choice([96, 96, 119, 120, 160, 219, 220, 300, 441, 0])
    pad = R.choice([2, 2, 0, 1, 4, 7, 30])
    fh = R.choice([8, 12, 14, 16, 20, 24, 33, 40, 0, 1])
    bold = R.randint(0, 1)
    w = R.choice([1, 10, 50, 100, 320, 480, 800, 1080, 2000, 100000]) if R.random() < 0.2 else R.randint(1, 1200)
    hh = R.randint(1, 1000)
    lon, lat = geo()
    # Einheiten: Entfernung 0..; alle elf Felder (Wertebereiche der Unit-Aufzaehlung zufaellig, gueltig sind meist 0..~30)
    # Einheiten: nur die Entfernungseinheit (Feld 0) wirkt; sie ist KILOMETER(1), NAUTICAL_MILES(2), STATUTE_MILES(3), selten METER(9)/FEET(10)
    units = [R.choice([1, 2, 3, 3, 2, 1, 1, 9, 10])] + [R.randint(0, 27) for _ in range(10)]
    rl = R.randint(-30, 100); rt = R.randint(-30, 100)
    rr = rl + R.choice([0, 1, 5, 30, 60, 100, 300, 600, 1200]) if R.random() < 0.5 else rl + R.randint(0, 800)
    rb = rt + R.randint(0, 700)
    return "ms %d %d %d %d %d | %d %d | %d %d %s %s %s | %s | %d %d %d %d | %d" % (
        s1024, pen, vpt, vdpi, pad, fh, bold, w, hh, h(scale()), h(lon), h(lat), ' '.join(map(str, units)), rl, rt, rr, rb, mode)

for _ in range(N):
    print(one())
