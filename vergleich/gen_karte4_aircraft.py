#!/usr/bin/env python3
# Generator karte4_aircraft: Zufall + Grenzfaelle (Zeilenformat siehe drv_karte4_aircraft.cpp).
import random, struct, math, sys

N = int(sys.argv[1]) if len(sys.argv) > 1 else 2000
R = random.Random(20261208 + N + 2)

def h(x):
    return '%016x' % struct.unpack('>Q', struct.pack('>d', x))[0]

def ang():
    c = R.random()
    if c < 0.1: return 0.0
    if c < 0.2: return math.pi / 2
    if c < 0.3: return -math.pi
    if c < 0.35: return -math.pi / 2
    if c < 0.4: return 2 * math.pi
    if c < 0.45: return math.pi / 4
    return R.uniform(-7.0, 7.0)

def pos():
    c = R.random()
    if c < 0.08: return R.choice([32767, 32768, -32768, -32769, 40000, -70000, 65536])
    if c < 0.2: return R.randint(-100, 700)
    return R.randint(0, 600)

def one():
    sym = R.choice([0, 1, 2, 3, 4, 0, 2])
    terr = R.choice([0, 1])
    s1024 = R.choice([1024, 1024, 512, 1536, 2048, 768, 3000, 100, 0, 5000, 2731])
    pen = R.choice([1024, 512, 2048, 0, 700])
    vpt = R.choice([1024, 512, 2048, 0])
    vdpi = R.choice([96, 160, 300])
    bmp = R.choice([0, 1, 1])
    if bmp:
        tw = R.choice([64, 64, 32, 100, 1, 0, 17, 256]); th = R.choice([64, 48, 32, 100, 1, 0, 33, 256])
        if R.random() < 0.3: tw, th = 64, 64
        aw = R.choice([64, 128, 256, 100, 512]); ah = R.choice([64, 128, 256, 100, 512])
        aw = max(aw, tw, 1); ah = max(ah, th, 1)
        fl = R.choice([0, 1])
    else:
        tw = th = aw = ah = fl = 0
    return "ac %d %d %d %d | %d %d | %d %d %d %d %d %d | %s | %d %d" % (s1024, pen, vpt, vdpi, sym, terr, bmp, tw, th, aw, ah, fl, h(ang()), pos(), pos())

for _ in range(N):
    print(one())
