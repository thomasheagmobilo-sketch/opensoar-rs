#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-2.0-or-later
# Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
# Generator für drv_k10_xs (Kreuzschnitt: Vertikalschnitt Luftraum/Gelände). Eine Zeile "xs ..." = ein Fall.
# Feldfolge siehe drv_k10_xs.cpp (main). Gleitkommazahlen als 16-stelliges Hex der Bits, Namen als Hex der Bytes ("-" = leer).
import math, random, struct, sys
R = random.Random(20261207)
N = int(sys.argv[1]) if len(sys.argv) > 1 else 2000
def hd(x): return struct.pack(">d", float(x)).hex()
def hs(s): return s.encode().hex() if s else "-"
RE = 6371000.0

def base():
    return dict(s1024=1024, pens=1024, vpts=1024, fscale=1024, tpad=2, du=1, au=9, gh=16, gb=0, nh=12, nb=0,
                rc=(0, 0, 400, 300), inv=0, dist=50000.0, bear=0.5, sv=1, lon=0.15, lat=0.82,
                navmode=1, navalt=1500.0, tvalid=1, agl=700.0, frac=0.5, hmaxw=2500.0, hminw=600.0,
                pinv=0, mc=1.0, bugs=1.0, ballast=0.0, predict=1, wav=0, wb=1.0, wn=5.0,
                tmode=1, seed=7, res=400, db=1, bo=0, ov=[], air=[])

def circ(c, **k):
    a = dict(kind=0, name="", cls=1, typ=1, base=(1, 800.0, 0.0, 0.0), top=(1, 2400.0, 0.0, 0.0), days=0, gl=0, glv=0.0,
             fl=0, flv=1013.25, lon=c["lon"], lat=c["lat"], r=10000.0, convex=0, pts=[])
    a.update(k); return a

def along(c, f, off=0.0):
    b = c["bear"]; d = c["dist"] * f
    la = c["lat"] + (math.cos(b) * d + math.cos(b + math.pi / 2) * off) / RE
    lo = c["lon"] + (math.sin(b) * d + math.sin(b + math.pi / 2) * off) / RE / max(0.1, math.cos(c["lat"]))
    return lo, la

def alt(a):
    return "%d %s %s %s" % (a[0], hd(a[1]), hd(a[2]), hd(a[3]))

def line(c):
    o = ["xs", c["s1024"], c["pens"], c["vpts"], c["fscale"], c["tpad"], c["du"], c["au"], c["gh"], c["gb"], c["nh"], c["nb"],
         c["rc"][0], c["rc"][1], c["rc"][2], c["rc"][3], c["inv"], hd(c["dist"]), hd(c["bear"]), c["sv"], hd(c["lon"]), hd(c["lat"]),
         c["navmode"], hd(c["navalt"]), c["tvalid"], hd(c["agl"]), hd(c["frac"]), hd(c["hmaxw"]), hd(c["hminw"]),
         c["pinv"], hd(c["mc"]), hd(c["bugs"]), hd(c["ballast"]), c["predict"], c["wav"], hd(c["wb"]), hd(c["wn"]),
         c["tmode"], c["seed"], c["res"], c["db"], c["bo"], len(c["ov"])]
    for v in c["ov"]:
        o += [v[0], v[1], v[2], v[3], v[4], v[5]]
    o.append(len(c["air"]))
    for a in c["air"]:
        o += [a["kind"], hs(a["name"]), a["cls"], a["typ"], alt(a["base"]), alt(a["top"]), a["days"], a["gl"], hd(a["glv"]), a["fl"], hd(a["flv"])]
        if a["kind"] == 0:
            o += [hd(a["lon"]), hd(a["lat"]), hd(a["r"])]
        else:
            o += [a["convex"], len(a["pts"])]
            for p in a["pts"]: o += [hd(p[0]), hd(p[1])]
    return " ".join(str(x) for x in o)

def poly(c, f, rad, n, rot, **k):
    lo, la = along(c, f)
    pts = []
    for i in range(n):
        t = rot + 2 * math.pi * i / n
        r = rad * (0.6 + 0.4 * R.random())
        pts.append((lo + math.sin(t) * r / RE / max(0.1, math.cos(la)), la + math.cos(t) * r / RE))
    a = circ(c, kind=1, pts=pts, convex=k.pop("convex", R.randint(0, 1)))
    a.update(k); return a

NAMES = ["", "A", "EDDM", "TMA Hamburg", "CTR Berlin-Tegel", "München", "R-135 very long name that does not fit at all", "ÄÖÜ", "X" * 40]

