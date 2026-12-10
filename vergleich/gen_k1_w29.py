#!/usr/bin/env python3
# Eingaben fuer drv_k1_w29: gezielt die Computer-Zweige, die laut w26.md kein Treiber ausgefuehrt hat.
import math, random, sys
from k1_gen_common import h

N = int(sys.argv[1]) if len(sys.argv) > 1 else 2000
rnd = random.Random(2907)

def line(typ, ops):
    return " ".join([typ, str(len(ops))] + ops)

# --------------------------------------------------------------- Welle
LOC, TIM = 64, 128
SRC = [1, 2, 4, 8, 16, 32]

class Flug:
    def __init__(self):
        self.t = rnd.choice([100.0, 3600.0, 40000.0])
        self.lat0 = rnd.choice([50.0, 47.5, -33.0, rnd.uniform(-60, 60), 0.0])
        self.lon0 = rnd.choice([10.0, rnd.uniform(-170, 170), 179.97, -179.99, 0.0])
        self.ops = []
        self.last = (0.0, 0.0)

    def pos(self, east, north):  # Meter ab Ursprung
        lat = self.lat0 + north / 111194.9
        lon = self.lon0 + east / (111194.9 * math.cos(math.radians(self.lat0)))
        return lat, (lon + 180.0) % 360.0 - 180.0

    def step(self, east, north, netto, src, extra=0, dt=1.0):
        self.t += dt
        self.last = (east, north)
        lat, lon = self.pos(east, north)
        self.ops.append(" ".join(["C", str(src | LOC | TIM | extra), h(self.t), h(lat), h(lon), h(netto)]))

    def bein(self, p0, p1, src, n=None):
        n = n or rnd.randint(33, 50)
        netto = rnd.uniform(0.8, 3.0)
        # Vorlauf: erster Aufruf nach dem Einschalten liefert dt=0
        self.step(p0[0], p0[1], 0.1, src)
        for k in range(n):
            f = k / (n - 1)
            self.step(p0[0] + f * (p1[0] - p0[0]), p0[1] + f * (p1[1] - p0[1]), netto, src)
        for k in range(rnd.randint(2, 5)):
            self.step(p1[0], p1[1], -1.0, src)

    def welle(self, a, b, normal, t):
        mid = ((a[0] + b[0]) / 2, (a[1] + b[1]) / 2)
        v = [x for p in (mid, a, b) for x in self.pos(*p)]
        self.ops.append(" ".join(["W"] + [h(x) for x in v] + [h(normal % 360.0), h(t)]))

def richtung(brg, l):
    r = math.radians(brg)
    return (l * math.sin(r), l * math.cos(r))

def w_quellen():
    f = Flug()
    l = rnd.uniform(1500, 8000)
    brg = rnd.uniform(0, 360)
    for k in range(3):
        src = rnd.choice(SRC + [4, 8, 4, 8, 4 | 32, 8 | 16, 2 | 4, 0])
        f.bein((0, k * 300), (richtung(brg, l)[0], k * 300 + richtung(brg, l)[1]), src)
    return line("welle", f.ops)

def w_luecke():
    f = Flug()
    l = rnd.uniform(2000, 9000)
    g = l * rnd.choice([rnd.uniform(0.101, 0.108), rnd.uniform(0.085, 0.125)])
    brg = rnd.choice([90.0, 270.0, 90.0, rnd.uniform(0, 360)])
    n = rnd.randint(33, 45)
    f.bein(richtung(brg, 0), richtung(brg, l), 1, n)
    f.bein(richtung(brg, l + g), richtung(brg, 2 * l + g), 1, n)
    return line("welle", f.ops)

