#!/usr/bin/env python3
# Generator karte1_proj: Zufall + Grenzfaelle fuer Projektion (Zeilenformat siehe drv_karte1_proj.cpp).
# Alle int-Casts bleiben im sicheren Bereich (Rotation: |x|+|y| < 2e6, sonst Ganzzahl-Ueberlauf = UB im C++).
import random, struct, math, sys

N = int(sys.argv[1]) if len(sys.argv) > 1 else 2000
R = random.Random(20261206 + N)
PI = math.pi
REARTH = 6371000.0
SCALE_LIST = [100, 130, 170, 220, 290, 370, 480, 630, 820, 1100, 1400, 1800, 2300, 3000, 3900, 5100, 6700,
              8700, 11000, 15000, 19000, 25000, 32000, 42000, 54000, 71000, 92000, 120000, 160000, 200000,
              260000, 340000, 440000, 580000, 750000, 1000000, 1300000, 1600000, 2100000, 2800000, 3600000,
              4000000]

def h(x):
    if x != x:
        return "nan"
    return '%016x' % struct.unpack('>Q', struct.pack('>d', x))[0]

def hf(x):
    return '%08x' % struct.unpack('>I', struct.pack('>f', x))[0]

def rad(deg):
    return deg * PI / 180.0

def logu(a, b):
    return math.exp(R.uniform(math.log(a), math.log(b)))

def pick_angle():
    c = R.random()
    if c < 0.45:
        return R.choice([0.0, -0.0, rad(90), rad(180), rad(270), rad(359.999), rad(-90), rad(-180), rad(-0.001),
                         rad(0.001), rad(45), rad(-45), rad(360), rad(720), rad(-359.999), 1e-9, -1e-9,
                         rad(89.999), rad(90.001), rad(179.999), rad(180.001), rad(269.999), rad(270.001)])
    if c < 0.5:
        return R.uniform(-4 * PI, 4 * PI)
    return R.uniform(-PI, 2 * PI)

def pick_loc():
    c = R.random()
    if c < 0.35:
        lon = R.choice([0.0, -0.0, PI, -PI, rad(179.9999), rad(-179.9999), rad(180.0001), rad(-180.0001), rad(179.99), rad(-179.99)])
        lat = R.choice([0.0, -0.0, PI / 2, -PI / 2, rad(89.99), rad(-89.99), rad(89.9999), rad(80), rad(-80), rad(79.99), rad(80.01), rad(60), rad(-45)])
        if R.random() < 0.5:
            lat = R.uniform(-PI / 2, PI / 2)
        if R.random() < 0.3:
            lon = R.uniform(-PI, PI)
        return lon, lat
    if c < 0.4:
        return R.uniform(-2 * PI, 2 * PI), R.uniform(-PI / 2, PI / 2)
    return R.uniform(-PI, PI), math.asin(R.uniform(-0.99, 0.99))

def norm_pi(x):
    # auf [-pi, pi]
    y = math.fmod(x, 2 * PI)
    if y > PI:
        y -= 2 * PI
    elif y < -PI:
        y += 2 * PI
    return y

