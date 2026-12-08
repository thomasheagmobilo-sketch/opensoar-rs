#!/usr/bin/env python3
# Generator karte4_compass: Zufall + Grenzfaelle (Zeilenformat siehe drv_karte4_compass.cpp).
import random, struct, math, sys

N = int(sys.argv[1]) if len(sys.argv) > 1 else 2000
R = random.Random(20261208 + N + 1)

def h(x):
    return '%016x' % struct.unpack('>Q', struct.pack('>d', x))[0]

def ang():
    c = R.random()
    if c < 0.1: return 0.0
    if c < 0.2: return math.pi / 2
    if c < 0.3: return -math.pi
    if c < 0.35: return -math.pi / 2
    if c < 0.4: return 2 * math.pi
    return R.uniform(-7.0, 7.0)

def pos():
    c = R.random()
    if c < 0.08: return R.choice([32767, 32768, -32768, -32769, 40000, -70000, 100000, 65536])
    if c < 0.2: return R.randint(-100, 700)
    return R.randint(0, 600)

def one():
    mode = R.choice([0, 0, 1, 1, 2])
    s1024 = R.choice([1024, 1024, 512, 1536, 2048, 768, 3000, 100, 0, 5000])
    pen = R.choice([1024, 1024, 512, 2048, 1536, 0, 700, 300])
    vpt = R.choice([1024, 1024, 512, 2048, 0])
    vdpi = R.choice([96, 160, 300])
    if mode == 0:
        l = pos(); t = pos(); r = l + R.randint(0, 700); b = t + R.randint(0, 700)
        if R.random() < 0.15: r = pos()
        a = (l, t, r, b)
    else:
        a = (pos(), pos(), 0, 0)
    return "cp %d %d %d %d | %d %s | %d %d %d %d" % (s1024, pen, vpt, vdpi, mode, h(ang()), *a)

for _ in range(N):
    print(one())
