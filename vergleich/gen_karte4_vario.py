#!/usr/bin/env python3
# Generator karte4_vario: Zufall + Grenzfaelle (Zeilenformat siehe drv_karte4_vario.cpp).
import random, struct, math, sys

N = int(sys.argv[1]) if len(sys.argv) > 1 else 2000
R = random.Random(20261208 + N + 4)

def h(x):
    return '%016x' % struct.unpack('>Q', struct.pack('>d', x))[0]

def v():
    c = R.random()
    if c < 0.10: return R.choice([5.0, -5.0, 4.9999, -4.9999, 5.0001, -5.0001, 0.0, -0.0, 0.15, -0.15, 0.3, 1e-9, -1e-9])
    if c < 0.15: return R.choice([100.0, -100.0, 1e3, -1e3, 55.55, -55.55])
    if c < 0.65: return R.uniform(-6, 6)
    if c < 0.80: return R.randint(-60, 60) / 10.0
    return R.uniform(-30, 30)

def one():
    s1024 = R.choice([1024, 1024, 512, 1536, 2048, 768, 3000, 100, 0])
    pen = R.choice([1024, 1024, 512, 2048, 0, 700])
    vpt = R.choice([1024, 1024, 512, 2048, 1536, 0, 700])
    vdpi = R.choice([96, 160, 300])
    pad = R.choice([2, 2, 0, 1, 4, 7])
    fh = R.choice([8, 12, 14, 16, 20, 24, 33, 40, 0, 1])
    bold = R.randint(0, 1)
    unit = R.choice([7, 7, 7, 4, 5, 8, 8, 6, 9, 0, 27])
    l = R.choice([0, 0, 0, R.randint(-50, 100)])
    t = R.choice([0, 0, R.randint(-100, 300)])
    hh = R.choice([R.randint(1, 1200), R.randint(1, 20), 70, 71, 466, 467, 1, 2, 466, 500])
    w = R.choice([R.randint(1, 300), 18, 30, 100])
    r = l + w + R.choice([0, 0, R.randint(0, 600)]); b = t + hh
    if R.random() < 0.03: b = t                        # Hoehe 0: size_divisor wird gross/unendlich
    br, av, mc = v(), v(), R.choice([R.uniform(-3, 8), R.uniform(0, 5), 0.0, 5.0, 0.5, 1.0, 5.0001, -0.0, -1.0])
    if R.random() < 0.15: av = br
    if R.random() < 0.1: mc = abs(br)
    en = R.randint(0, 1)
    mode = R.choice([0, 0, 0, 1])
    return "vb %d %d %d %d %d | %d %d | %d | %d %d %d %d | %s %s %s %d | %d" % (
        s1024, pen, vpt, vdpi, pad, fh, bold, unit, l, t, r, b, h(br), h(av), h(mc), en, mode)

for _ in range(N):
    print(one())
