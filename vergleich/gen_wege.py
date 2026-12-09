#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-2.0-or-later
# Befehlsfolgen fuer drv_wege (Wegsuche auf der echten RasterMap, Rust: terrain_core). Aufruf: gen_wege.py [anzahl] [startwert]
# 1. feste Grenzfaelle (vom Startwert unabhaengig), 2. Zufall auf spiegelgleichem Gelaende (Gleichstaende),
# 3. die Gelaende- und Wegsuche-Zeilen aus gen_route.py (dort laeuft die Rust-Seite nur auf SyntheticRasterMap).
import math, os, random, struct, subprocess, sys
N = int(sys.argv[1]) if len(sys.argv) > 1 else 2000
SEED = int(sys.argv[2]) if len(sys.argv) > 2 else 20261209
def h(x): return struct.pack('>d', float(x)).hex()
R = math.radians
def gp(lon, lat): return "%s %s" % (h(R(lon)), h(R(lat)))

def sym_mode(kind, w, l, hk): return (1 << 19) | (kind << 20) | (w << 3) | (l << 7) | (hk << 12)
def sym_map(mode, mask=65535, half=0.5):
    # 128x128 Rasterpunkte, Mitte (64,64) auf (0 Grad, 0 Grad): links/rechts spiegelgleich
    return "tmap 128 128 32 32 %d %d %s %s %s %s" % (mask, mode, h(-half), h(half), h(-half), h(half))
def ctx(mc=1.0, wb=0.0, wn=0.0, mode=1, climb=1, ceil=0, safety=150.0, pwd=1, smc=None):
    return "%d %s %s %s %s %s %s %d %d %d %s %d %d" % (pwd, h(mc), h(1.0), h(0.0), h(mc if smc is None else smc), h(wb), h(wn),
                                                     mode, climb, ceil, h(safety), 2, 1)
def troute(c, o, oa, d, da, hm=0, hc=0, cond=0, rep=0):
    return "troute %s %d %s %d %s %d %d %d %d" % (c, hm, gp(*o), oa, gp(*d), da, hc, cond, rep)

out = []
# ---- feste Grenzfaelle ----
# eben 300 m, Sicherheit 150 m: Ankunft genau auf, ueber und unter 450 m; Start unter Gelaende; Start = Ziel
out.append(sym_map(sym_mode(0, 0, 0, 0)))
for da in (449, 450, 451, 300, 299, 0, -100):
    for oa in (450, 451, 1500, 3000):
        out.append(troute(ctx(), (-0.1, 0.0), oa, (0.1, 0.0), da))
        out.append("tfi %s %d %s %d %d 5000 150" % (gp(-0.1, 0.0), oa, gp(0.1, 0.0), da, oa - da))
for oa in (200, 450, 2000):
    out.append(troute(ctx(), (0.0, 0.0), oa, (0.0, 0.0), oa))
    out.append("tgi %s %d 300 %s 0" % (gp(-0.1, 0.0), oa, gp(0.1, 0.0)))
# Riegel quer zur Strecke (Kind 1) und Riegel mit Luecke (Kind 2): beide Umwege gleich weit, ohne Wind
for kind in (1, 2, 3):
    for w, l, hk in ((2, 5, 3), (4, 5, 5), (8, 8, 3), (1, 12, 7), (6, 3, 1)):
        out.append(sym_map(sym_mode(kind, w, l, hk)))
        wall = 500 * (1 + hk)
        for oa, da in ((wall + 150, wall + 150), (wall + 149, 500), (wall + 151, 500), (wall - 200, 600), (3500, 400), (1500, 1500)):
            for o, d in (((-0.2, 0.0), (0.2, 0.0)), ((0.2, 0.0), (-0.2, 0.0)), ((0.0, -0.3), (0.0, 0.3)), ((-0.2, -0.2), (0.2, 0.2))):
                out.append(troute(ctx(), o, oa, d, da, rep=1 if oa > 3000 else 0))
            out.append(troute(ctx(climb=0, mc=0.0), (-0.2, 0.0), oa, (0.2, 0.0), da))
            out.append(troute(ctx(ceil=1, safety=0.0), (-0.2, 0.0), oa, (0.2, 0.0), da, hc=wall))
            out.append("tfi %s %d %s %d %d %d 150" % (gp(-0.2, 0.0), oa, gp(0.2, 0.0), da, max(0, oa - da), 5000))
            out.append("tfi %s %d %s %d %d %d 0" % (gp(-0.2, 0.0), oa, gp(0.2, 0.0), da, max(0, oa - da), wall))
            out.append("tgi %s %d 0 %s %d" % (gp(-0.2, 0.0), oa, gp(0.2, 0.0), 0))
# Kacheln fehlen (nur Uebersicht)
for mask in (0, 0x0f0f, 0xaaaa):
    out.append(sym_map(sym_mode(1, 4, 6, 3), mask))
    out.append(troute(ctx(), (-0.2, 0.0), 2500, (0.2, 0.0), 600))
    out.append(troute(ctx(wn=15.0, wb=1.5), (-0.2, 0.05), 3000, (0.2, -0.05), 600, rep=2))

# ---- Zufall auf spiegelgleichem Gelaende ----
r = random.Random(SEED)
def rpt():
    if r.random() < 0.5: return (r.choice([-0.3, -0.2, -0.1, 0.0, 0.1, 0.2, 0.3]), r.choice([-0.2, 0.0, 0.0, 0.2]))
    return (r.uniform(-0.45, 0.45), r.uniform(-0.45, 0.45))
for j in range(max(600, N // 4)):
    if j % 12 == 0:
        hk = r.randint(0, 7)
        out.append(sym_map(sym_mode(r.randint(1, 3), r.randint(1, 12), r.randint(2, 14), hk), r.choice([65535, 65535, 65535, r.getrandbits(16)]),
                           r.choice([0.5, 0.5, 0.25, 1.0])))
    wall = 500 * (1 + hk)
    oa = r.choice([wall + 150, wall + r.randint(-300, 900), 3500, r.randint(300, 4000)])
    da = r.choice([wall + 150, 400, r.randint(250, 3000)])
    c = ctx(mc=r.choice([0.0, 0.5, 1.0, 2.0, 3.0]), wn=r.choice([0.0, 0.0, 0.0, 10.0, 25.0]), wb=r.uniform(0, 6.3),
            mode=r.choice([1, 1, 1, 3]), climb=r.choice([0, 1, 1]), ceil=r.choice([0, 0, 1]), safety=r.choice([0.0, 150.0, 300.0]))
    o = rpt(); d = rpt()
    if r.random() < 0.5: d = (-o[0], o[1])
    out.append(troute(c, o, oa, d, da, hm=r.choice([0, 0, 300]), hc=r.choice([0, 0, wall, 3000, 5000]), rep=r.choice([0, 0, 0, 1, 2, 3])))
    if j % 3 == 0:
        out.append("tfi %s %d %s %d %d %d %d" % (gp(*o), oa, gp(*d), da, r.choice([0, max(0, oa - da)]), r.choice([0, wall, 5000]), r.choice([0, 150])))

# ---- Zeilen aus gen_route.py ----
KEEP = ("tmap", "th", "tfi", "tgi", "troute", "aroute", "troute2", "aroute2", "areset", "acircle", "apoly", "aopt")
here = os.path.dirname(os.path.abspath(__file__))
g = subprocess.run([sys.executable, os.path.join(here, "gen_route.py"), str(N), str(SEED)], capture_output=True, text=True, check=True).stdout
out += [l for l in g.splitlines() if l.split(" ", 1)[0] in KEEP]
print("\n".join(out))
