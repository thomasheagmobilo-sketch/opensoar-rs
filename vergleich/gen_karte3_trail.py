#!/usr/bin/env python3
# Generator karte3_trail: Zufall + Grenzfaelle (Zeilenformat siehe drv_karte3_trail.cpp).
import random, struct, math, sys

N = int(sys.argv[1]) if len(sys.argv) > 1 else 2000
R = random.Random(20261208 + N)
REARTH = 6371000.0

def h(x):
    return '%016x' % struct.unpack('>Q', struct.pack('>d', x))[0]

def logu(a, b):
    return math.exp(R.uniform(math.log(a), math.log(b)))

def ramp_case():
    n = R.randint(2, 6)
    hs = sorted(R.sample(range(-300, 400), n))
    cols = [(R.randint(0, 255), R.randint(0, 255), R.randint(0, 255)) for _ in range(n)]
    bits = R.choice([0, 1, 2, 3, 4, 5, 6, 6, 6, 7, 8])
    q = list(hs) + [hs[0] - 1, hs[-1] + 1, hs[-1] - 1, hs[0] + 1, -400, 500, 0, 100, 200]
    q += [R.randint(-400, 500) for _ in range(12)]
    q += [R.randint(a, b) for a, b in zip(hs, hs[1:])]
    s = "rp %d %d" % (bits, n)
    for hh, c in zip(hs, cols):
        s += " %d %d %d %d" % (hh, c[0], c[1], c[2])
    return s + " | %d " % len(q) + " ".join(str(x) for x in q)

def trail_case():
    r = R.random()
    mode = 0 if r < 0.6 else 1 if r < 0.7 else 2 if r < 0.78 else 3 if r < 0.86 else 4 if r < 0.96 else 5
    s1024 = R.choice([1024, 1024, 1024, 700, 1500, 2048, 512, 0, 1])
    pen = R.choice([1024, 1024, 2048, 700, 1500, 3000, 512, 0, 1])
    vpt = R.choice([1024, 1024, 1536, 700, 2048, 512, 1])
    vdpi = R.choice([96, 160, 220, 300])
    ty = R.randint(0, 6)
    ln = R.choice([0, 1, 1, 2, 3, 3]) if R.random() < 0.9 else 0
    if mode != 0 and ln == 0:
        ln = 1
    sc = R.randint(0, 1)
    dr = R.randint(0, 1)
    w = R.choice([480, 800, 320, 1080, 100, 640, 16, 1])
    hh = R.choice([800, 480, 600, 1920, 100, 480, 16, 1])
    ox = w // 2 + R.choice([0, 0, 0, 7, -30, 200])
    oy = hh // 2 + R.choice([0, 0, 0, 5, -40, 150])
    mind = min(w, hh)
    factor = max(1, (mind // 8))
    # Massstab (Meter je Karten-Skala) zwischen 300 m und 40000 m, haeufig um die 6000-m-Schwelle
    if R.random() < 0.3:
        mapscale = R.choice([5999.0, 6000.0, 6001.0, 5500.0, 6500.0])
    else:
        mapscale = logu(300.0, 40000.0)
    scale = factor / mapscale  # Pixel je Meter
    if R.random() < 0.05:
        scale = logu(1e-4, 5.0)
    lon = R.uniform(-3.0, 3.0) if R.random() < 0.2 else R.uniform(0.0, 0.3)
    lat = R.uniform(-1.4, 1.4) if R.random() < 0.2 else R.uniform(0.6, 1.0)
    ang = R.choice([0.0, 0.0, math.pi / 2, -math.pi]) if R.random() < 0.4 else R.uniform(-7.0, 7.0)
    # Punkte
    n = R.choice([0, 1, 2, 5, 5, 5, 10, 20, 40, 60]) if R.random() < 0.85 else R.randint(0, 60)
    if mode == 4:
        n = 5
    if mode == 3:
        n = R.randint(0, 14)
    half = math.hypot(w, hh) / 2 / scale
    span = half * R.choice([0.3, 1.0, 2.0, 6.0])
    pts = []
    t = R.choice([0, 0, 5, 100, 1000])
    dense = R.random() < 0.3
    cx = R.uniform(-span, span); cy = R.uniform(-span, span)
    for i in range(n):
        if dense:
            cx += R.uniform(-3, 3) * (mapscale / factor); cy += R.uniform(-3, 3) * (mapscale / factor)
        else:
            cx = R.uniform(-span, span); cy = R.uniform(-span, span)
        if mode in (3, 4) and R.random() < 0.1:
            cx = R.choice([-1, 1]) * 40000.0 / scale
        t += R.choice([0, 1, 1, 2, 5, 10, 30]) if mode in (0, 1) else R.randint(0, 20)
        alt = R.choice([0.0, 500.0, 1000.0, R.uniform(-100, 5000), R.uniform(500, 1000), 4095.5, 20000.0, -500.0])
        var = R.choice([0.0, 0.75, -2.0, 7.5, -5.0, 9.0, -9.0, R.uniform(-9, 9), R.uniform(-3, 3), R.uniform(0, 2)])
        drift = R.choice([0, 0, 1, 128, 255, R.randint(0, 255)])
        pts.append((max(-3.1, min(3.1, lon + cy / REARTH)), max(-1.5, min(1.5, lat + cx / REARTH)), t, alt, var, drift))
    # lon/lat fuer lat-Richtung: x -> lon scaled with cos; hier einfach lat/lon vertauschbar gleichwertig
    pts = [(p[0] / 1.0, p[1], p[2], p[3], p[4], p[5]) for p in pts]
    tmax = pts[-1][2] if pts else 0
    r2 = R.random()
    if pts and r2 < 0.2:
        mint = float(R.choice(pts)[2])
    elif r2 < 0.3:
        mint = float(tmax + 5)
    elif r2 < 0.5:
        mint = 0.0
    else:
        mint = R.uniform(0, max(tmax, 1))
    if R.random() < 0.1:
        mint = float(int(mint)) + R.choice([0.0, 0.5, 0.999999])
    px = R.randint(-50, w + 50); py = R.randint(-50, hh + 50)
    locav = 1 if R.random() < 0.85 else 0
    blon = max(-3.1, min(3.1, lon + R.uniform(-1, 1) * span / REARTH)); blat = max(-1.5, min(1.5, lat + R.uniform(-1, 1) * span / REARTH))
    btime = float(tmax + R.choice([0, 1, 10, 100]))
    if R.random() < 0.1:
        btime = float(R.randint(0, 3000))
    windav = 1 if R.random() < 0.85 else 0
    wbear = R.choice([0.0, math.pi / 2, R.uniform(-7, 7)]); wnorm = R.choice([0.0, 5.0, R.uniform(0, 40), 100.0])
    s = "tr %d %d %d %d %d | %d %d %d %d | %s %s %s %s %d %d %d %d | %s %d %d %d %s %s %s %d %s %s | %d" % (
        mode, s1024, pen, vpt, vdpi, ty, ln, sc, dr, h(scale), h(lon), h(lat), h(ang), w, hh, ox, oy,
        h(mint), px, py, locav, h(blon), h(blat), h(btime), windav, h(wbear), h(wnorm), n)
    for p in pts:
        s += " %s %s %d %s %s %d" % (h(p[0]), h(p[1]), p[2], h(p[3]), h(p[4]), p[5])
    return s

for _ in range(N):
    print(ramp_case() if R.random() < 0.12 else trail_case())
