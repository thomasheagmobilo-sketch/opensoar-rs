#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-2.0-or-later
# Erzeugt Befehlsfolgen fuer drv_terrain (Differenztest Terrain). Aufruf: gen_terrain.py [szenarien] [seed]
# Jedes Szenario beginnt (ausser proj/wf/ts/hmq) mit "setup" und ist damit unabhaengig vom Rest.
import math, random, struct, sys

N = int(sys.argv[1]) if len(sys.argv) > 1 else 2000
rnd = random.Random(int(sys.argv[2]) if len(sys.argv) > 2 else 20261130)
print("acc 0 0 0 0 1 0 1")  # frisches, nie eingerichtetes Objekt (Overview undefiniert)


def hd(x):
    return struct.pack('>d', x).hex()


def rad(deg):
    return math.radians(deg)


def seedv():
    return rnd.randint(0, 2**40)


# ---------------------------------------------------------------- Geometrie
def geometry(tile_choices, max_tiles, size_min=40, size_max=400, multiple16=True):
    while True:
        ts = rnd.choice(tile_choices)
        tsx = ts
        tsy = rnd.choice([ts, ts, rnd.choice(tile_choices)])
        sx = rnd.randint(size_min, size_max)
        sy = rnd.randint(size_min, size_max)
        ntx = -(-sx // tsx)
        nty = -(-sy // tsy)
        if ntx * nty <= max_tiles:
            break
    lon0 = rnd.uniform(-170, 160)
    lat0 = rnd.uniform(-70, 70)
    w = rnd.choice([0.05, 0.2, 1.0, 3.0, rnd.uniform(0.02, 8.0)])
    h = rnd.choice([0.05, 0.2, 1.0, 3.0, rnd.uniform(0.02, 8.0)])
    lon = [lon0, lon0 + w]
    lat = [lat0, lat0 + h]
    if rnd.random() < 0.15:
        lon.reverse()
    if rnd.random() < 0.15:
        lat.reverse()
    return dict(sx=sx, sy=sy, tsx=tsx, tsy=tsy, ntx=ntx, nty=nty,
                lon=(min(lon), max(lon)), lat=(min(lat), max(lat)),
                lonraw=lon, latraw=lat)


def emit_setup(g):
    print("setup %d %d %d %d %d %d %s %s %s %s" % (
        g['sx'], g['sy'], g['tsx'], g['tsy'], g['ntx'], g['nty'],
        hd(g['lonraw'][0]), hd(g['lonraw'][1]), hd(g['latraw'][0]), hd(g['latraw'][1])))


def tile_rect(g, i):
    gx, gy = i % g['ntx'], i // g['ntx']
    sx, sy = gx * g['tsx'], gy * g['tsy']
    return sx, sy, min(sx + g['tsx'], g['sx']), min(sy + g['tsy'], g['sy'])


def emit_overview(g, undefined_prob=0.1):
    n = g['ntx'] * g['nty']
    order = list(range(n))
    if rnd.random() < 0.3:
        rnd.shuffle(order)
    defined = []
    mode = rnd.choice([0, 1])
    sd = seedv()
    for i in order:
        if rnd.random() < undefined_prob:
            continue
        sx, sy, ex, ey = tile_rect(g, i)
        print("ovtile %d %d %d %d %d %d %d %d %d" % (i, sx, sy, ex, ey, ey - sy, ex - sx, sd + i, mode))
        defined.append(i)
    return sorted(defined)


def emit_load_all(g, defined, rounds=None):
    """poll mit grossem Radius, dann Daten fuer alle Kacheln, finish; wiederholen bis geladen."""
    rounds = rounds or (len(defined) // 16 + 1)
    mode = rnd.choice([0, 1])
    for _ in range(min(rounds, 60)):
        print("poll %d %d %d" % (rnd.randint(0, g['sx']), rnd.randint(0, g['sy']),
                                 rnd.choice([100000, 4000000])))
        print("tdatas %d %d %s" % (seedv(), mode, " ".join(map(str, range(g['ntx'] * g['nty'])))))
        print("finish")


# ---------------------------------------------------------------- Abfragen
def q_cache(g, k):
    sx, sy = g['sx'], g['sy']
    fx, fy = sx << 8, sy << 8
    for _ in range(k):
        r = rnd.random()
        if r < 0.3:
            print("height %d %d" % (rnd.randint(0, sx + 12), rnd.randint(0, sy + 12)))
        elif r < 0.6:
            print("interp %d %d" % (rnd.randint(0, fx + 300), rnd.randint(0, fy + 300)))
        elif r < 0.85:
            x0, y0 = rnd.randint(0, fx - 1), rnd.randint(0, fy - 1)
            x1, y1 = rnd.randint(0, fx - 1), rnd.randint(0, fy - 1)
            if rnd.random() < 0.15:
                x1 = x0
            if rnd.random() < 0.15:
                y1 = y0
            if rnd.random() < 0.05:
                x1, y1 = x0, y0
            print("scan %d %d %d %d %d %d" % (x0, y0, x1, y1, rnd.choice([2, 3, 7, 50, 200, rnd.randint(2, 400)]),
                                              rnd.randint(0, 1)))
        elif r < 0.95:
            fint(sx, sy)
        else:
            gint(sx, sy)


def distinct_points(sx, sy, margin=0):
    while True:
        a = (rnd.randint(-margin, sx - 1 + margin), rnd.randint(-margin, sy - 1 + margin))
        b = (rnd.randint(-margin, sx - 1 + margin), rnd.randint(-margin, sy - 1 + margin))
        if rnd.random() < 0.2:
            b = (a[0], rnd.randint(-margin, sy - 1 + margin))
        if rnd.random() < 0.2:
            b = (rnd.randint(-margin, sx - 1 + margin), a[1])
        if a != b:
            return a, b


def fint(sx, sy):
    a, b = distinct_points(sx, sy)
    print("fint %d %d %d %d %d %d %d %d %d %d" % (
        a[0], a[1], b[0], b[1], rnd.randint(-100, 4500), rnd.randint(-100, 4500),
        rnd.choice([0, 1, 100, 4096, rnd.randint(0, 40000)]), rnd.randint(0, 6000),
        rnd.choice([0, 10, rnd.randint(0, 300)]), rnd.randint(0, 1)))


def gint(sx, sy):
    a, b = distinct_points(sx, sy)
    print("gint %d %d %d %d %d %d %d" % (
        a[0], a[1], b[0], b[1], rnd.randint(-100, 4500),
        rnd.choice([0, 1, 100, 4096, rnd.randint(0, 40000)]), rnd.randint(-100, 4500)))


def geo_pt(g, margin):
    w = g['lon'][1] - g['lon'][0]
    h = g['lat'][1] - g['lat'][0]
    lon = rnd.uniform(g['lon'][0] - margin * w, g['lon'][1] + margin * w)
    lat = rnd.uniform(g['lat'][0] - margin * h, g['lat'][1] + margin * h)
    return rad(lon), rad(lat)


def q_map(g, k):
    for _ in range(k):
        r = rnd.random()
        margin = rnd.choice([0, 0, 0.05, 0.3])
        p = geo_pt(g, margin)
        if r < 0.2:
            print("mheight %s %s" % (hd(p[0]), hd(p[1])))
        elif r < 0.4:
            print("minterp %s %s" % (hd(p[0]), hd(p[1])))
        elif r < 0.6:
            q = geo_pt(g, margin) if rnd.random() > 0.05 else p
            print("mscan %s %s %s %s %d %d" % (hd(p[0]), hd(p[1]), hd(q[0]), hd(q[1]),
                                               rnd.choice([2, 5, 40, 100, rnd.randint(2, 300)]), rnd.randint(0, 1)))
        elif r < 0.78:
            q = geo_pt(g, margin)
            print("mfint %s %s %d %s %s %d %d %d %d" % (
                hd(p[0]), hd(p[1]), rnd.randint(-100, 4500), hd(q[0]), hd(q[1]), rnd.randint(-100, 4500),
                rnd.randint(0, 5000), rnd.randint(0, 6000), rnd.choice([0, 30, rnd.randint(0, 300)])))
        elif r < 0.9:
            q = geo_pt(g, margin)
            print("mgint %s %s %d %d %s %s %d" % (
                hd(p[0]), hd(p[1]), rnd.randint(-100, 4500), rnd.randint(0, 5000), hd(q[0]), hd(q[1]),
                rnd.randint(-100, 4500)))
        else:
            hr = rad(g['lat'][1] - g['lat'][0])
            pmax = int(0.3 * g['sy'] / (362.0 * hr))
            print("mmisc %s %s %d" % (hd(p[0]), hd(p[1]), rnd.randint(0, max(0, min(pmax, 1000)))))


# ---------------------------------------------------------------- Szenarien
def sc_proj():
    for _ in range(8):
        lon0 = rnd.uniform(-175, 170)
        lat0 = rnd.uniform(-75, 75)
        w = rnd.choice([0.02, 0.1, 1.0, 5.0, rnd.uniform(0.02, 9.0)])
        h = rnd.choice([0.02, 0.1, 1.0, 5.0, rnd.uniform(0.02, 9.0)])
        lons = [lon0, lon0 + w]
        lats = [lat0, lat0 + h]
        if rnd.random() < 0.2:
            lons.reverse()
        pxs = rnd.choice([0, 1, 2, 4, 8])
        # Pixelabstand-Winkel (362*px/Skala) darf die Breite nicht ueber pi treiben
        sx = max(rnd.choice([1, 16, 256, 1000, 4096, rnd.randint(1, 1 << 20)]), int(1300 * 256 * pxs * math.radians(w)) + 1)
        sy = max(rnd.choice([1, 16, 256, 1000, 4096, rnd.randint(1, 1 << 20)]), int(1300 * 256 * pxs * math.radians(h)) + 1)
        # Skalen unter ~6e8 halten (sonst Ueberlauf der int-Umrechnung = undefiniertes Verhalten)
        sx = min(sx, int(w * 0.0174 * 3e8) + 1)
        sy = min(sy, int(h * 0.0174 * 3e8) + 1)
        px_lon = rnd.uniform(lon0 - 3 * w, lon0 + 4 * w)
        px_lat = max(-80, min(80, rnd.uniform(lat0 - 3 * h, lat0 + 4 * h)))
        px_lon = max(-179, min(179, px_lon))
        print("proj %s %s %s %s %d %d %s %s %d %s" % (
            hd(lons[0]), hd(lons[1]), hd(lats[0]), hd(lats[1]), sx, sy,
            hd(px_lon), hd(px_lat), pxs,
            hd(rnd.choice([0.0, 1.0, 1000.0, 30000.0, rnd.uniform(0, 3e6)]))))


def sc_world():
    g = geometry([16, 16, 32, 48, 64, 100, 20, 50], 40, 20, 300)
    emit_setup(g)
    defined = emit_overview(g)
    if rnd.random() < 0.3:
        print("height 0 0")
    q_cache(g, 8)
    emit_load_all(g, defined, rnd.choice([1, 2, 3]))
    q_cache(g, 14)
    # zweite Runde an anderer Stelle, andere Daten
    print("poll %d %d %d" % (rnd.randint(-400, g['sx'] + 400), rnd.randint(-400, g['sy'] + 400),
                             rnd.choice([0, 10, 100, 500])))
    print("tdatas %d %d %s" % (seedv(), rnd.choice([0, 1]),
                               " ".join(str(i) for i in range(g['ntx'] * g['nty']) if rnd.random() < 0.7)))
    print("finish")
    q_cache(g, 14)
    # Kacheln mit zu kleinem Radius: unsichtbare unbelegte werden ignoriert
    for _ in range(3):
        print("poll %d %d %d" % (rnd.randint(-100000, 100000), rnd.randint(-100000, 100000),
                                 rnd.choice([0, 500, 4294967295, 4294967000])))
        print("finish")


def sc_bigpoll():
    ntx = rnd.choice([40, 33, 64, 36])
    nty = rnd.choice([20, 17, 12, 20])
    ts = rnd.choice([16, 16, 32])
    g = dict(sx=ntx * ts - rnd.choice([0, 0, 5]), sy=nty * ts, tsx=ts, tsy=ts, ntx=ntx, nty=nty,
             lon=(8.0, 9.0), lat=(47.0, 48.0), lonraw=[8.0, 9.0], latraw=[47.0, 48.0])
    emit_setup(g)
    defined = emit_overview(g, rnd.choice([0.0, 0.0, 0.05]))
    ids = " ".join(map(str, range(ntx * nty)))
    cx, cy = rnd.randint(0, g['sx']), rnd.randint(0, g['sy'])
    mode = rnd.choice([0, 1])
    for r in range(rnd.randint(3, 6)):
        print("poll %d %d %d" % (cx, cy, rnd.choice([50, 300, 100000])))
        print("tdatas %d %d %s" % (seedv(), mode, ids))
        print("finish")
    # entfernte Ecke mit riesigem Radius: geladene Kacheln fallen in der Sortierung hinten raus
    print("poll %d %d %d" % (g['sx'] - cx, g['sy'] - cy, 100000))
    print("tdatas %d %d %s" % (seedv(), mode, ids))
    print("finish")
    for _ in range(rnd.randint(2, 4)):
        print("poll %d %d %d" % (rnd.randint(-50, g['sx'] + 50), rnd.randint(-50, g['sy'] + 50),
                                 rnd.choice([0, 100, 400, 100000])))
        print("tdatas %d %d %s" % (seedv(), mode, ids))
        print("finish")
    q_cache(g, 6)


def sc_map():
    g = geometry([16, 32, 64, 100, 20], 16, 20, 300)
    emit_setup(g)
    defined = emit_overview(g, rnd.choice([0.0, 0.0, 0.1]))
    if rnd.random() < 0.7:
        emit_load_all(g, defined, 1)
    q_map(g, 22)
    for _ in range(3):
        b = [rnd.uniform(g['lon'][0], g['lon'][1]) for _ in range(2)]
        c = [rnd.uniform(g['lat'][0], g['lat'][1]) for _ in range(2)]
        if rnd.random() < 0.1:
            b[0] = b[1]
        print("hmfill %s %s %s %s %d %d %d" % (hd(min(b)), hd(max(b)), hd(min(c)), hd(max(c)),
                                              rnd.randint(1, 40), rnd.randint(1, 30), rnd.randint(0, 1)))
    q_map(g, 6)


def sc_saveload():
    ts = rnd.choice([256, 512, 300, 1024, 128])
    sx = rnd.randint(1024, 2400)
    sy = rnd.randint(1024, 2400)
    ntx, nty = -(-sx // ts), -(-sy // ts)
    g = dict(sx=sx, sy=sy, tsx=ts, tsy=ts, ntx=ntx, nty=nty,
             lon=(5.0, 6.5), lat=(46.0, 47.5), lonraw=[5.0, 6.5], latraw=[46.0, 47.5])
    emit_setup(g)
    defined = emit_overview(g, rnd.choice([0.0, 0.2]))
    nseg = rnd.randint(4, 9)
    for _ in range(nseg):
        print("seg %d %d %d" % (rnd.randint(0, 2**31), rnd.choice([0, 1, 5, 65535, rnd.randint(0, 65535)]),
                                rnd.randint(0, 65535)))
    if rnd.random() < 0.5:
        emit_load_all(g, defined, 1)
    print("save")
    body = 64 + 8 * nseg
    total = body + 20 * len(defined) + 4 + 2 * ((sx + 15) // 16) * ((sy + 15) // 16)
    print("load 0 0 0")
    print("save")
    print("load 0 0 0")
    for _ in range(14):
        r = rnd.random()
        if r < 0.3:
            a = rnd.choice([0, 1, 3, 4, 63, 64, 65, body - 1, body, body + 3, body + 4, body + 10,
                            body + 23, body + 24, body + 20 * len(defined), body + 20 * len(defined) + 3,
                            body + 20 * len(defined) + 4, body + 20 * len(defined) + 5, total - 3, total - 2,
                            total - 1, rnd.randint(0, total)])
            print("load 1 %d 0" % max(a, 0))
        elif r < 0.6:
            a = rnd.choice([0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 12, 13, 14, 15, 16, 17, 20, 21, 24, 25, 32, 38, 39,
                            40, 46, 47, 48, 54, 55, 56, 62, 63, rnd.randint(0, 63), rnd.randint(0, 63)])
            xb = rnd.choice([1, 2, 0x80, 0xff, rnd.randint(1, 255)])
            if a in (39, 47, 55, 63):
                xb = rnd.choice([1, 0x80])  # sonst riesige Winkel: Assertion im Original (kein gueltiger Fall)
            print("load 2 %d %d" % (a, xb))
        elif r < 0.85:
            a = rnd.choice([0, 4, 8, 12, 14, 16, 20, 24, 28, 60])
            vals = {0: [0xb, 0xa, 0xc, 0, 0xffffffff], 4: [0, 1023, 1024, 1025, 5000, 1048577],
                    8: [0, 1023, 1024, 5000], 12: [0, 15, 16, 17, 100, 16384, 16385, 0x10100],
                    14: [0, 15, 16, 100, 16385], 16: [0, 1, 2, 100, 1025],
                    20: [0, 1, 2, 100, 1025], 24: [0, 3, 4, 5, 8192, 8193, 100000],
                    28: [0, 1], 60: [0, 0x3ff00000, 0xbff00000, 0x40100000, 0x40100000]}[a]
            print("load 3 %d %d" % (a, rnd.choice(vals)))
        else:
            # Kachelindex im Rumpf
            k = rnd.randint(0, max(len(defined) - 1, 0))
            print("load 3 %d %d" % (body + 20 * k, rnd.choice([0, ntx * nty - 1, ntx * nty, 100000, 4294967294,
                                                            rnd.randint(0, ntx * nty + 3)])))
    print("load 0 0 0")
    q_cache(g, 5)
    q_map(g, 5)


def wf_numbers():
    forms = [
        lambda: "%.10f" % rnd.uniform(-100, 100),
        lambda: "%.17g" % rnd.uniform(-1, 1),
        lambda: "%e" % rnd.uniform(-1e-3, 1e-3),
        lambda: "%.15g" % (1.0 / rnd.randint(1, 5000)),
        lambda: "-%.15g" % (1.0 / rnd.randint(1, 5000)),
        lambda: "%d" % rnd.randint(-9, 9),
        lambda: "+%.5f" % rnd.uniform(0, 3),
        lambda: ".%d" % rnd.randint(1, 99999),
        lambda: "%d." % rnd.randint(1, 99),
        lambda: "0x1.8p%d" % rnd.randint(-8, 8),
        lambda: "0X%x" % rnd.randint(0, 255),
        lambda: "1e%d" % rnd.randint(-30, 30),
        lambda: "4.9e-324", lambda: "1e400", lambda: "-1e400", lambda: "inf", lambda: "nan",
        lambda: "NaN(1)", lambda: "infinity", lambda: "  %.4f" % rnd.uniform(-5, 5),
        lambda: "\t%.4f" % rnd.uniform(-5, 5), lambda: "1_0", lambda: "abc", lambda: "",
        lambda: "1.5abc", lambda: "--1", lambda: "e5", lambda: ".", lambda: "0x", lambda: "0x.p1",
        lambda: "1e", lambda: "1e+", lambda: "2.2250738585072011e-308", lambda: "1.7976931348623157e308",
        lambda: "123456789012345678901234567890", lambda: "0.1000000000000000055511151231257827021181583404541015625",
        lambda: "0.5000000000000000277555756156289135105907917022705078125",
    ]
    return forms


def sc_wf():
    forms = wf_numbers()
    for _ in range(10):
        r = rnd.random()
        if r < 0.45:
            lines = ["%.12f" % rnd.uniform(1e-5, 1e-2), "0", "0", "-%.12f" % rnd.uniform(1e-5, 1e-2),
                     "%.9f" % rnd.uniform(-170, 170), "%.9f" % rnd.uniform(-80, 80)]
            if rnd.random() < 0.3:
                lines[rnd.randrange(6)] = rnd.choice(forms)()
        elif r < 0.65:
            lines = [rnd.choice(forms)() for _ in range(6)]
        elif r < 0.75:
            lines = ["0.001", rnd.choice(["0", "0.0", "-0", "1e-30", "0.0001"]), "0", "-0.001", "10", "50"]
        else:
            lines = ["0.001", "0", "0", "-0.001", "10", "50"][:rnd.randint(0, 6)]
        eol = rnd.choice(["\n", "\n", "\r\n", "\r\n", "\r"])
        txt = eol.join(lines)
        if rnd.random() < 0.6:
            txt += eol
        if rnd.random() < 0.1:
            txt = rnd.choice([" ", "\n", "\r\n", ""]) + txt
        if rnd.random() < 0.1:
            txt += "\n\nextra 1\n"
        if rnd.random() < 0.05:
            txt = "0.001\n0\n0\n-0.001\n10\n50\n".replace("\n", eol, 1)
        data = txt.encode('latin-1', 'replace')
        h = data.hex() if data else "-"
        if rnd.random() < 0.06:
            h = "-"
        if h == "":
            h = "-"
        print("wf %s %d %d" % (h, rnd.choice([1, 100, 1000, 65535, rnd.randint(1, 5000)]),
                               rnd.choice([1, 100, 1000, 65535, rnd.randint(1, 5000)])))


def sc_misc():
    # ts und hmq (reine Funktionen)
    for _ in range(8):
        a = [rnd.randint(0, 1), rnd.randint(0, 3), rnd.randint(-32768, 32767), rnd.randint(-32768, 32767),
             rnd.randint(0, 65535), rnd.randint(0, 1)]
        b = list(a) if rnd.random() < 0.4 else [rnd.randint(0, 1), rnd.randint(0, 3), rnd.randint(-32768, 32767),
                                                rnd.randint(-32768, 32767), rnd.randint(0, 65535),
                                                rnd.randint(0, 1)]
        if rnd.random() < 0.3:
            b = list(a)
            b[rnd.randrange(6)] ^= rnd.choice([1, 2])
        print("ts " + " ".join(map(str, a + b)))
    for _ in range(8):
        print("hmq %d %d %d" % (rnd.randint(1, 3000), rnd.randint(1, 3000),
                                rnd.choice([1, 2, 3, 4, 8, 16, 100, rnd.randint(1, 700)])))
    # Segmente und Zustandswechsel
    g = geometry([16, 32, 64], 12, 20, 200)
    emit_setup(g)
    defined = emit_overview(g, 0.1)
    for _ in range(rnd.randint(1, 8)):
        print("seg %d %d %d" % (rnd.randint(0, 1000), rnd.choice([65535, 65535, 3, 7]), rnd.randint(0, 9)))
        if rnd.random() < 0.7:
            print("starttile %d" % rnd.randint(0, 20))
    for _ in range(8):
        print("findseg %d" % rnd.choice([0, 1, 500, 1000, 1001, 2**31, rnd.randint(0, 1100)]))
    # Groessenaenderung auf bestehendem Objekt (Kapazitaetslogik) und Grenzen
    emit_load_all(g, defined, 1)
    g2 = geometry([16, 32, 64], 20, 20, 250)
    print("reset")  # resize ohne reset laesst alte geladene Kacheln mit falschen Massen stehen (kein gueltiger Fall)
    print("resize %d %d %d %d %d %d" % (g2['sx'], g2['sy'], g2['tsx'], g2['tsy'], g2['ntx'], g2['nty']))
    print("bounds %s %s %s %s" % (hd(g2['lonraw'][0]), hd(g2['lonraw'][1]), hd(g2['latraw'][0]),
                                  hd(g2['latraw'][1])))
    defined2 = emit_overview(g2, 0.1)
    q_cache(g2, 6)
    q_map(g2, 6)
    print("reset")
    print("bounds %s %s %s %s" % (hd(10.0), hd(11.0), hd(40.0), hd(41.0)))
    g3 = geometry([16, 32], 8, 20, 120)
    print("resize %d %d %d %d %d %d" % (g3['sx'], g3['sy'], g3['tsx'], g3['tsy'], g3['ntx'], g3['nty']))
    emit_overview(g3, 0.0)
    q_cache(g3, 4)


KINDS = [sc_proj, sc_world, sc_world, sc_bigpoll, sc_map, sc_map, sc_saveload, sc_wf, sc_misc, sc_world, sc_map]
# bigpoll teuer (800 Kacheln): nur jede 4. Wiederholung
for i in range(N):
    k = KINDS[i % len(KINDS)]
    if k is sc_bigpoll and (i // len(KINDS)) % 4 != 0:
        k = sc_world
    k()


# --- std::sort (libc++) gegen libcxx_sort.rs: Gleichstaende, Muster, antiqsort (Heapsort-Notzweig) ---
# eigener Zufallsstrom, damit die obigen Szenarien unveraendert bleiben
import os, subprocess
rs = random.Random(777)


def _anti(n):
    ref = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "ref", "drv_terrain")
    try:
        r = subprocess.run([ref], input="anti %d\n" % n, capture_output=True, text=True, timeout=120).stdout.split()
        return [int(x) for x in r[1:]] if r and r[0] == "ANTI" else None
    except Exception:
        return None


def _patterns(n):
    yield [rs.randint(0, 3) for _ in range(n)]
    yield [rs.randint(0, 20) for _ in range(n)]
    yield [rs.randint(-1000, 1000) for _ in range(n)]
    yield [7] * n
    yield list(range(n))
    yield list(range(n, 0, -1))
    yield [min(i, n - i) for i in range(n)]
    yield [i % 17 for i in range(n)]
    yield [i // 5 for i in range(n)]
    yield sorted(rs.randint(0, 50) for _ in range(n))
    k = sorted(rs.randint(0, n) for _ in range(n))
    for _ in range(max(1, n // 40) if n else 0):
        k[rs.randrange(n)] = rs.randint(0, n)
    yield k


for n in [0, 1, 2, 3, 4, 5, 6, 7, 10, 23, 24, 25, 30, 31, 32, 60, 100, 127, 128, 129, 130, 250, 600, 1200, 4000]:
    reps = 3 if n < 300 else 1
    for _ in range(reps):
        for k in _patterns(n):
            print("sort %d %s" % (n, " ".join(map(str, k))))
for n in [30, 31, 50, 100, 200, 500, 1000, 2000]:
    k = _anti(n)
    if k:
        print("sort %d %s" % (n, " ".join(map(str, k))))
        k2 = [v // 3 for v in k]  # dieselbe Form mit Gleichstaenden
        print("sort %d %s" % (n, " ".join(map(str, k2))))

# --- 100-%-Lauf: Hex-Gleitkommazahlen in der Weltdatei (strtod-Nachbildung), Tails ---
def _hexfloat(r):
    hd = "0123456789abcdefABCDEF"
    k = r.choice(["kurz", "lang", "nullen", "frac0", "denorm", "unter", "gross", "halb", "nur0", "ohne_p", "pleer"])
    sign = r.choice(["", "", "-", "+"])
    if k == "kurz":
        m = "".join(r.choice(hd) for _ in range(r.randint(1, 3))); f = "".join(r.choice(hd) for _ in range(r.randint(0, 3)))
        e = r.randint(-30, 30)
    elif k == "lang":
        m = "".join(r.choice(hd) for _ in range(r.randint(14, 30))); f = "".join(r.choice(hd) for _ in range(r.randint(0, 30)))
        e = r.randint(-80, 20)
    elif k == "nullen":
        m = "0" * r.randint(1, 6) + "".join(r.choice(hd) for _ in range(r.randint(1, 4))); f = "0" * r.randint(0, 5) + "".join(r.choice(hd) for _ in range(r.randint(0, 4)))
        e = r.randint(-20, 10)
    elif k == "frac0":
        m = r.choice(["", "0", "00"]); f = "0" * r.randint(1, 8) + "".join(r.choice(hd) for _ in range(r.randint(1, 20)))
        e = r.randint(-60, 10)
    elif k == "denorm":
        m = "1"; f = "".join(r.choice(hd) for _ in range(r.randint(0, 20))); e = r.randint(-1075, -1015)
    elif k == "unter":
        m = r.choice(["1", "2", "3", "8", "0"]); f = r.choice(["", "0", "000000000000000000001", "8", "80000000000000000001"]); e = r.randint(-1090, -1070)
    elif k == "gross":
        m = "".join(r.choice(hd) for _ in range(r.randint(1, 20))); f = ""; e = r.choice([1000, 1100, 5000, 200000, 80])
    elif k == "halb":
        m = "1"; f = r.choice(["00000000000008", "000000000000080", "00000000000018", "00000000000001"]); e = r.randint(-20, 0)
    elif k == "nur0":
        m = r.choice(["0", "00", ""]); f = r.choice(["", "0", "00"]); e = r.randint(-5, 5)
        if m == "" and f == "": f = "0"
    elif k == "pleer":
        m = "".join(r.choice(hd) for _ in range(r.randint(1, 4))); f = r.choice(["", "8"]); e = None
        return sign + "0x" + m + ("." + f if f else "") + r.choice(["p", "P", "p+", "p-", "px", "p+x", "p-."])
    else:
        m = "".join(r.choice(hd) for _ in range(r.randint(1, 5))); f = r.choice(["", "8"]); e = None
    s = sign + "0" + r.choice("xX") + m + ("." + f if (f or r.random() < 0.3) and (m or f) else "")
    if e is not None:
        s += r.choice("pP") + r.choice(["", "+", "-"] if e >= 0 else ["-"]) + str(abs(e))
    return s

_hrs = random.Random(4242)
for _ in range(900):
    ls = ["0.001", "0", "0", "-0.001", "10", "50"]
    for idx in _hrs.sample(range(6), _hrs.randint(1, 6)):
        ls[idx] = _hexfloat(_hrs)
    eol = _hrs.choice(["\n", "\r\n"])
    data = (eol.join(ls) + eol).encode("latin-1")
    print("wf %s %d %d" % (data.hex(), _hrs.choice([1, 100, 1000, 65535]), _hrs.choice([1, 100, 1000, 65535])))

_sp = ["inf", "-inf", "+inf", "INF", "Infinity", "-INFINITY", "infinit", "infin", "nan", "-nan", "+nan", "NaN", "nan(abc)", "nan(ab", "-nan(x_1)", "nan()", "nan(a-b)",
       "-0x", "0x", "+0x", "0xg", "0x.", "-0x.", "0x.p1", "0x1.", "-0x1p", "1.", ".5", "-.5e+2", "5e", "5e+", "1e400", "-1e400", "1e-400", "0e0", "-0.0", "+.e1"]
for sv in _sp:
    for pos in range(0, 6):
        ls = ["0.001", "0", "0", "-0.001", "10", "50"]
        ls[pos] = sv
        data = ("\n".join(ls) + "\n").encode("latin-1")
        print("wf %s %d %d" % (data.hex(), _hrs.choice([1, 100, 1000]), _hrs.choice([1, 100, 1000])))

# --- 100-%-Lauf: TerrainHeight und RasterLocation (reine Funktionen) ---
_tr = random.Random(99)
for v in [-32768, -32767, -30001, -30000, -29999, -1, 0, 1, 8848, 32767] + [_tr.randint(-32768, 32767) for _ in range(30)]:
    print("th %d %d %d" % (v, _tr.randint(-9999, 9999), _tr.randint(-9999, 9999)))
for _ in range(300):
    print("rl %d %d %d %d %d" % (_tr.choice([0, 1, 255, 256, 65535, 2**31 - 1, 2**32 - 1, _tr.randint(0, 2**32 - 1)]), _tr.choice([0, 1, 129, 2**32 - 1, _tr.randint(0, 2**32 - 1)]),
          _tr.choice([0, 7, 2**32 - 1, _tr.randint(0, 2**32 - 1)]), _tr.choice([0, 9, 2**31, _tr.randint(0, 2**32 - 1)]), _tr.randint(1, 31)))


# --- Zugriffsfunktionen (RasterTile/AllocatedGrid/SetBounds) ---
_ra = random.Random(4242)
rnd = _ra
print("acc 0 0 0 0 1 0 1")
for _ in range(40):
    g = geometry([16, 32, 64], 16, 40, 200)
    emit_setup(g)
    emit_overview(g)
    if rnd.random() < 0.7:
        print("poll %d %d %d" % (rnd.randint(0, g['sx']), rnd.randint(0, g['sy']), rnd.choice([100, 100000])))
    nt = g['ntx'] * g['nty']
    for i in range(nt + 1):
        print("tundef %d" % i)
    for _ in range(6):
        lo = rnd.uniform(-170, 160); la = rnd.uniform(-70, 70)
        print("acc %d %d %d %s %s %s %s" % (rnd.randint(0, nt + 2), rnd.randint(0, g['ntx']), rnd.randint(0, g['nty']),
              hd(lo), hd(lo + rnd.choice([0.5, 2.0])), hd(la), hd(la + rnd.choice([0.5, 2.0]))))


# --- Randfaelle: leere Segmentliste, Overview ausserhalb, Scan ausserhalb, gleiche Karten-Punkte ---
rnd = random.Random(9191)
for _ in range(60):
    g = geometry([16, 32, 64], 16, 40, 200)
    print("reset")
    print("save")
    emit_setup(g)
    print("starttile %d" % rnd.randint(0, 20))
    nt = g['ntx'] * g['nty']
    # Overview-Kacheln teils ausserhalb / groesser als die Uebersicht
    for i in range(nt):
        r = rnd.random()
        if False:
            pass
        elif r < 0.6:
            sx, sy, ex, ey = tile_rect(g, i)
            print("ovtile %d %d %d %d %d %d %d %d %d" % (i, sx, sy, ex, ey, ey - sy + rnd.choice([0, 40, 300]),
                  ex - sx + rnd.choice([0, 40, 300]), seedv(), rnd.choice([0, 1])))
        else:
            sx, sy, ex, ey = tile_rect(g, i)
            print("ovtile %d %d %d %d %d %d %d %d %d" % (i, sx, sy, ex, ey, ey - sy, ex - sx, seedv(), 1))
    emit_load_all(g, list(range(nt)), 2)
    fx, fy = g['sx'] << 8, g['sy'] << 8
    for _ in range(12):
        x0, y0 = rnd.randint(0, fx - 1), rnd.randint(0, fy - 1)
        x1, y1 = rnd.randint(0, fx - 1), rnd.randint(0, fy - 1)
        print("scan %d %d %d %d %d %d" % (x0, y0, x1, y1, rnd.choice([2, 7, 60]), rnd.randint(0, 1)))
    for _ in range(12):
        a_, b_ = distinct_points(g['sx'], g['sy'])
        print("gint %d %d %d %d %d %d %d" % (a_[0], a_[1], b_[0], b_[1], rnd.randint(-120, 10),
              rnd.choice([0, 1, 100, 4096, rnd.randint(0, 40000)]), rnd.randint(-150, -1)))
    for _ in range(8):
        p = geo_pt(g, 0.1)
        q = (p[0] + rnd.choice([0, 0, 1e-9]), p[1])
        print("mfint %s %s %d %s %s %d %d %d %d" % (hd(p[0]), hd(p[1]), 500, hd(q[0]), hd(q[1]), 400, 100, 3000, 30))
        print("mgint %s %s %d %d %s %s %d" % (hd(p[0]), hd(p[1]), 800, 300, hd(q[0]), hd(q[1]), 200))
    for i in range(nt):
        sx, sy, ex, ey = tile_rect(g, i)
        sx += rnd.choice([0, g['sx'], g['sx'] + 40]); sy += rnd.choice([0, 0, g['sy'] + 40])
        ex, ey = sx + 16, sy + 16
        print("ovtile %d %d %d %d %d %d %d %d %d" % (i, sx, sy, ex, ey, 16, 16, seedv(), 0))


# --- tempo2: ScanLine/Schrittfolge i*d/n (DDA statt Division): grosse Skalen (Ueberlauf-Rueckfallweg),
# negative Richtungen (x0 > x1, y0 > y1), gleiche Zeile/Spalte, Rasterbreite 1; eigener Zufallsstrom
rnd = random.Random(20261206)
for _ in range(30):
    g = geometry([64, 128, 256], 40, 200, 1500)
    print("save")
    emit_setup(g)
    defined = emit_overview(g, 0.0)
    emit_load_all(g, defined, 2)
    fx, fy = g['sx'] << 8, g['sy'] << 8
    for _ in range(60):
        x0, y0 = rnd.randint(0, fx - 1), rnd.randint(0, fy - 1)
        x1, y1 = rnd.randint(0, fx - 1), rnd.randint(0, fy - 1)
        r = rnd.random()
        if r < 0.12:
            y1 = y0
        elif r < 0.24:
            x1 = x0
        elif r < 0.30:
            x0, x1 = max(x0, x1), min(x0, x1)   # sicher fallend in x
        elif r < 0.36:
            y0, y1 = max(y0, y1), min(y0, y1)   # sicher fallend in y
        n = rnd.choice([2, 3, 255, 256, 257, 1000, 2047, 2048, 2049, 4000, 8000, 20000, rnd.randint(2, 30000)])
        print("scan %d %d %d %d %d %d" % (x0, y0, x1, y1, n, rnd.randint(0, 1)))