class P:
    """Zustand einer Projektion (nur zur Erzeugung sicherer Eingaben)"""
    def __init__(self):
        self.scale = 1.0
        self.w = self.h = 0
        self.ox = self.oy = 0
        self.loc = None
        self.s1024 = 1024
        self.ang = 0.0

    def draw(self):
        return REARTH * self.scale

    def factor(self):
        return min(self.w, self.h) // 8

    def lscale(self):
        return (self.w * self.s1024) >> 10 & 0xffffffff

    def est(self, glon, glat):
        """geschaetzte Bildpunkte x,y vor der Drehung (None bei Unsicherheit)"""
        dlon = norm_pi((self.loc[0] - glon))
        dlat = max(-PI / 2, min(PI / 2, self.loc[1] - glat))
        x = math.cos(glat) * dlon * self.draw()
        y = dlat * self.draw()
        return x, y

    def safe(self, glon, glat, lim=8.5e5):
        x, y = self.est(glon, glat)
        return abs(x) < lim and abs(y) < lim

    def find_scale(self, value):
        f = self.factor()
        if f <= 0 or self.lscale() <= 0:
            return None
        d = value * self.lscale() / f
        if not (0 <= d < 4.0e9):
            return None
        d = int(d)
        for i, v in enumerate(SCALE_LIST):
            if d < v:
                if i == 0:
                    return 0
                return i - (1 if d < (v + SCALE_LIST[i - 1]) // 2 else 0)
        return len(SCALE_LIST) - 1

    def calc_scale(self, i):
        return SCALE_LIST[i] * self.factor() / self.lscale()

def gpoint(p, vis_bias=0.6):
    """Geo-Punkt, dessen Bildpunkt im sicheren Bereich liegt"""
    for _ in range(30):
        c = R.random()
        if c < vis_bias:
            span = max(p.w, p.h, 10)
            px = R.uniform(-1.3, 1.3) * span if R.random() < 0.8 else R.choice([0, -1, 1, p.w, -p.w, p.w - 1, p.h, p.h - 1])
            py = R.uniform(-1.3, 1.3) * span if R.random() < 0.8 else R.choice([0, -1, 1, p.w, -p.w, p.w - 1, p.h, p.h - 1])
            if R.random() < 0.3:
                px = math.floor(px) + 0.5
                py = math.floor(py) + 0.5
            if R.random() < 0.2:
                px, py = math.floor(px), math.floor(py)
            d = p.draw()
            glat = p.loc[1] - py / d
            glat = max(-PI / 2, min(PI / 2, glat))
            cl = max(math.cos(glat), 1e-3)
            glon = p.loc[0] - px / (d * cl)
        elif c < 0.85:
            glon, glat = pick_loc()
        else:
            glon = p.loc[0] + R.uniform(-1e-3, 1e-3)
            glat = max(-PI / 2, min(PI / 2, p.loc[1] + R.uniform(-1e-3, 1e-3)))
        if p.safe(glon, glat):
            return glon, glat
    return p.loc[0], p.loc[1]

def spix(lim=4.5e5):
    c = R.random()
    if c < 0.5:
        return R.randint(-2000, 2000)
    if c < 0.8:
        return R.randint(-int(lim), int(lim))
    return R.choice([0, -1, 1, 4999, -4999, int(lim), -int(lim)])

def proj_case():
    p = P()
    ops = []
    kind = R.random()
    tiny = kind < 0.04            # kleine Flaeche (< 8): Aufloesungsfaktor 0
    invalid_loc = 0.04 <= kind < 0.08   # keine Position: ungueltige Projektion
    p.s1024 = R.choice([1024, 1024, 1024, 512, 2048, 768, 1536, 4096, 256, 1000, 1025])
    ops.append("L %d" % p.s1024)
    # Bildschirm
    mode = R.random()
    if mode < 0.55:
        if tiny:
            p.w, p.h = R.randint(1, 20), R.randint(1, 20)
        else:
            p.w, p.h = R.choice([(480, 800), (800, 480), (1080, 2400), (2400, 1080), (320, 240), (1, 1), (8, 8), (7, 100), (100, 7), (4000, 4000)] + [(R.randint(8, 3000), R.randint(8, 3000))] * 5)
        ops.append("Z %d %d" % (p.w, p.h))
    else:
        l, t = R.randint(-300, 300), R.randint(-300, 300)
        if tiny:
            p.w, p.h = R.randint(1, 20), R.randint(1, 20)
        else:
            p.w, p.h = R.randint(8, 3000), R.randint(8, 3000)
        ops.append("R %d %d %d %d" % (l, t, l + p.w, t + p.h))
    # Ursprung
    if R.random() < 0.8:
        p.ox, p.oy = R.randint(-100, p.w + 100), R.randint(-100, p.h + 100)
        if R.random() < 0.3:
            p.ox, p.oy = p.w // 2, p.h // 2
    else:
        p.ox, p.oy = spix(), spix()
    ops.append("O %d %d" % (p.ox, p.oy))
    # Maßstab
    can_list = p.factor() > 0 and p.lscale() > 0
    sm = R.random()
    if sm < 0.45 or not can_list:
        p.scale = R.choice([1.0, 0.5, 0.1, 0.01, 2.0, 1e-4, 1e-5]) if R.random() < 0.3 else logu(1e-5, 20.0)
        ops.append("S %s" % h(p.scale))
    elif sm < 0.7:
        v = None
        if R.random() < 0.4:   # Grenzfall: gewuenschter Wert genau auf der Mitte zweier Stufen
            k = R.randint(1, 41); mid = (SCALE_LIST[k] + SCALE_LIST[k - 1]) // 2
            for dv in (0, 1, -1, 2, -2):
                cand = (mid + dv) * p.factor() / p.lscale()
                for _ in range(6):
                    if int(cand * p.lscale() / p.factor()) == mid + dv:
                        v = cand; break
                    cand = math.nextafter(cand, 1e18)
                if v is not None: break
        if v is not None:
            pass
        else:
          v = R.choice([R.choice(SCALE_LIST), R.choice(SCALE_LIST) + 0.5, 50.0, 99.9999, 4000000.0, 4000001.0, 9e6,
                      0.0, (SCALE_LIST[5] + SCALE_LIST[6]) // 2 - 1e-9, (SCALE_LIST[5] + SCALE_LIST[6]) // 2,
                      (SCALE_LIST[12] + SCALE_LIST[11]) // 2 + 0.0]) if R.random() < 0.6 else logu(30, 6e6)
        i = p.find_scale(v)
        if i is None:
            p.scale = 1.0
            ops.append("S %s" % h(1.0))
        else:
            ops.append("M %s" % h(v))
            p.scale = p.factor() / p.calc_scale(i)
    elif sm < 0.85:
        x = logu(5, 1e7)
        p.scale = p.factor() / x
        ops.append("F %s" % h(x))
    else:
        rr = logu(100, 5e6)
        ops.append("Q %s" % h(rr))
        p.scale = min(p.w, p.h) / (rr * 2.0)
    if p.scale <= 0 or p.scale != p.scale:
        p.scale = 1.0
    # Position + Drehung
    if invalid_loc:
        pass
    else:
        p.loc = pick_loc()
        ops.append("G %s %s" % (h(p.loc[0]), h(p.loc[1])))
        # normalisierte Laenge fuer die Schaetzung
        p.loc = (norm_pi(p.loc[0]), p.loc[1])
    a = pick_angle()
    ops.append("A %s" % h(a))
    if R.random() < 0.15:   # Reihenfolge: Maßstab nach Drehung nochmal
        pass
    if R.random() < 0.85:
        ops.append("U")
    if p.loc is None:
        ops.append("c")
        if R.random() < 0.5:
            ops.append("p %d %d" % (R.randint(-5, p.w + 5), R.randint(-5, p.h + 5)))
        return "proj " + " ".join(ops)
    # Abfragen
    nq = R.randint(2, 9)
    for _ in range(nq):
        c = R.random()
        if c < 0.25:
            g = gpoint(p)
            ops.append("g %s %s" % (h(g[0]), h(g[1])))
        elif c < 0.42:
            ops.append("s %d %d" % (spix() if R.random() < 0.4 else R.randint(-50, p.w + 50), spix() if R.random() < 0.4 else R.randint(-50, p.h + 50)))
        elif c < 0.58:
            g = gpoint(p, 0.8)
            ops.append("v %s %s" % (h(g[0]), h(g[1])))
        elif c < 0.68:
            ops.append("p %d %d" % (R.choice([0, -1, 1, p.w - 1, p.w, p.w + 1, R.randint(-10, p.w + 10)]), R.choice([0, -1, 1, p.h - 1, p.h, p.h + 1, R.randint(-10, p.h + 10)])))
        elif c < 0.76:
            x = R.choice([0, 1, -1, 100, -100, R.randint(-500000, 500000)])
            m = R.choice([0.0, 0.4999999, 0.5, 1.5, 2.5, 1234.5, logu(1, 1e6)])
            if p.scale * m > 1e9:
                m = 1.0
            ops.append("d %d %s %s" % (x, h(m), h(pick_angle())))
        elif c < 0.82:
            ops.append("r %d %d" % (R.randint(-300000, 300000) if R.random() < 0.3 else R.randint(-2000, 2000), R.randint(-300000, 300000) if R.random() < 0.3 else R.randint(-2000, 2000)))
        elif c < 0.86:
            ops.append("W %d" % R.randint(0, 2))
        elif c < 0.9 and can_list:
            ops.append("C %d" % R.randint(0, 41))
        elif c < 0.95 and can_list:
            v = logu(30, 6e6)
            if p.find_scale(v) is not None:
                ops.append("T %s %d" % (h(v), R.choice([-1, 1, 0, -50, 50, 3, -3, 41, -41, 42, -42, 100, -100])))
        else:
            ops.append("c")
    if R.random() < 0.5:
        ops.append("c")
    return "proj " + " ".join(ops)

def chart_case():
    w, h_ = R.randint(8, 3000), R.randint(8, 3000)
    l, t = R.randint(-200, 200), R.randint(-200, 200)
    lat = R.choice([R.uniform(-80, 80), R.uniform(-89.9, 89.9), 0.0, 89.9, -89.9, 45.0])
    lon = R.choice([R.uniform(-180, 180), 179.99, -179.99, 180.0, 0.0])
    span = R.choice([0.0, 0.001, 0.05, 0.5, 2.0, 10.0, 40.0])
    dn, ds = R.uniform(0, span), R.uniform(0, span)
    de, dw = R.uniform(0, span), R.uniform(0, span)
    north = min(90.0, lat + dn)
    south = max(-90.0, lat - ds)
    east = min(180.0, lon + de)
    west = max(-180.0, lon - dw)
    if R.random() < 0.1:
        west, east = east, west
    fac = R.choice([1.1, 1.3, 1.0, 2.0, 0.5, R.uniform(0.2, 3)])
    mode = R.randint(0, 1)
    return "chart %d %d %d %d %s %s %s %s %s %d" % (l, t, l + w, t + h_, h(rad(west)), h(rad(north)), h(rad(east)), h(rad(south)), h(fac), mode)

def cmp_case():
    ops = []
    base = P()
    base.scale = logu(1e-4, 0.5)
    base.loc = pick_loc()
    base.loc = (norm_pi(base.loc[0]), base.loc[1])
    base.w, base.h = R.randint(50, 1500), R.randint(50, 1500)
    base.ox, base.oy = R.randint(0, base.w), R.randint(0, base.h)
    a = pick_angle()
    def B(s, scale, loc, ang, w, h_, ox, oy):
        return "B %d %s %s %s %s %d %d %d %d" % (s, h(loc[0]), h(loc[1]), h(ang), h(scale), w, h_, ox, oy) if False else \
               "B %d %s %s %s %s %d %d %d %d" % (s, h(loc[0]), h(loc[1]), h(ang), h(scale), w, h_, ox, oy)
    ops.append(B(0, base.scale, base.loc, a, base.w, base.h, base.ox, base.oy))
    # zweites Fenster: kleine Abweichung in Pixeln
    k = R.choice([0.0, 0.2, 0.9, 0.999, 1.0, 1.001, 1.5, 3.0, 50.0])
    d = base.draw()
    dlat = R.choice([-1, 1]) * k / d if R.random() < 0.5 else 0.0
    dlon = R.choice([-1, 1]) * k / d if R.random() < 0.5 or dlat == 0 else 0.0
    loc2 = (base.loc[0] + dlon, max(-PI / 2, min(PI / 2, base.loc[1] + dlat)))
    scale2 = base.scale * R.choice([1.0, 1.0, 1.0001, 1.5])
    ang2 = a if R.random() < 0.7 else pick_angle()
    ox2, oy2 = base.ox, base.oy
    if R.random() < 0.4:   # Grenzfall: Verschiebung um genau ein Pixel, Drehung 0 (Abstand kann max_delta genau treffen)
        scale2, loc2, ang2 = base.scale, base.loc, a
        ox2 += R.choice([-1, 1, 0, 2, -2]); oy2 += R.choice([0, 0, 1, -1])
        if R.random() < 0.7:
            a = 0.0; ang2 = 0.0
            ops[0] = B(0, base.scale, base.loc, a, base.w, base.h, base.ox, base.oy)
    ops.append(B(1, scale2, loc2, ang2, base.w, base.h, ox2, oy2))
    seq = ["N 0 0"] if R.random() < 0.9 else []
    seq.append("N 1 1")
    n = R.randint(2, 8)
    for _ in range(n):
        seq.append(R.choice(["Y 0 1", "Y 1 0", "Y 0 0", "Yp 0 1", "Yp 0 0", "Yp 1 0", "Z 0 1", "Z 1 0", "Zp 0 1", "Zp 1 1", "X 0", "X 1", "D 0", "D 1", "N 0 1", "N 1 0", "Y 0 1"]))
    if R.random() < 0.3:
        seq.insert(R.randint(0, len(seq)), B(0, base.scale * 2, base.loc, a, base.w, base.h, base.ox, base.oy))
    # Y/Z auf nie gesetzten Vergleich: Standardzustand (max_delta -1) wird ebenfalls geprueft
    allops = ops + seq
    return "cmp %d %s" % (len(allops), " ".join(allops))

def rv(lim=1000000):
    c = R.random()
    if c < 0.35:
        return R.randint(-100, 100)
    if c < 0.5:
        return R.choice([0, 1, -1, 2, -2, 3, -3, 5, -5, 7, -7])
    return R.randint(-lim, lim)

def dim_case():
    if R.random() < 0.4:
        l = rv(); t = rv(); r = l + R.randint(-50, 400); b = t + R.randint(-50, 400)
    else:
        l, t, r, b = rv(), rv(), rv(), rv()
    if R.random() < 0.5:
        l2 = l + R.randint(-60, 60); t2 = t + R.randint(-60, 60); r2 = r + R.randint(-60, 60); b2 = b + R.randint(-60, 60)
    else:
        l2, t2, r2, b2 = rv(), rv(), rv(), rv()
    if R.random() < 0.15:
        l2, t2, r2, b2 = l, t, r, b
    def un(lim=1000000):
        c = R.random()
        if c < 0.3:
            return R.randint(0, 50)
        if c < 0.4:
            return R.choice([0, 1, 2, 3, 5, 7])
        return R.randint(0, lim)
    w, h_ = un(), un()
    px, py, v = rv(), rv(), rv()
    if R.random() < 0.2:
        v = R.choice([l, r, t, b, (l + r) // 2, (t + b) // 2, l + 1, r - 1])
    bw = R.choice([0, 1, 0x7fffffff, 0x80000000, 0xffffffff, 0x80000001, R.randint(0, 0xffffffff), R.randint(0, 0xffffffff)])
    bh = R.choice([0, 1, 0x7fffffff, 0x80000000, 0xffffffff, 0x80000001, R.randint(0, 0xffffffff), R.randint(0, 0xffffffff)])
    fw, fh = R.randint(0, 1000000), R.randint(0, 1000000)
    f = R.choice([0.5, 1.0, 1.5, 2.0, 2.5, 0.75, 0.3333333, 1.0000001, 3.7, 1000.0, 0.001, R.uniform(0.01, 300)])
    f = struct.unpack('>f', struct.pack('>f', f))[0]
    return "dim %d %d %d %d %d %d %d %d %d %d %d %d %d %d %d %d %d %s" % (l, t, r, b, l2, t2, r2, b2, w, h_, px, py, v, bw, bh, fw, fh, hf(f))

def cmp_shift_case():
    # gleiche Karte, Ursprung um genau 1 Pixel verschoben, Drehung 0: Abstand trifft max_delta genau (Grenzvergleich <=)
    lon = R.uniform(-3, 3); lat = R.uniform(-1.4, 1.4); sc = logu(1e-4, 0.3)
    w, hh = R.randint(50, 1500), R.randint(50, 1500)
    ox, oy = R.randint(0, w), R.randint(0, hh)
    dx, dy = R.choice([(1, 0), (-1, 0), (0, 1), (0, -1), (1, 1)])
    seq = "N 0 0 N 1 1 Y 0 1 Y 1 0 Yp 0 1"
    return "cmp 7 B 0 %s %s %s %s %d %d %d %d B 1 %s %s %s %s %d %d %d %d %s" % (
        h(lon), h(lat), h(0.0), h(sc), w, hh, ox, oy, h(lon), h(lat), h(0.0), h(sc), w, hh, ox + dx, oy + dy, seq)

# feste Anfangsfaelle (Grenzfaelle, die der Zufall selten trifft)
fixed = [
    "proj L 1024;S " and None,
]
# Grenzfaelle: Verschiebung um 1 Pixel, bei denen der Abstand das max_delta der Vergleichsprojektion genau trifft
# (zufaellig erst bei ca. 0,7 % der Verschiebungsfaelle; gefunden mit 20000 Zufallsfaellen)
GRENZ_CMP = ['cmp 7 B 0 40067042be937c96 3fc31ea4c89834e8 0000000000000000 3f6a200abcdd8b3b 418 1158 197 501 B 1 40067042be937c96 3fc31ea4c89834e8 0000000000000000 3f6a200abcdd8b3b 418 1158 198 501 N 0 0 N 1 1 Y 0 1 Y 1 0 Yp 0 1', 'cmp 7 B 0 40002883d1ddc57a 3fea796ba22fe7f4 0000000000000000 3fd1453cdcb65eb7 280 620 42 533 B 1 40002883d1ddc57a 3fea796ba22fe7f4 0000000000000000 3fd1453cdcb65eb7 280 620 43 533 N 0 0 N 1 1 Y 0 1 Y 1 0 Yp 0 1', 'cmp 7 B 0 bff2a3f9cac3a8d0 3fbebf807cab5b80 0000000000000000 3f7d30857d72ceca 1250 278 355 58 B 1 bff2a3f9cac3a8d0 3fbebf807cab5b80 0000000000000000 3f7d30857d72ceca 1250 278 354 58 N 0 0 N 1 1 Y 0 1 Y 1 0 Yp 0 1', 'cmp 7 B 0 c002dcde0d64fe9d 3fefaa6eccd48fc0 0000000000000000 3fc7faf4573eb3bd 260 136 197 88 B 1 c002dcde0d64fe9d 3fefaa6eccd48fc0 0000000000000000 3fc7faf4573eb3bd 260 136 196 88 N 0 0 N 1 1 Y 0 1 Y 1 0 Yp 0 1', 'cmp 7 B 0 bfcbd4fec555d420 3fcd73c7cbd909e8 0000000000000000 3f445c2c01b06ec8 1299 382 1221 198 B 1 bfcbd4fec555d420 3fcd73c7cbd909e8 0000000000000000 3f445c2c01b06ec8 1299 382 1222 198 N 0 0 N 1 1 Y 0 1 Y 1 0 Yp 0 1', 'cmp 7 B 0 3fd0caac6ad26f30 3fed3c67af4950cc 0000000000000000 3f9430fb0c4ab72f 137 955 79 815 B 1 3fd0caac6ad26f30 3fed3c67af4950cc 0000000000000000 3f9430fb0c4ab72f 137 955 80 815 N 0 0 N 1 1 Y 0 1 Y 1 0 Yp 0 1', 'cmp 7 B 0 c005308800cbe10e bfe19fbd79ebf8c1 0000000000000000 3fbd85d409a74fb2 557 858 63 352 B 1 c005308800cbe10e bfe19fbd79ebf8c1 0000000000000000 3fbd85d409a74fb2 557 858 64 352 N 0 0 N 1 1 Y 0 1 Y 1 0 Yp 0 1', 'cmp 7 B 0 3fe7eb10d1838820 3fe6d928fa76c800 0000000000000000 3f49b8d8c7420860 1444 1485 1079 614 B 1 3fe7eb10d1838820 3fe6d928fa76c800 0000000000000000 3f49b8d8c7420860 1444 1485 1080 614 N 0 0 N 1 1 Y 0 1 Y 1 0 Yp 0 1', 'cmp 7 B 0 bfd9e8e17c2b3380 3ff0661c28842c14 0000000000000000 3f4e6b7cf022fc21 766 778 470 515 B 1 bfd9e8e17c2b3380 3ff0661c28842c14 0000000000000000 3f4e6b7cf022fc21 766 778 471 515 N 0 0 N 1 1 Y 0 1 Y 1 0 Yp 0 1', 'cmp 7 B 0 3f90f3edd41e7800 3fda4c1a12e51e14 0000000000000000 3f773688e438ef90 524 561 455 494 B 1 3f90f3edd41e7800 3fda4c1a12e51e14 0000000000000000 3f773688e438ef90 524 561 454 494 N 0 0 N 1 1 Y 0 1 Y 1 0 Yp 0 1', 'cmp 7 B 0 40031a72e6b589e0 3ff0f3da5f262286 0000000000000000 3fcddeed0b02e5bc 810 295 778 25 B 1 40031a72e6b589e0 3ff0f3da5f262286 0000000000000000 3fcddeed0b02e5bc 810 295 779 25 N 0 0 N 1 1 Y 0 1 Y 1 0 Yp 0 1', 'cmp 7 B 0 bff3b7e797653e99 3fcc0a92a6f358d8 0000000000000000 3f5efc01ac6b8fed 110 1054 85 652 B 1 bff3b7e797653e99 3fcc0a92a6f358d8 0000000000000000 3f5efc01ac6b8fed 110 1054 84 652 N 0 0 N 1 1 Y 0 1 Y 1 0 Yp 0 1', 'cmp 7 B 0 bfe382237beacf68 3ff0eaa5e7e3e4cc 0000000000000000 3f8d19c8352f86a4 258 749 53 89 B 1 bfe382237beacf68 3ff0eaa5e7e3e4cc 0000000000000000 3f8d19c8352f86a4 258 749 52 89 N 0 0 N 1 1 Y 0 1 Y 1 0 Yp 0 1', 'cmp 7 B 0 3ff42ca7d111ebf0 3ff055d8589d3a5a 0000000000000000 3f631dc8a0651c79 1017 1366 239 1002 B 1 3ff42ca7d111ebf0 3ff055d8589d3a5a 0000000000000000 3f631dc8a0651c79 1017 1366 238 1002 N 0 0 N 1 1 Y 0 1 Y 1 0 Yp 0 1', 'cmp 7 B 0 bfff70154cd5389d 3fd7af76c5915220 0000000000000000 3f825cea15e5c50b 359 696 68 468 B 1 bfff70154cd5389d 3fd7af76c5915220 0000000000000000 3f825cea15e5c50b 359 696 67 468 N 0 0 N 1 1 Y 0 1 Y 1 0 Yp 0 1', 'cmp 7 B 0 3fefced312efc3cc 3fa6711d6ab49c60 0000000000000000 3f4d13c0400ed5b5 1449 107 529 66 B 1 3fefced312efc3cc 3fa6711d6ab49c60 0000000000000000 3f4d13c0400ed5b5 1449 107 528 66 N 0 0 N 1 1 Y 0 1 Y 1 0 Yp 0 1', 'cmp 7 B 0 4001866c6bdf96b4 3fa3422c3f3eb1e0 0000000000000000 3fbc34ddaf5a7d82 116 548 78 77 B 1 4001866c6bdf96b4 3fa3422c3f3eb1e0 0000000000000000 3fbc34ddaf5a7d82 116 548 77 77 N 0 0 N 1 1 Y 0 1 Y 1 0 Yp 0 1', 'cmp 7 B 0 bfe6b9f5ea11acdc bf993db16f76aec0 0000000000000000 3fcad5bc6e407f6e 140 1112 67 795 B 1 bfe6b9f5ea11acdc bf993db16f76aec0 0000000000000000 3fcad5bc6e407f6e 140 1112 66 795 N 0 0 N 1 1 Y 0 1 Y 1 0 Yp 0 1', 'cmp 7 B 0 3ff92e1b4101e1a8 3fea6209f59c1858 0000000000000000 3f64726eca12d8f1 214 1284 149 687 B 1 3ff92e1b4101e1a8 3fea6209f59c1858 0000000000000000 3f64726eca12d8f1 214 1284 150 687 N 0 0 N 1 1 Y 0 1 Y 1 0 Yp 0 1', 'cmp 7 B 0 bff0cee698ba0845 3ff4bff8b1498e8e 0000000000000000 3fa927fd25974f34 440 1089 53 436 B 1 bff0cee698ba0845 3ff4bff8b1498e8e 0000000000000000 3fa927fd25974f34 440 1089 52 436 N 0 0 N 1 1 Y 0 1 Y 1 0 Yp 0 1', 'cmp 7 B 0 bfe8c53294f961cc 3fee3fff4dc9136c 0000000000000000 3f2799f606be5fc6 129 935 42 123 B 1 bfe8c53294f961cc 3fee3fff4dc9136c 0000000000000000 3f2799f606be5fc6 129 935 41 123 N 0 0 N 1 1 Y 0 1 Y 1 0 Yp 0 1', 'cmp 7 B 0 bfe2f2bf7658cb60 3fcd2a1cd113ec10 0000000000000000 3f66ff52d92dd7f8 193 777 133 348 B 1 bfe2f2bf7658cb60 3fcd2a1cd113ec10 0000000000000000 3f66ff52d92dd7f8 193 777 132 348 N 0 0 N 1 1 Y 0 1 Y 1 0 Yp 0 1', 'cmp 7 B 0 40007f22a6b6b368 3fac8b356a8cc8e0 0000000000000000 3f764d921928a668 1016 663 620 501 B 1 40007f22a6b6b368 3fac8b356a8cc8e0 0000000000000000 3f764d921928a668 1016 663 621 501 N 0 0 N 1 1 Y 0 1 Y 1 0 Yp 0 1', 'cmp 7 B 0 3fff0b4bfb52b9e8 3ff13555d37aeb30 0000000000000000 3f9bbc2dfcdcf3d2 190 447 186 42 B 1 3fff0b4bfb52b9e8 3ff13555d37aeb30 0000000000000000 3f9bbc2dfcdcf3d2 190 447 185 42 N 0 0 N 1 1 Y 0 1 Y 1 0 Yp 0 1']
out = list(GRENZ_CMP[:max(0, min(len(GRENZ_CMP), N // 20))])
for i in range(N - len(out)):
    c = R.random()
    if c < 0.5:
        out.append(proj_case())
    elif c < 0.56:
        out.append(chart_case())
    elif c < 0.72:
        out.append(cmp_case())
    elif c < 0.78:
        out.append(cmp_shift_case())
    else:
        out.append(dim_case())
print("\n".join(out))