def rair(c, near=True):
    f = R.random(); off = R.uniform(-0.2, 0.2) * c["dist"]
    lo, la = along(c, f, off)
    cls = R.randint(0, 46); typ = cls if R.random() < 0.7 else R.randint(0, 46)
    bk = R.choice(["msl", "msl", "agl", "fl", "gnd"]); tk = R.choice(["msl", "msl", "agl", "fl"])
    def mk(kind, lo_, hi_):
        v = R.uniform(lo_, hi_)
        if kind == "msl": return (1, v, 0.0, 0.0)
        if kind == "gnd": return (0, 0.0, 0.0, 0.0)
        if kind == "agl": return (0, R.choice([v, 0.0, v / 2]), 0.0, R.choice([v, 0.0, 100.0]))
        return (2, 0.0, float(R.randint(10, 200)), 0.0)
    a = circ(c, kind=R.randint(0, 1), name=R.choice(NAMES), cls=cls, typ=typ, base=mk(bk, 0, 3500), top=mk(tk, 1000, 6000),
             days=R.choice([0, 0, 1, 2, 3, 100, 101]), gl=R.randint(0, 1), glv=R.uniform(-100, 3000), fl=R.randint(0, 1),
             flv=R.uniform(950, 1040), lon=lo, lat=la, r=max(300.0, R.uniform(0.03, 0.4) * c["dist"]))
    if a["kind"] == 1:
        a.update(poly(c, f, a["r"], R.randint(3, 7), R.uniform(0, 6.28), convex=R.randint(0, 1)))
        for key in ("name", "cls", "typ", "base", "top", "days", "gl", "glv", "fl", "flv"): pass
        a["name"] = R.choice(NAMES)
    return a

def rnd():
    c = base()
    c["s1024"] = R.choice([1024, 1024, 1536, 2048, 768, 1000, 512]); c["pens"] = R.choice([1024, 1024, 1536, 2048, 640, 0, 300])
    c["vpts"] = R.choice([1024, 1024, 1536, 2048, 800]); c["fscale"] = R.choice([1024, 1024, 1536, 2048, 700, 400]); c["tpad"] = R.randint(0, 6)
    c["du"] = R.choice([1, 2, 3]); c["au"] = R.choice([9, 10])
    c["gh"] = R.randint(6, 30); c["gb"] = R.randint(0, 1); c["nh"] = R.randint(6, 24); c["nb"] = R.randint(0, 1)
    w = R.choice([R.randint(40, 900), R.randint(40, 900), R.randint(1, 40), 0]); h = R.choice([R.randint(40, 700), R.randint(40, 700), R.randint(1, 40), 0])
    l = R.randint(0, 30); t = R.randint(0, 30)
    c["rc"] = (l, t, l + w, t + h); c["inv"] = R.randint(0, 1)
    c["dist"] = R.choice([0.0, 1.0, 1000.0, 5000.0, 50000.0, 80000.0, 200000.0, R.uniform(1000, 300000), R.uniform(1000, 300000), -1.0, 123456.7])
    c["bear"] = R.uniform(0, 2 * math.pi); c["sv"] = R.choice([1, 1, 1, 1, 0])
    c["lat"] = R.choice([0.82, R.uniform(-1.3, 1.3)]); c["lon"] = R.choice([0.15, R.uniform(-3.0, 3.0)])
    c["navmode"] = R.choice([0, 1, 2, 3, 3]); c["navalt"] = R.choice([0.0, 1500.0, 3300.0, 3301.0, R.uniform(0, 9000), R.uniform(0, 9000), R.uniform(-500, 0), 12000.0, 800.0])
    c["tvalid"] = R.randint(0, 1); c["agl"] = R.uniform(-100, 3000); c["frac"] = R.random()
    c["hmaxw"] = R.choice([R.uniform(0, 9000), 0.0, 2500.0, c["navalt"], 20000.0]); c["hminw"] = R.choice([R.uniform(0, 5000), 0.0, 600.0, c["navalt"], -100.0])
    c["pinv"] = R.choice([0, 0, 0, 1]); c["mc"] = R.choice([0.0, 1.0, R.uniform(0, 5)]); c["bugs"] = R.uniform(0.7, 1.0); c["ballast"] = R.choice([0.0, R.random()])
    c["predict"] = R.randint(0, 1); c["wav"] = R.randint(0, 1); c["wb"] = R.uniform(0, 6.28); c["wn"] = R.choice([0.0, R.uniform(0, 40)])
    c["tmode"] = R.choice([0, 1, 1, 1]); c["seed"] = R.randrange(0, 10**9); c["res"] = R.choice([20, 50, 100, 400, 400, 1000, 5000])
    c["db"] = R.choice([0, 1, 1, 1]); c["bo"] = R.randint(0, 1)
    for _ in range(R.choice([0, 0, 1, 2, 4])):
        c["ov"].append((R.randint(0, 46), R.randint(0, 1), R.randrange(1 << 24), R.randrange(1 << 24), R.randint(0, 8), R.randint(0, 2)))
    for _ in range(R.choice([0, 1, 2, 3, 4, 6, 8])):
        c["air"].append(rair(c))
    if R.random() < 0.1 and c["air"]:
        d = dict(c["air"][0]); c["air"].append(d)       # gleich hohe, deckungsgleiche Lufträume
    return c

