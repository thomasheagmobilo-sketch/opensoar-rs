#!/usr/bin/env python3
# Generator karte3_track: Zufall + Grenzfaelle (Zeilenformat siehe drv_karte3_track.cpp).
import random, struct, math, sys

N = int(sys.argv[1]) if len(sys.argv) > 1 else 2000
R = random.Random(20261209 + N)

def h(x):
    return '%016x' % struct.unpack('>Q', struct.pack('>d', x))[0]

def ang():
    c = R.random()
    if c < 0.1: return 0.0
    if c < 0.2: return math.pi / 2
    if c < 0.3: return -math.pi
    return R.uniform(-7.0, 7.0)

DEG = math.pi / 180.0

def case():
    mode = 0 if R.random() < 0.2 else 1
    w = R.choice([480, 800, 320, 1080, 100, 640]); hh = R.choice([800, 480, 600, 1920, 100, 480])
    ox = w // 2 + R.choice([0, 0, 7, -30, 200]); oy = hh // 2 + R.choice([0, 0, 5, -40, 150])
    factor = max(1, min(w, hh) // 8)
    scale = factor / math.exp(R.uniform(math.log(300.0), math.log(40000.0)))
    if R.random() < 0.05:
        scale = math.exp(R.uniform(math.log(1e-4), math.log(5.0)))
    lon = R.uniform(0.0, 0.3); lat = R.uniform(0.6, 1.0)
    a = ang()
    trk = ang(); hdg = trk + R.choice([0.0, 2.0 * DEG, 4.9999 * DEG, 5.0 * DEG, 5.0001 * DEG, -4.0 * DEG, math.pi, R.uniform(-7, 7)])
    rate = R.choice([0.0, 0.5 * DEG, 0.9999 * DEG, 1.0 * DEG, 1.0001 * DEG, -1.0 * DEG, 3.0 * DEG, -3.0 * DEG,
                     R.uniform(-30, 30) * DEG, 100.0 * DEG, float('nan'), R.uniform(-0.5, 0.5)])
    tas = R.choice([0.0, 20.0, 30.0, R.uniform(0, 80), -5.0, 300.0])
    s = "tl %d %d %d %d | %d %d | %s %s %s %s %d %d %d %d | %d %d | %d %d %d %s %s %s %s %s | %s %d %d %s %s" % (
        mode, R.choice([1024, 700]), R.choice([1024, 2048]), R.choice([1024, 1536]),
        R.randint(0, 2), R.randint(0, 1),
        h(scale), h(lon), h(lat), h(a), w, hh, ox, oy,
        R.randint(-50, w + 50), R.randint(-50, hh + 50),
        1 if R.random() < 0.9 else 0, 1 if R.random() < 0.9 else 0, 1 if R.random() < 0.85 else 0,
        h(trk), h(hdg), h(lon + R.uniform(-1e-3, 1e-3)), h(lat + R.uniform(-1e-3, 1e-3)), h(tas),
        h(rate), 1 if R.random() < 0.2 else 0, 1 if R.random() < 0.7 else 0,
        h(R.choice([0.0, math.pi / 2, R.uniform(-7, 7)])), h(R.choice([0.0, 5.0, R.uniform(0, 40), 100.0])))
    return s

for _ in range(N):
    print(case())