def w_winkel():
    f = Flug()
    l = rnd.uniform(2000, 8000)
    brg = rnd.choice([5.0, 175.0, 355.0, 185.0, rnd.uniform(0, 360)]) + rnd.uniform(-3, 3)
    p1 = richtung(brg, l)
    f.step(0, 0, 0.1, 1)
    f.step(0, 0, 0.1, 1)
    f.welle((0, 0), p1, brg + 90 + rnd.choice([180, -180, 0]) + rnd.uniform(-25, 25), f.t)
    f.bein((rnd.uniform(-100, 100), 0), p1, 1)
    return line("welle", f.ops)

def w_tausch():
    f = Flug()
    l = rnd.uniform(2000, 8000)
    brg = rnd.uniform(30, 150)
    s = rnd.uniform(-0.5, 0.8)
    f.step(0, 0, 0.1, 1)
    f.step(0, 0, 0.1, 1)
    a = richtung(brg, s * l)
    b = richtung(brg, (s + rnd.uniform(0.5, 1.5)) * l)
    # a liegt oestlich von b
    f.welle(b, a, brg + 90 + rnd.uniform(-10, 10), f.t)
    f.bein((0, 0), richtung(brg, l), 1)
    return line("welle", f.ops)

def w_voll():
    f = Flug()
    f.step(0, 0, 0.1, 1)
    f.step(0, 0, 0.1, 1)
    for k in range(rnd.choice([30, 31, 32, 33, 34, 36, 40, 45])):
        n = 40000.0 + k * 20000.0
        f.welle((0, n), (3000, n), 0.0, f.t - (28810.0 if k < 2 and rnd.random() < 0.3 else 0.0))
    f.bein((0, 0), (4000, 0), 1)
    f.step(0, 0, 1.0, 1)
    f.step(100, 0, 1.0, 1)
    f.step(200, 0, 1.0, 1)
    return line("welle", f.ops)

# --------------------------------------------------------------- uebrige Rechner
def gs():
    t, lat, lon = 100.0, 50.0, 10.0
    ops = []
    for k in range(rnd.randint(6, 25)):
        if rnd.random() < 0.2:
            ops.append("R")
        t += rnd.choice([1.0, 1.0, 0.1, 2.0, -1.0, -30.0, 0.0])
        t = max(t, 1.0)
        lat += rnd.uniform(-1e-3, 1e-3)
        lon += rnd.uniform(-1e-3, 1e-3)
        f = LOC | TIM | (1 if rnd.random() < 0.1 else 0)
        if rnd.random() < 0.08:
            f &= ~rnd.choice([LOC, TIM])
        ops.append(" ".join(["C", str(f), h(t), h(lat), h(lon)]))
    return line("gs", ops)

def cac():
    t = 100.0
    ops = []
    for k in range(rnd.randint(8, 60)):
        c = rnd.random()
        if c < 0.12:
            ops.append("R")
        elif c < 0.62:
            t += rnd.choice([1.0, 1.0, 0.0, 5.0, -2.0])
            tt = -1.0 if rnd.random() < 0.12 else t
            ops.append(" ".join(["G", h(tt), h(rnd.uniform(0, 3000)), h(rnd.choice([30.0, 40.0, 5.0, 1.0]))]))
        else:
            ops.append(" ".join(["E", h(t + rnd.choice([0.0, 1.0, 50.0, -5.0])), h(rnd.choice([0.0, 10.0, 60.0]))]))
    return line("cac", ops)

def av():
    t = 100.0
    inf = rnd.random() < 0.5
    ops = []
    for k in range(rnd.randint(5, 30)):
        t += rnd.choice([1.0, 2.5, 1.5, 0.5, 3.5, -1.0, 20000.0])
        tt = t
        if inf and rnd.random() < 0.4:
            tt = float("inf")
        c = rnd.choice([0, 0, 0, 1])
        ops.append(" ".join(["C", h(tt), h(rnd.uniform(-5, 5)), h(rnd.uniform(-5, 5)), str(c), str(c if rnd.random() < 0.9 else 1 - c)]))
    return line("av", ops)