def fixed():
    out = []
    # Grundfall und je ein Fall je Pflichtstelle
    c = base(); out.append(c)
    for x in (0.0, 0.5, 1.0, 2.5):                                                  # Pixelrundung (x bei .5, y)
        c = base(); c["rc"] = (0, 0, 400 + int(x * 2), 200); c["dist"] = 50000.0 + x * 1000; out.append(c)
    c = base(); c["rc"] = (0, 0, 400, 200); c["dist"] = 50000.0; c["navalt"] = 1000.0; out.append(c)          # 1000 m auf 0..2000 / 200 px
    c = base(); c["rc"] = (0, 0, 400, 200); c["navalt"] = 0.0; c["navmode"] = 1; out.append(c)
    for hh in (0, 1, 2):                                                             # Höhe 0
        c = base(); c["rc"] = (3, 4, 403, 4 + hh); out.append(c)
    for ww in (0, 1, 2):                                                             # Breite 0
        c = base(); c["rc"] = (3, 4, 3 + ww, 304); out.append(c)
    c = base(); c["rc"] = (0, 0, 0, 0); out.append(c)
    c = base(); c["dist"] = 0.0; out.append(c)
    c = base(); c["sv"] = 0; out.append(c)
    c = base(); c["dist"] = -1.0; out.append(c)
    c = base(); c["navmode"] = 0; out.append(c)
    for nm in (1, 2, 3):
        c = base(); c["navmode"] = nm; c["navalt"] = 5200.0; out.append(c)                    # hmin > 0
    c = base(); c["navalt"] = 3300.0; out.append(c)
    c = base(); c["navalt"] = 3300.5; out.append(c)
    c = base(); c["navalt"] = 8000.0; c["hmaxw"] = 7000.0; c["hminw"] = 3000.0; out.append(c)
    c = base(); c["hmaxw"] = 0.0; c["hminw"] = 0.0; out.append(c)
    c = base(); c["hmaxw"] = 9000.0; c["hminw"] = 100.0; out.append(c)
    c = base(); c["inv"] = 1; out.append(c)
    for du in (1, 2, 3):
        for au in (9, 10):
            c = base(); c["du"] = du; c["au"] = au; out.append(c)
    for tm in (0, 1):                                                                # Gelände: Abtastung/Auflösung
        for res in (5, 20, 100, 400, 2000, 20000):
            c = base(); c["tmode"] = tm; c["res"] = res; c["seed"] = res + tm; out.append(c)
    for sd in range(1, 9):                                                           # viele Seeds: ungültige/Wasser-Höhen
        c = base(); c["seed"] = sd; c["res"] = 3000; c["dist"] = 30000.0; out.append(c)
    # Lufträume: Basis/Obergrenze in allen Bezügen
    def one(kind_b, kind_t, **kw):
        c = base()
        def mk(k, v):
            if k == "msl": return (1, v, 0.0, 0.0)
            if k == "agl": return (0, v, 0.0, v)
            if k == "gnd": return (0, 0.0, 0.0, 0.0)
            return (2, 0.0, v / 30.48, 0.0)
        lo, la = along(c, 0.5)
        c["air"] = [circ(c, lon=lo, lat=la, r=15000.0, base=mk(kind_b, 700.0), top=mk(kind_t, 3200.0), **kw)]
        return c
    for kb in ("msl", "agl", "gnd", "fl"):
        for kt in ("msl", "agl", "fl"):
            for gl in (0, 1):
                out.append(one(kb, kt, gl=gl, glv=450.0, fl=1, flv=1013.25 if kt != "x" else 1000.0))
                out.append(one(kb, kt, gl=gl, glv=-50.0, fl=0))
    for tvalid in (0, 1):
        for agl in (0.0, 300.0, 1200.0, -50.0):
            c = one("agl", "agl", gl=1, glv=300.0); c["tvalid"] = tvalid; c["agl"] = agl; out.append(c)
    for fl in (900.0, 1013.25, 1040.0):                                              # FL100 über variablem Gelände
        c = one("fl", "fl", fl=1, flv=fl); c["tmode"] = 1; out.append(c)
    # alle Klassen mit Standardfarben, Kreis und Vieleck
    for cls in range(47):
        c = base(); lo, la = along(c, 0.4)
        c["air"] = [circ(c, lon=lo, lat=la, r=12000.0, cls=cls, typ=cls, name="K%d" % cls),
                    poly(c, 0.7, 9000.0, 5, 0.3, cls=(cls + 5) % 47, typ=(cls + 5) % 47, name="V%d" % cls, convex=cls % 2)]
        out.append(c)
    # Füllarten, Rahmenbreiten, schwarze Umrisse
    for fm in (0, 1, 2):
        for bw in (0, 1, 2, 5):
            for bo in (0, 1):
                c = base(); lo, la = along(c, 0.5)
                c["air"] = [circ(c, lon=lo, lat=la, r=14000.0, cls=3, typ=3, name="Q")]; c["bo"] = bo
                c["ov"] = [(3, 1, 0x112233, 0xAABBCC, bw, fm)]
                out.append(c)
    c = base(); lo, la = along(c, 0.5)
    c["air"] = [circ(c, lon=lo, lat=la, r=14000.0, cls=3, typ=3)]; c["ov"] = [(3, 0, 0x112233, 0xAABBCC, 2, 0)]; out.append(c)   # display aus
    # Reihenfolge und Überlappung
    c = base(); lo, la = along(c, 0.5)
    a1 = circ(c, lon=lo, lat=la, r=12000.0, cls=1, typ=1, name="Eins"); a2 = circ(c, lon=lo, lat=la, r=12000.0, cls=2, typ=2, name="Zwei")
    c["air"] = [a1, a2]; out.append(c)
    c = dict(c); c["air"] = [a2, a1]; out.append(c)
    c = base(); c["air"] = [dict(a1), dict(a1)]; out.append(c)
    # Spitze zwischen Rasterpunkten / NO_DATA-Lücke / langer Weg
    c = base(); c["dist"] = 400000.0; c["rc"] = (0, 0, 800, 400); out.append(c)
    c = base(); c["dist"] = 50000.0; c["rc"] = (0, 0, 400, 300); c["res"] = 1000; c["seed"] = 11; out.append(c)
    c = base(); c["navalt"] = 2200.0; c["dist"] = 80000.0; c["pinv"] = 0; c["mc"] = 0.0; out.append(c)   # Gleitlinie
    for pinv, mc, pr, wav in ((0, 0.5, 1, 1), (0, 3.0, 0, 1), (1, 1.0, 1, 0), (0, 1.0, 1, 0)):
        c = base(); c["pinv"] = pinv; c["mc"] = mc; c["predict"] = pr; c["wav"] = wav; c["wn"] = 25.0; c["navalt"] = 2800.0; out.append(c)
    for dist in (5000.0, 20000.0, 100000.0):                                         # Gleitlinie endet am Boden / im Bild
        for na in (300.0, 1500.0, 6000.0):
            c = base(); c["dist"] = dist; c["navalt"] = na; c["wav"] = 1; c["wn"] = 15.0; c["wb"] = 3.0; out.append(c)
    return out

