#!/usr/bin/env python3
# Generator karte2_wind: Zufall + Grenzfaelle (Zeilenformat siehe drv_karte2_wind.cpp).
import random, struct, math, sys

N = int(sys.argv[1]) if len(sys.argv) > 1 else 2000
R = random.Random(20261206 + N)

def h(x):
    return '%016x' % struct.unpack('>Q', struct.pack('>d', x))[0]

def ang():
    c = R.random()
    if c < 0.1: return 0.0
    if c < 0.2: return math.pi / 2
    if c < 0.3: return -math.pi
    return R.uniform(-7.0, 7.0)

def norm():
    c = R.random()
    if c < 0.08: return 0.0
    if c < 0.16: return 0.999999
    if c < 0.22: return 1.0
    if c < 0.30: return R.uniform(0.0, 1.0)
    if c < 0.85: return R.uniform(1.0, 40.0)
    return R.uniform(40.0, 2000.0)

def pos():
    c = R.random()
    if c < 0.08: return R.choice([32767, 32768, -32768, -32769, 40000, -70000, 100000, 65536])
    if c < 0.2: return R.randint(-100, 700)
    return R.randint(0, 600)

def one():
    mode = R.choice([0, 0, 1, 2, 2])
    unit = R.choice([4, 5, 6, 7])
    scale = R.choice([1024, 1024, 512, 1536, 2048, 768, 3000, 100])
    pen = R.choice([1024, 1024, 512, 2048, 1536, 0, 700, 300])
    vpt = R.choice([1024, 1024, 512, 2048, 1536, 0, 700])
    pad = R.choice([2, 2, 0, 1, 5, 9])
    fonth = R.choice([8, 10, 12, 13, 16, 20, 24, 36, 7, 1, 0])
    bold = R.randint(0, 1)
    inv = R.randint(0, 1)
    rl = R.randint(-20, 100); rt = R.randint(-20, 100)
    rr = rl + R.randint(0, 600); rb = rt + R.randint(0, 500)
    style = R.choice([0, 1, 2, 0, 1])
    wa = 1 if R.random() < 0.85 else 0
    ea = 1 if R.random() < 0.4 else 0
    src = R.randint(0, 4)
    bidx = R.randint(0, 4)
    width = R.choice([0, 3, 6, 6, 12, 40])
    length = R.choice([0, 1, 5, 20, 21, 40, 100, 3000])
    tail = R.choice([0, 3, 3, 10, 50, 5000])
    off = R.choice([0, 23, 23, -10, 100, -5000])
    arr = R.choice([0, 100, 100, 1024, 50, 2000])
    return "wind %d %d %d %d %d %d %d %d %d | %s %d %d %d %d %d %d %d | %d %s %s %d %d %s %s | %d %d %d %d %d %d" % (
        mode, unit, scale, pen, vpt, pad, fonth, bold, inv,
        h(ang()), pos(), pos(), rl, rt, rr, rb, style,
        wa, h(ang()), h(norm()), src, ea, h(ang()), h(norm()),
        bidx, width, length, tail, off, arr)

for _ in range(N):
    print(one())
