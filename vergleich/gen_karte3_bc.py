#!/usr/bin/env python3
# Generator karte3_bc: Zufall + Grenzfaelle (Zeilenformat siehe drv_karte3_bc.cpp).
import random, struct, math, sys

N = int(sys.argv[1]) if len(sys.argv) > 1 else 2000
R = random.Random(20261207 + N)

def h(x):
    return '%016x' % struct.unpack('>Q', struct.pack('>d', x))[0]

def ang():
    c = R.random()
    if c < 0.1: return 0.0
    if c < 0.2: return math.pi / 2
    if c < 0.3: return -math.pi
    return R.uniform(-7.0, 7.0)

def pos():
    c = R.random()
    if c < 0.08: return R.choice([32767, 32768, -32768, -32769, 40000, -70000, 100000, 65536])
    if c < 0.2: return R.randint(-100, 700)
    return R.randint(0, 600)

def dist():
    c = R.random()
    if c < 0.1: return 0.0
    if c < 0.2: return 0.01
    if c < 0.3: return 0.0099999
    if c < 0.4: return -5.0
    if c < 0.45: return float('nan')
    return R.uniform(0.0, 100000.0)

def one():
    mode = R.choice([0, 1, 1, 2, 2])
    scale = R.choice([1024, 1024, 512, 1536, 2048, 768, 3000, 100, 0])
    pen = R.choice([1024, 1024, 512, 2048, 1536, 0, 700, 300])
    vpt = R.choice([1024, 1024, 512, 2048, 1536, 0, 700, 100000])
    vdpi = R.choice([96, 96, 119, 120, 160, 219, 220, 300, 441, 0])
    tm = R.randint(0, 3); tv = R.randint(0, 1); val = R.choice([0, 0, 0, 1, 2, 3])
    rl = R.randint(-20, 100); rt = R.randint(-20, 100)
    rr = rl + R.randint(0, 600); rb = rt + R.randint(0, 500)
    return "bc %d %d %d %d %d | %s %s %d %d | %d %d %d %s %s | %d %d %d %d %d %d %d %d %d %d" % (
        mode, scale, pen, vpt, vdpi, h(ang()), h(ang()), pos(), pos(),
        tm, tv, val, h(dist()), h(ang()),
        R.randint(0, 2), R.randint(0, 29), R.randint(0, 1), pos(), pos(), rl, rt, rr, rb, R.randint(0, 1))

for _ in range(N):
    print(one())
