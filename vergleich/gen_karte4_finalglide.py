#!/usr/bin/env python3
# Generator karte4_finalglide: Zufall + Grenzfaelle (Zeilenformat siehe drv_karte4_finalglide.cpp).
import random, struct, math, sys

N = int(sys.argv[1]) if len(sys.argv) > 1 else 2000
R = random.Random(20261208 + N + 3)

def h(x):
    return '%016x' % struct.unpack('>Q', struct.pack('>d', x))[0]

def alt():
    c = R.random()
    if c < 0.06: return R.choice([468.0, 467.9999, 468.0001, -468.0, -467.9999, -468.0001, 0.0, -0.0, 0.4999, -0.4999, 0.5, -0.5, 1.0, -1.0])
    if c < 0.10: return R.choice([1e7, -1e7, 2e7, -2e7, 5e6, -5e6, 12345678.0, 9.99999e6])
    if c < 0.45: return R.uniform(-600, 600)
    if c < 0.65: return R.uniform(-3000, 3000)
    if c < 0.75: return R.randint(-1000, 1000) * 1.0
    return R.uniform(-30000, 30000)

def one():
    s1024 = R.choice([1024, 1024, 512, 1536, 2048, 768, 3000, 100, 0])
    pen = R.choice([1024, 1024, 512, 2048, 0, 700])
    vpt = R.choice([1024, 1024, 512, 2048, 1536, 0, 700])
    vdpi = R.choice([96, 160, 300])
    pad = R.choice([2, 2, 0, 1, 4, 7])
    fh = R.choice([8, 12, 14, 16, 20, 24, 33, 40, 0, 1])
    bold = R.randint(0, 1)
    unit = R.choice([9, 9, 9, 10, 10, 11, 0, 1, 8, 27])
    l = R.choice([0, 0, 0, R.randint(-50, 100)])
    t = R.choice([0, 0, R.randint(-100, 300)])
    hh = R.choice([R.randint(1, 1200), R.randint(1, 20), 3000, 3001, 750, 751, 1, 2999])
    w = R.choice([R.randint(1, 200), 18, 30, 100])
    r = l + w; b = t + hh
    tv = R.choice([1, 1, 1, 1, 0])
    val = R.choice([0, 0, 0, 0, 1, 2, 3])
    val0 = R.choice([0, 0, 1, 2, 3, 3])
    a, p, a0, p0 = alt(), alt(), alt(), alt()
    if unit not in (9, 10):                           # grosse Umrechnungsfaktoren (z. B. ft/min x196): Value[10] des Originals darf nicht ueberlaufen
        a, p, a0, p0 = [max(-4e4, min(4e4, x)) for x in (a, p, a0, p0)]
    if R.random() < 0.2: a0 = a                       # gleiche Hoehendifferenz (Gleichheitsfaelle)
    if R.random() < 0.15: p = a; p0 = a0
    if R.random() < 0.15: a0 = a + R.choice([1.0, -1.0, 0.3, 100.0])
    if unit not in (9, 10):
        a0, p0 = [max(-4e4, min(4e4, x)) for x in (a0, p0)]
    reach = R.randint(0, 1); terr = R.choice([0, 0, 1]); pwd = R.randint(0, 1); mc0 = R.choice([1, 1, 0])
    mode = R.choice([0, 0, 0, 1])
    return "fg %d %d %d %d %d | %d %d | %d | %d %d %d %d | %d %d %s %s %d %s %s %d %d %d %d | %d" % (
        s1024, pen, vpt, vdpi, pad, fh, bold, unit, l, t, r, b, tv, val, h(a), h(p), val0, h(a0), h(p0), reach, terr, pwd, mc0, mode)

for _ in range(N):
    print(one())