cases = fixed()
while len(cases) < N: cases.append(rnd())
for c in cases[:max(N, 0)] if N >= len(cases) else cases:
    print(line(c))

# ToAircraftState (NMEA/Aircraft.cpp): alle Verfügbarkeits-Kombinationen, danach Zufallswerte
def as_line(ta, la, aa, nm, tv, fl, wav, r):
    v = lambda: hd(r.uniform(-3000.0, 9000.0))
    return " ".join(["as", str(ta), hd(r.uniform(0, 86400)), str(la), hd(r.uniform(-3.0, 3.0)), hd(r.uniform(-1.5, 1.5)),
                     str(aa), hd(r.uniform(0.5, 4.0)), str(nm), v(), str(tv), v(), hd(r.random()), v(), v(), v(), v(),
                     hd(r.uniform(0, 6.3)), str(fl), str(wav), hd(r.uniform(0, 6.3)), hd(r.uniform(0, 30))])
ra = random.Random(20261208)
for ta in (0, 1):
    for la in (0, 1):
        for aa in (0, 1):
            for nm in (0, 1, 2, 3):
                for tv in (0, 1):
                    print(as_line(ta, la, aa, nm, tv, ra.randint(0, 1), ra.randint(0, 1), ra))
for _ in range(40):
    print(as_line(ra.randint(0, 1), ra.randint(0, 1), ra.randint(0, 1), ra.randint(0, 3), ra.randint(0, 1), ra.randint(0, 1), ra.randint(0, 1), ra))