def flug():
    t, lat = 100.0, 50.0
    ops = []
    v = 30.0
    for k in range(rnd.randint(20, 80)):
        if rnd.random() < 0.1:
            v = rnd.choice([0.0, 30.0, 5.0, 25.0])
        t += rnd.choice([1.0, 2.0, 5.0])
        lat += v * 1e-5
        if rnd.random() < 0.08:
            ops.append("F " + h(t))
            continue
        tt = -1.0 if rnd.random() < 0.15 else t
        ops.append(" ".join(["S", h(10.0), h(tt), h(v), h(500 + v * 10), h(lat), h(10.0), h(rnd.choice([1.0, 5.0, 30.0]))]))
    return line("flug", ops)

def pc():
    t = 100.0
    ops = []
    for k in range(rnd.randint(5, 30)):
        if rnd.random() < 0.25:
            w = lambda: rnd.choice([0.0, -1e6, -1.0, -2.0, 10.0, float("nan")])
            ops.append(" ".join(["P", h(w()), h(w()), h(w()), h(w())]))
        t += rnd.choice([1.0, 2.0, 0.0, 5.0])
        tt = float("inf") if rnd.random() < 0.04 else t
        f = TIM | rnd.choice([1, 1, 1, 0]) | rnd.choice([0, 2, 4, 6])
        ops.append(" ".join(["C", str(f), h(tt), h(rnd.uniform(-3, 3))]))
    return line("pc", ops)

def ekf():
    t = 100.0
    ops = []
    wx, wy, tas = rnd.uniform(-10, 10), rnd.uniform(-10, 10), rnd.uniform(25, 45)
    flying = 1
    hd = rnd.uniform(0, 360)
    for k in range(rnd.randint(60, 200)):
        t += 1.0
        hd = (hd + rnd.choice([3.0, 10.0, -5.0])) % 360
        if rnd.random() < 0.02:
            flying = 1 - flying
        elif flying == 0 and rnd.random() < 0.3:
            flying = 1
        vx = tas * math.sin(math.radians(hd)) + wx
        vy = tas * math.cos(math.radians(hd)) + wy
        ops.append(" ".join(["C", str(flying), h(t), h(math.hypot(vx, vy)), h(math.degrees(math.atan2(vx, vy)) % 360), h(tas)]))
    return line("ekf", ops)

def ml(voll):
    t = 1000.0
    ops = []
    for k in range(rnd.randint(205, 240) if voll else rnd.randint(5, 30)):
        t += rnd.choice([1.0, 5.0, 30.0])
        q = rnd.choice([0, 1, 3, 5, 6, 7, 7, 8, 12])
        if not voll or rnd.random() < 0.03:
            age = rnd.choice([0.0, 10.0, 599.0, 600.0, 601.0, 1200.0, 3599.0, 8000.0, -10.0, -4000.0])
            ops.append(" ".join(["S", h(t), str(q), h(t + age)]))
        if voll and rnd.random() < 0.9:
            q = rnd.choice([1, 2, 3, 4, 5, 5, 7])
        ops.append(" ".join(["A", h(t), h(rnd.uniform(0, 360)), h(rnd.uniform(0, 20)), h(rnd.uniform(0, 3000)), str(q)]))
        if voll and k > 195:
            ops.append("G")
    ops.append("G")
    return line("ml", ops)

ARTEN = [w_quellen, w_luecke, w_winkel, w_tausch, w_voll, w_quellen, w_luecke, gs, cac, av, flug, pc, ekf,
         lambda: ml(False), lambda: ml(True), w_winkel, w_tausch, gs, cac, flug]
def ewc():
    ops = []
    for _ in range(rnd.randint(1, 6)):
        ops.append(" ".join(["E", str(rnd.randrange(8)), h(rnd.choice([0.0, 5.0, 100.0])), h(rnd.choice([1.0, 2.0, 50.0]))]))
    return "ewc %d %s" % (len(ops), " ".join(ops))

ARTEN.append(ewc)
for i in range(N):
    print(ARTEN[i % len(ARTEN)]())
