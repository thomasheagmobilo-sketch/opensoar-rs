#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-2.0-or-later
# Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
# Erzeugt Szenarien für drv_contest: Modus Z (ContestManager, alle 15 Wettbewerbsarten, Tick UND exhaustiv)
# und Modus T (Retrospective). Zeiten ab 1000 s, streng aufsteigend, Vorhersage-Zeit nach allen Spurpunkten,
# Inkrementell nur einschalten, keine Datumsgrenze (Asserts des Originals).
import math, random, struct, sys
random.seed(42)
N = int(sys.argv[1]) if len(sys.argv) > 1 else 2000
h = lambda x: struct.pack('>d', x).hex()
R_E = 6371000.0

def dest(lon, lat, brg, dist):
    """Zielpunkt auf Kugel (nur Erzeuger, die Prüflinge rechnen selbst)"""
    la = math.radians(lat); lo = math.radians(lon); d = dist / R_E
    la2 = math.asin(math.sin(la) * math.cos(d) + math.cos(la) * math.sin(d) * math.cos(brg))
    lo2 = lo + math.atan2(math.sin(brg) * math.sin(d) * math.cos(la), math.cos(d) - math.sin(la) * math.sin(la2))
    lon2 = (math.degrees(lo2) + 180.0) % 360.0 - 180.0
    return lon2, max(-85.0, min(85.0, math.degrees(la2)))

def leg(p, q, n, jitter):
    out = []
    for i in range(n):
        f = i / max(1, n)
        lon = p[0] + (q[0] - p[0]) * f + random.uniform(-jitter, jitter)
        lat = p[1] + (q[1] - p[1]) * f + random.uniform(-jitter, jitter)
        out.append((lon, lat))
    return out

def track(kind, n):
    lon0 = random.choice([8.5, 10.0, 14.0, -3.0, 25.0, 8.5, 11.0, -122.0])
    lat0 = random.choice([48.0, 50.0, 46.0, 40.0, 60.0, 0.5, -33.0, 48.0])
    sc = random.choice([0.0005, 0.002, 0.01, 0.02]) if kind != 'big' else 0.01
    pts = []
    if kind in ('tri', 'big'):
        L = random.choice([20e3, 60e3, 150e3, 320e3])
        a = (lon0, lat0)
        b = dest(lon0, lat0, random.uniform(0, 6.28), L)
        c = dest(lon0, lat0, random.uniform(0, 6.28), L * random.uniform(0.6, 1.2))
        k = n // 3
        pts = leg(a, b, k, sc) + leg(b, c, k, sc) + leg(c, a, n - 2 * k, sc)
    elif kind == 'outret':
        L = random.choice([30e3, 120e3, 400e3])
        b = dest(lon0, lat0, random.uniform(0, 6.28), L)
        k = n // 2
        pts = leg((lon0, lat0), b, k, sc) + leg(b, (lon0, lat0), n - k, sc)
    elif kind == 'zig':
        L = random.choice([20e3, 80e3, 200e3]); brg = random.uniform(0, 6.28)
        legs = random.randint(3, 7); pts = []
        cur = (lon0, lat0)
        for i in range(legs):
            nxt = dest(cur[0], cur[1], brg + (0.35 if i % 2 else -0.35), L / legs * 2)
            pts += leg(cur, nxt, max(2, n // legs), sc * 0.3)
            cur = nxt
        pts = pts[:n]
    elif kind == 'walk':
        x, y = lon0, lat0; brg = random.uniform(0, 6.28); pts = []
        for i in range(n):
            brg += random.uniform(-0.2, 0.2)
            x, y = dest(x, y, brg, random.uniform(100, 1500))
            pts.append((x, y))
    elif kind == 'ties':   # exakt gleiche Orte / Gitter -> Gleichstände
        g = [dest(lon0, lat0, i * 1.5708, 30e3) for i in range(4)]
        pts = [g[(i * 7 // max(1, n // 8)) % 4] for i in range(n)]
    elif kind == 'static':
        pts = [(lon0, lat0)] * n
    else:  # 'pent': Fünfeck mehrfach
        g = [dest(lon0, lat0, i * 1.2566, 50e3) for i in range(5)]
        k = n // 10
        for r in range(2):
            for i in range(5):
                pts += leg(g[i], g[(i + 1) % 5], k, sc * 0.1)
    return pts[:n] if len(pts) >= n else pts

def mk_points(pts, dt0):
    t = 1000 + random.randint(0, 5000)
    alt = random.uniform(500, 2500)
    lines = []
    for (lon, lat) in pts:
        t += max(1, int(random.choice([dt0, dt0, dt0, dt0 + 1, 2 * dt0])))
        alt = max(0.0, alt + random.uniform(-40, 40)) if random.random() < 0.9 else random.uniform(0, 3000)
        va = random.choice([0.0, random.uniform(-3, 5), random.uniform(-1, 1)])
        lines.append((t, lon, lat, alt, va, random.randint(0, 255)))
    return lines

def P(p):
    return ['P', str(p[0]), h(p[1]), h(p[2]), h(p[3]), h(p[4]), str(p[5])]

def PD(p):
    return ['PD', str(p[0]), h(p[1]), h(p[2]), h(p[3]), h(p[4]), str(p[5])]

# cova: zweiter Zufallsstrom, damit die bisherigen Zufallsfälle unverändert bleiben
rnd2 = random.Random(4242)

def post(ops):
    """Zusatzabfragen G (aktueller Pfad/Ergebnis/Stufen) nach U/X, doppelte Vorhersage (gleicher Ort), Wettbewerb NONE"""
    if rnd2.random() < 0.07:
        ops[1] = '15'
    out = []
    i = 0
    while i < len(ops):
        t = ops[i]
        out.append(t)
        if t == 'PD':
            out += ops[i + 1:i + 7]
            if rnd2.random() < 0.5:
                out += ['PD'] + ops[i + 1:i + 7] + ['U']
            i += 7
            continue
        if t in ('U', 'X') and rnd2.random() < 0.35:
            out.append('G')
        i += 1
    out.append('G')
    if rnd2.random() < 0.6:
        # cova2: Loeser einzeln rufen (FAILED-Zweige: zu wenig Punkte, nichts verbessert)
        for _ in range(rnd2.randint(1, 4)):
            out += ['SV', str(rnd2.randint(0, 5)), str(rnd2.randint(0, 1))]
        out.append('G')
    return out

def misc():
    toks = ['M']
    for k in range(4):
        sc = rnd2.choice([0.0, 0.0, rnd2.uniform(0.1, 900.0), rnd2.uniform(-5.0, 0.0)])
        di = rnd2.choice([0.0, rnd2.uniform(0.0, 900000.0)])
        ti = rnd2.choice([0.0, rnd2.uniform(0.0, 40000.0), rnd2.uniform(-10.0, 0.0)])
        n = rnd2.choice([0, 1, 2, 2, 3, 5, 10])
        toks += [h(sc), h(di), h(ti), str(n)]
        t = rnd2.randint(0, 5000)
        for q in range(n):
            t += rnd2.choice([0, 1, 30, 600])
            toks += [str(t), h(rnd2.uniform(-180, 180)), h(rnd2.uniform(-80, 80))]
    return ' '.join(toks)

def scenario():
    kind = random.choice(['tri', 'tri', 'outret', 'outret', 'zig', 'walk', 'ties', 'static', 'pent', 'tri'])
    big = random.random() < 0.06
    if big:
        n = random.choice([1500, 2500, 4000])
    else:
        n = random.choice([2, 3, 5, 12, 40, 90, 150, 250, 400, 600])
    dt0 = random.choice([1, 2, 5, 10, 30])
    pts = track(kind if not big else random.choice(['tri', 'walk', 'outret']), n)
    pl = mk_points(pts, dt0)
    c = random.randint(0, 14)
    pt = random.randint(0, 1)
    hc = random.choice([100, 100, 100, 70, 85, 115, 130])
    inc = random.randint(0, 1)
    ops = ['Z', str(c), str(pt), str(hc), str(inc)]
    mode = random.choice(['ex', 'ex', 'tick', 'tick', 'mix', 'xl'])
    if mode == 'ex':
        for p in pl: ops += P(p)
        ops += ['X']
    elif mode == 'xl':
        for p in pl: ops += P(p)
        ops += ['XL', str(random.choice([50, 300, 2000, 40000])), str(random.choice([5, 30, 300, 5000])), 'X']
    elif mode == 'tick':
        chunk = max(1, len(pl) // random.randint(3, 12))
        for i, p in enumerate(pl):
            ops += P(p)
            if (i + 1) % chunk == 0:
                ops += ['U'] * random.randint(1, 4)
        ops += ['U', 'U']
    else:
        chunk = max(1, len(pl) // random.randint(2, 8))
        for i, p in enumerate(pl):
            ops += P(p)
            if (i + 1) % chunk == 0:
                r = random.random()
                if r < 0.35: ops += ['U']
                elif r < 0.6 and i > 0:
                    q = pl[i]; ops += PD((pl[-1][0] + random.randint(20, 400), q[1] + random.uniform(-0.01, 0.01), q[2] + random.uniform(-0.01, 0.01), q[3], q[4], q[5])); ops += ['U']
                elif r < 0.7: ops += ['SC', str(random.randint(0, 14))]; ops += ['U']
                elif r < 0.78: ops += ['SH', str(random.choice([70, 100, 120]))]; ops += ['U']
                elif r < 0.85: ops += ['SI', '1']; ops += ['U']   # nur einschalten: Ausschalten verletzt Assert in AddIncrementalEdges
                elif r < 0.9: ops += ['R', 'U']
                else: ops += ['X']
        ops += ['U', 'X']
    return ' '.join(post(ops))

def retro():
    lon0 = random.choice([8.5, 10.0, 14.0, -3.0]); lat0 = random.choice([48.0, 50.0, 46.0, 40.0])
    nw = random.randint(1, 12)
    wps = []
    for i in range(nw):
        wps.append(dest(lon0, lat0, random.uniform(0, 6.28), random.choice([5e3, 30e3, 80e3, 200e3]) * random.random()))
    sr = random.choice([15000.0, 15000.0, 5000.0, 30000.0])
    at = random.choice([25.0, 25.0, 10.0, 60.0])
    ns = random.randint(5, 200)
    samples = []
    cur = wps[0] if random.random() < 0.7 else (lon0, lat0)
    for i in range(ns):
        if random.random() < 0.1:
            cur = random.choice(wps)
        brg = random.uniform(0, 6.28)
        cur = dest(cur[0], cur[1], brg, random.choice([300, 2000, 9000, 30000]) * random.random())
        samples.append(cur)
    toks = ['T', str(nw)]
    for w in wps: toks += [h(w[0]), h(w[1])]
    clr = random.random() < 0.05
    toks += [h(sr), h(at), str(ns + (1 if clr else 0))]
    for i, s in enumerate(samples):
        if clr and i == ns // 2:
            toks += ['CLR', 'CLR']
        toks += [h(s[0]), h(s[1])]
    if len(toks) and clr:
        pass
    return ' '.join(toks)

for i in range(N):
    print(retro() if i % 10 == 9 else scenario())
for i in range(300):
    print(misc())

# cova2 (01.12.): gezielte Szenarien fuer bisher ungedeckte Zweige (eigener Zufallsstrom, aendert die Altfaelle nicht)
rnd3 = random.Random(777)

def mk_points3(pts, dt, alt0, slope):
    t = 1000 + rnd3.randint(0, 500)
    out = []
    for i, (lon, lat) in enumerate(pts):
        t += dt
        out.append((t, lon, lat, max(0.0, alt0 + slope * i), 0.0, 0))
    return out

def fam_pd(c, kind, pt, inc):
    """Vorhersage (PD) in allen Wettbewerben: vor der ersten Spur, dann abweichende Orte -> Zuruecksetzen"""
    pts = track(kind, 60)
    pl = mk_points(pts, 10)
    ops = ['Z', str(c), str(pt), '100', str(inc)]
    q = pl[0]
    ops += PD((pl[0][0] - 5, q[1], q[2], q[3], q[4], q[5]))   # master leer
    for i, p in enumerate(pl[:30]):
        ops += P(p)
    ops += ['U', 'U']
    q = pl[29]
    for k in range(3):
        tt = pl[-1][0] + 100 + 50 * k
        ops += PD((tt, q[1] + 0.01 * (k + 1), q[2] - 0.01 * k, q[3], q[4], q[5])) + ['U', 'G']
    ops += PD((pl[-1][0] + 400, q[1] + 0.03, q[2] - 0.02, q[3], q[4], q[5])) + ['X', 'G']
    for p in pl[30:]:
        ops += P(p)
    ops += PD((pl[-1][0] + 900, q[1] - 0.03, q[2] + 0.02, q[3], q[4], q[5])) + ['U', 'X', 'R', 'G']
    return ' '.join(ops)

for c in range(16):
    for kind in ('tri', 'walk', 'outret', 'zig'):
        for pt in (0, 1):
            for inc in (0, 1):
                print(fam_pd(c, kind, pt, inc))

def fam_sprint(c, n, dt, alt0, slope, kind, inc, mode):
    pts = track(kind, n)
    pl = mk_points3(pts, dt, alt0, slope)
    ops = ['Z', str(c), '0', '100', str(inc)]
    if mode == 0:
        for p in pl: ops += P(p)
        ops += ['U', 'X', 'G']
    elif mode == 1:
        for i, p in enumerate(pl):
            ops += P(p)
            if i % 7 == 6: ops += ['U']
        ops += ['U', 'X', 'G']
    else:
        ops += P(pl[0]) + ['U', 'X'] + P(pl[1]) + ['U', 'X']
        for p in pl[2:]: ops += P(p)
        ops += ['U', 'U', 'X', 'G']
    return ' '.join(ops)

for c in (0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14):
    for (n, dt, a0, sl) in ((40, 400, 2500.0, 0.0), (60, 250, 3000.0, -80.0), (30, 600, 2000.0, 0.0), (12, 800, 3000.0, -400.0), (50, 300, 500.0, 40.0), (3, 5000, 2500.0, -900.0)):
        for kind in ('walk', 'tri', 'static'):
            for inc in (0, 1):
                for mode in (0, 1, 2):
                    print(fam_sprint(c, n, dt, a0, sl, kind, inc, mode))

# cova2: Einzelaufrufe der Loeser bei wenig Punkten / mehrfach (Reihenfolge der Zufallsstroeme bleibt unberuehrt: eigener Block am Ende)
for c in (0, 1, 2, 3, 4, 5, 14):
    for npts in (0, 1, 2, 3, 5, 12):
        for inc in (0, 1):
            ops = ['Z', str(c), '0', '100', str(inc)]
            pts = track('walk', max(npts, 2))
            pl = mk_points(pts, 5)[:npts]
            for p in pl: ops += P(p)
            for k in range(6):
                ops += ['SV', str(k), '0', 'SV', str(k), '1', 'SV', str(k), '1']
            ops += ['U', 'X', 'G']
            for k in range(6):
                ops += ['SV', str(k), '0', 'SV', str(k), '1']
            ops += ['G']
            print(' '.join(ops))

# cova2: tiefe Warteschlange bei lauter gleichen Schluesseln (static, wenige Punkte)
for c in range(15):
    for npts in (3, 4, 5, 6, 8, 12, 30):
        for pt in (0, 1):
            ops = ['Z', str(c), str(pt), '100', '0']
            pl = mk_points(track('static', npts), 5)
            for p in pl: ops += P(p)
            ops += ['X', 'G', 'U', 'G']
            print(' '.join(ops))


# cova4: Spuren leeren, waehrend ein Dreiecksloeser laeuft (Op TD); danach wieder Punkte -> n_points < 3 bei running
rnd4 = random.Random(31337)
for c in range(15):
    for kind in ('tri', 'walk', 'pent'):
        for pt in (0, 1):
            for inc in (0, 1):
                n = 200
                pl = mk_points(track(kind, n), 10)
                ops = ['Z', str(c), str(pt), '100', str(inc)]
                for i, p in enumerate(pl):
                    ops += P(p)
                    if i % 60 == 59: ops += ['U']
                ops += ['XL', str(rnd4.choice([20, 60, 200])), '1000000'] if rnd4.random() < 0.8 else []
                ops += ['TD']
                t0 = pl[-1][0]
                for j in range(rnd4.randint(3, 8)):
                    q = pl[(j * 37) % n]
                    ops += P((t0 + 10 * (j + 1), q[1], q[2], q[3], q[4], q[5]))
                ops += ['U', 'U', 'X', 'G']
                print(' '.join(ops))

# cova4b: wenige feste, kollineare Orte, in Laeufen wiederholt (viele Bereiche mit df_max=0, kein gueltiges Dreieck) -> Warteschlange gross, Schluessel 0
rnd5 = random.Random(2718)
for c in range(15):
    for nloc in (2, 3, 4):
        for pt in (0, 1):
            n = rnd5.choice([120, 200])
            lon0 = rnd5.choice([8.5, 10.0, 14.0]); lat0 = rnd5.choice([48.0, 50.0, 46.0])
            brg = rnd5.uniform(0, 6.28)
            locs = [dest(lon0, lat0, brg, rnd5.choice([30e3, 80e3, 200e3]) * k / max(1, nloc - 1)) for k in range(nloc)]
            seq = []
            while len(seq) < n:
                l = rnd5.choice(locs)
                seq += [l] * rnd5.randint(1, 12)
            seq = seq[:n]
            pl = mk_points(seq, 10)
            ops = ['Z', str(c), str(pt), '100', '0']
            for i, p in enumerate(pl):
                ops += P(p)
                if i % 50 == 49: ops += ['U']
            ops += ['U', 'X', 'G']
            print(' '.join(ops))

# cova5: nach abgeschlossener exhaustiver Loesung Punkte am GLEICHEN Ort anhaengen (Treiber setzt average_delta_* = 0, daher
# ist der Master "nicht wesentlich" veraendert) -> update_trace_base: Zweig "force" mit incremental=1 und continuous=0
rnd6 = random.Random(5150)
for c in range(15):
    for kind in ('walk', 'static', 'tri'):
        for pt in (0, 1):
            for inc in (0, 1):
                pl = mk_points(track(kind, 60), 10)
                ops = ['Z', str(c), str(pt), '100', str(inc)]
                for p in pl: ops += P(p)
                ops += ['U', 'U', 'X', 'G']
                q = pl[-1]; t0 = q[0]
                for j in range(3):
                    ops += P((t0 + 10 * (j + 1), q[1], q[2], q[3], q[4], q[5]))
                    ops += ['X', 'G']
                for k in range(6):
                    t0 += 40
                    ops += P((t0, q[1], q[2], q[3], q[4], q[5]))
                    ops += ['SV', str(k), '1']
                ops += ['G']
                print(' '.join(ops))

# cova5: contest_manager.rs:129 -- olc_classic hat Punkte + Vorhersage (nur bei OLC_CLASSIC/LEAGUE/PLUS geloest), dann
# SC auf anderen Wettbewerb und PD an anderem Ort: olc_classic.set_predicted liefert true, Wettbewerb ist NICHT OLC_*
for c in range(15):
    for kind in ('walk', 'tri'):
        for inc in (0, 1):
            pl = mk_points(track(kind, 50), 10)
            ops = ['Z', '2', '0', '100', str(inc)]
            for p in pl: ops += P(p)
            q = pl[-1]
            ops += ['U', 'U', 'X', 'G']
            ops += PD((q[0] + 30, q[1] + 0.003, q[2] - 0.002, q[3], q[4], 0))
            ops += ['U', 'X', 'G', 'SC', str(c)]
            for j in range(3):
                ops += PD((q[0] + 60 + 30 * j, q[1] + 0.004 * (j + 2), q[2] - 0.003 * (j + 2), q[3], q[4], 0))
                ops += ['U', 'X', 'G']
            print(' '.join(ops))

# cova9: Sprint-Spur mit Zeitfenster 20000 s (Modus ZW): Flug laenger als 120 min, damit OLCSprint::FindStart
# (OLCSprint.cpp:51-54) vorspult (contest_dijkstra.rs:100/101) und die Starthoehe des vorgespulten Punktes die
# Startbedingung verletzen kann (OLCSprint.cpp:70-71 -> keine Startkante -> ContestDijkstra.cpp:107-108 FAILED)
rnd9 = random.Random(9099)
for prof in ('hump', 'rise', 'flat', 'hump', 'fall'):
    for inc in (0, 1):
        for npts in (260, 420):
            pl = mk_points(track('walk', npts), 40)
            q = []
            m = len(pl)
            for i, p in enumerate(pl):
                f = i / max(1, m - 1)
                if prof == 'hump':
                    a = 300.0 + 2500.0 * math.sin(math.pi * f)
                elif prof == 'rise':
                    a = 300.0 + 2500.0 * f
                elif prof == 'fall':
                    a = 2800.0 - 2500.0 * f
                else:
                    a = 1500.0
                q.append((p[0], p[1], p[2], a, p[4], p[5]))
            ops = ['ZW', '20000', '0', '0', '100', str(inc)]
            k = 0
            for p in q:
                ops += P(p)
                k += 1
                if k % 97 == 0:
                    ops += ['U', 'G']
            ops += ['U', 'U', 'X', 'G']
            print(' '.join(ops))

# cova14: Rueckgabewert des Loesers bei leerem Dijkstra (contest_dijkstra.rs:554, ContestDijkstra.cpp:107-108).
# ContestManager unterscheidet nur VALID/nicht VALID, daher bisher nicht beobachtbar. Hier der Loeser direkt
# (Op SV, FAILED=2/INCOMPLETE=3) auf fallenden Hoehenprofilen (Sprint: Starthoehe > Endhoehe -> keine Startkante),
# je mit und ohne Zeitfenster-Vorspulen (Modus ZW 20000 s / Z), danach SV nochmal und G (Zwischenwerte).
for prof in ('fall', 'fall', 'hump', 'rise'):
    for inc in (0, 1):
        for mode in (('ZW', '20000'), ('Z',)):
            npts = 420 if mode[0] == 'ZW' else 260
            pl = mk_points(track('walk', npts), 40)
            m = len(pl)
            q = []
            for i, p in enumerate(pl):
                f = i / max(1, m - 1)
                a = {'fall': 2800.0 - 2500.0 * f, 'hump': 300.0 + 2500.0 * math.sin(math.pi * f),
                     'rise': 300.0 + 2500.0 * f}[prof]
                q.append((p[0], p[1], p[2], a, p[4], p[5]))
            ops = list(mode) + ['0', '0', '100', str(inc)]
            k = 0
            for p in q:
                ops += P(p)
                k += 1
                if k % 70 == 0:
                    ops += ['SV', '1', '0', 'SV', '1', '1']
            ops += ['SV', '1', '0', 'SV', '1', '0', 'SV', '1', '1', 'G', 'U', 'SV', '1', '1', 'G', 'R', 'SV', '1', '1']
            print(' '.join(ops))

# cova14 (Teil 2): weitere Loeser direkt (Op SV): 6/7 Charron klein/gross (Spur tri), 8 OLC-League, 9 WeGlide-Free,
# dazu jeden Loeser 0-9 mehrfach hintereinander ohne neue Daten (ContestDijkstra.cpp:80-82 "keine neuen Daten" FAILED)
# und vor dem ersten Punkt (zu wenig Daten). Ausgabe sv=1 VALID / 2 FAILED / 3 INCOMPLETE.
for prof in ('fall', 'hump', 'rise'):
    for inc in (0, 1):
        for npts in (3, 40, 260):
            pl = mk_points(track('walk', npts), 40)
            m = len(pl)
            q = []
            for i, p in enumerate(pl):
                f = i / max(1, m - 1)
                a = {'fall': 2800.0 - 2500.0 * f, 'hump': 300.0 + 2500.0 * math.sin(math.pi * f),
                     'rise': 300.0 + 2500.0 * f}[prof]
                q.append((p[0], p[1], p[2], a, p[4], p[5]))
            ops = ['Z', '0', '0', '100', str(inc)]
            for k in range(10):
                ops += ['SV', str(k), '1']
            for j, p in enumerate(q):
                ops += P(p)
                if j in (0, 1, 2, 5, m - 1):
                    for k in range(10):
                        ops += ['SV', str(k), '0']
            for rep in range(2):
                for k in range(10):
                    ops += ['SV', str(k), '1', 'SV', str(k), '1', 'SV', str(k), '0']
            ops += ['G', 'X', 'SV', '9', '1', 'SV', '9', '0', 'SV', '8', '1', 'U', 'G']
            print(' '.join(ops))

# cova14 (Teil 3): (a) Sprint-Loeser im INCOMPLETE-Zustand (SV 1 0, 25 Schritte), danach faellt die Hoehe unter die
# Starthoehe -> OLCSprint::UpdateTrace leert die Spur (OLCSprint.cpp:60-); ContestDijkstra.cpp:89-92 n_points<num_stages
# -> FAILED (contest_dijkstra.rs:540). (b) cova4-Szenario mit Op TS: Dreiecksloeser direkt nach TD und neuen Punkten
# (triangle_contest.rs:483, n_points<3 bei laufendem Loeser).
for inc in (0, 1):
    for npts in (200, 300):
        for drop in (1, 3):
            pl = mk_points(track('walk', npts), 40)
            m = len(pl)
            q = []
            for i, p in enumerate(pl):
                f = i / max(1, m - 1)
                a = 300.0 + 1500.0 * f if i < m - drop * 3 else 100.0
                q.append((p[0], p[1], p[2], a, p[4], p[5]))
            ops = ['ZW', '20000', '0', '0', '100', str(inc)]
            for j, p in enumerate(q):
                ops += P(p)
                if j % 25 == 24 or j >= m - drop * 3 - 1:
                    ops += ['SV', '1', '0']
            ops += ['SV', '1', '0', 'G']
            print(' '.join(ops))
rnd14 = random.Random(1414)
for c in (0, 1, 4, 5, 6, 10, 12):
    for kind in ('tri', 'walk'):
        for inc in (0, 1):
            n = 200
            pl = mk_points(track(kind, n), 10)
            ops = ['Z', str(c), '0', '100', str(inc)]
            for i, p in enumerate(pl):
                ops += P(p)
                if i % 60 == 59: ops += ['U']
            ops += ['XL', str(rnd14.choice([20, 60, 200])), '1000000', 'TD']
            t0 = pl[-1][0]
            for j in range(rnd14.randint(3, 8)):
                q = pl[(j * 37) % n]
                ops += P((t0 + 10 * (j + 1), q[1], q[2], q[3], q[4], q[5]))
                ops += ['TS', '0']
            ops += ['TS', '1', 'U', 'TS', '0', 'X', 'G']
            print(' '.join(ops))

# mut2 (a): Dijkstra-Loeser unfertig (XL mit kleiner Schrittzahl), dann Punkte anhaengen (Master nur erweitert, keine
# Ausduennung) und exhaustiv loesen -> ContestDijkstra::UpdateTrace Zweig force mit incremental && continuous
# (contest_dijkstra.rs:254). (b): nach fertiger Loesung X, dann TD (Spuren leeren, Loeser mit zu kleinem Master rufen),
# dann TR (Ergebnis OLC-FAI/WeGlide-FAI) -> is_complete bleibt false (triangle_contest.rs:472).
rnd15 = random.Random(2424)
for c in (0, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14):
    for kind in ('tri', 'walk'):
        n = 150
        pl = mk_points(track(kind, n), 10)
        ops = ['Z', str(c), '0', '100', '1']
        for i, p in enumerate(pl[:100]):
            ops += P(p)
        ops += ['U', 'XL', str(rnd15.choice([20, 60, 200])), '1000000', 'G']
        for i, p in enumerate(pl[100:]):
            ops += P(p)
            if i % 10 == 9: ops += ['XL', str(rnd15.choice([30, 100])), '1000000', 'G']
        ops += ['X', 'G']
        print(' '.join(ops))
for c in (5, 6, 7, 10, 12):
    for kind in ('tri', 'walk'):
        for inc in (0, 1):
            n = 120
            pl = mk_points(track(kind, n), 10)
            ops = ['Z', str(c), '0', '100', str(inc)]
            for p in pl: ops += P(p)
            ops += ['X', 'G', 'TD', 'TR', 'G']
            print(' '.join(ops))

# mut2 (c): Iterationsreihenfolge der kopierten Kantentabelle (Modus E): viele Schluessel, Kollisionen mod 4093
# (65536 mod 4093 = 48), zufaellige Einfuegereihenfolge -> libcxx_iteration_order (contest_dijkstra.rs:597ff).
rnd16 = random.Random(4093)
for n in (5, 20, 100, 400, 1500, 3000, 6000):
    for rep in range(6):
        keys = set()
        while len(keys) < n:
            keys.add((rnd16.randint(0, 7), rnd16.randint(0, 3000)))
        keys = list(keys); rnd16.shuffle(keys)
        print('E', n, ' '.join(f'{a} {b}' for a, b in keys))

# mut2 (d): Retrospective-Grenzfall dist_wpwp == search_range (retrospective.rs:157): drei Wegpunkte auf einer Linie,
# Abtastwerte exakt auf den Wegpunkten, Suchradius "D" = Abstand Wegpunkt 1-2 (Treiber rechnet ihn selbst).
for k in range(8):
    lon0 = [8.5, 10.0, 14.0, -3.0, 25.0, 11.0, 8.5, 12.0][k]; lat0 = [48.0, 50.0, 46.0, 40.0, 60.0, 0.5, -33.0, 52.0][k]
    brg = 0.3 + 0.7 * k
    w0 = (lon0, lat0); w1 = dest(lon0, lat0, brg, 60e3 + 5e3 * k); w2 = dest(lon0, lat0, brg, 90e3 + 5e3 * k)
    toks = ['T', '3'] + [h(x) for w in (w0, w1, w2) for x in w] + ['D', h(25.0), '4']
    for w in (w0, w1, w2, w2):
        toks += [h(w[0]), h(w[1])]
    print(' '.join(toks))

# mut2 (e): OLCTriangleValidator::IsIntegral an der Grenze d_total == 500000 m (olc_triangle_rules.rs:87, Modus L):
# Seiten (m, abgeschnitten) 130000+150000+220000; kuerzeste 26 % -> grosse Regel (>=25 %) erfuellt, kleine (>=28 %) nicht.
# Punkte per Suche gegen die echte Abstandsfunktion (Bruchteile 0,1-0,9 von der Ganzzahlgrenze entfernt).
for tri in (
    ((10.0, 48.0), (10.528594686217911, 49.117301885987565), (12.565346129535097, 49.013113594846416)),
    ((10.0, 48.0), (10.5287482828414, 49.11761908544029), (12.565014831338729, 49.0134924070182)),
    ((10.0, 48.0), (10.528901881429437, 49.11793628468925), (12.564683503714507, 49.01387105256544)),
):
    for perm in ((0, 1, 2), (1, 2, 0), (2, 0, 1), (0, 2, 1)):
        print('L ' + ' '.join(h(x) for i in perm for x in tri[i]))

# ---------------------------------------------------------------- grz3
# Grenzwerte: Handicap, Regelwahl und Spuren mit 0/1/2 Punkten (Auftrag grz3).
# Eigener Zufallsstrom; alte Ausgabe bleibt unveraendert.
rnd3 = random.Random(70934)
_handicaps = (1, 3, 100, 400, 4294967295)  # 0 trifft assert(handicap != 0), AbstractContest.hpp:116/127

_bt = [(10.0, 48.0), (10.30, 48.15), (10.10, 48.35), (10.0, 48.0),
       (9.85, 48.12), (10.18, 48.28), (10.45, 48.08)]


def _trace_tokens(pts, t0=1000):
    toks = []
    for i, (lon, lat) in enumerate(pts):
        toks += P((t0 + 10 * i, lon, lat, 1500.0 + 0.5 * i, 0.0, 0))
    return toks


# alle ContestRule-Werte, Handicap-Grenzen, Spurlaengen 0/1/2
for c in range(16):
    for hc in _handicaps:
        for npts in (0, 1, 2):
            toks = ['Z', str(c), '0', str(hc), '0']
            toks += _trace_tokens(_bt[:npts])
            toks += ['U', 'X', 'G']
            print(' '.join(toks))

# Regelwahl ueber alle Werte mit vollstaendiger Spur und Handicap-Grenzen
for c in range(16):
    for hc in (1, 100, 4294967295):
        toks = ['Z', str(c), '0', str(hc), '0'] + _trace_tokens(_bt) + ['U', 'X', 'G']
        print(' '.join(toks))

# laufender Wettbewerb: Handicap waehrend der Spur aendern (Ueberlauf in ApplyShiftedHandicap)
for c in range(16):
    for hc0, hc1 in ((100, 4294967295), (4294967295, 1), (1, 400), (400, 1)):
        toks = ['Z', str(c), '0', str(hc0), '0'] + _trace_tokens(_bt[:5])
        toks += ['SH', str(hc1)] + _trace_tokens(_bt[5:], 1500) + ['U', 'X', 'G']
        print(' '.join(toks))

# inkrementeller Modus mit 0/1/2 Punkten
for c in range(16):
    for npts in (0, 1, 2):
        toks = ['Z', str(c), '0', str(4294967295), '1']
        toks += _trace_tokens(_bt[:npts])
        toks += ['U', 'X', 'G']
        print(' '.join(toks))

# w18: Aktualisierung ohne neue Punkte (TraceManager::UpdateTraceTail liefert false), Folgen aus U/X
for c in range(16):
    for inc in (0, 1):
        for seq in (['U', 'X', 'U', 'X', 'U', 'G'], ['U', 'X', 'X', 'X', 'G'], ['U', 'U', 'U', 'X', 'U', 'X', 'G'], ['X', 'U', 'X', 'U', 'G']):
            for npts in (0, 1, 2, 5, 12, 16):
                toks = ['Z', str(c), '0', '100', str(inc)] + _trace_tokens(_bt[:npts]) + seq
                print(' '.join(toks))

# w18: IsIntegral mit Schwellen (olc_triangle_rules.rs:75 kleines Dreieck, kuerzeste Seite < 27,5 %)
_rl = random.Random(1818)
for _i in range(600):
    _md = _rl.choice([100, 1000, 30000, 200000])
    _large = _rl.choice([0, 1, _md * 3, _md * 3 + 1, _md * 3 - 1, 2 ** 31, 4294967295, _md * 10])
    _sh = int(_md * _rl.choice([0.5, 0.8, 0.9, 0.92, 0.97, 1.0, 1.05, 1.3]))
    _lg = int(_md * _rl.choice([0.9, 1.0, 1.1, 1.3, 1.5, 2.0]))
    _lon0, _lat0 = _rl.uniform(-30, 30), _rl.uniform(-60, 60)
    _g = [(_lon0, _lat0), (_lon0 + _rl.uniform(0.01, 0.6), _lat0 + _rl.uniform(0.0, 0.3)), (_lon0 + _rl.uniform(0.0, 0.4), _lat0 + _rl.uniform(0.1, 0.5))]
    print('L2 %d %d %d %d ' % (_large, _sh, _lg, _md) + ' '.join(h(a) + ' ' + h(b) for a, b in _g))

# w18: Obergrenze laengste Seite (olc_triangle_rules.rs:69, longest*24 > 3*md*11): Werte um die Schwelle
_r2 = random.Random(1819)
for _i in range(500):
    _md = _r2.choice([1000, 24000, 30000, 240000])
    _large = _r2.choice([0, _md * 3, 2 ** 31])
    _lg = int(_md * _r2.choice([1.3, 1.37, 1.3749, 1.375, 1.3751, 1.38, 1.40, 1.43, 1.44, 1.5])) + _r2.choice([-1, 0, 0, 1])
    _sh = int(_md * _r2.choice([0.3, 0.5, 0.7, 0.8]))
    _lon0, _lat0 = _r2.uniform(-30, 30), _r2.uniform(-60, 60)
    _g = [(_lon0, _lat0), (_lon0 + _r2.uniform(0.01, 0.6), _lat0 + _r2.uniform(0.0, 0.3)), (_lon0 + _r2.uniform(0.0, 0.4), _lat0 + _r2.uniform(0.1, 0.5))]
    print('L2 %d %d %d %d ' % (_large, _sh, _lg, _md) + ' '.join(h(a) + ' ' + h(b) for a, b in _g))

# w18: alle Spurpunkte am selben Ort (SISAT: prune_interior laesst < 2 Punkte, contest_dijkstra.rs:316), Sprint mit < 2 Punkten
for c in range(16):
    for npts in (1, 2, 3, 10, 40):
        for inc in (0, 1):
            toks = ['Z', str(c), '0', '100', str(inc)]
            for i in range(npts):
                toks += P((1000 + 30 * i, 9.5, 48.5, 1500.0 + i, 0.0, 0))
            toks += ['U', 'X', 'U', 'X', 'G']
            print(' '.join(toks))

# w23: OLCSprint::UpdateTrace direkt mit weniger als 2 Master-Punkten (contest_dijkstra.rs update_trace, Zweig size < 2)
rnd23 = random.Random(2323)
for rep in range(12):
    pl = mk_points(track(rnd23.choice(['tri', 'walk', 'static']), 30), 10)
    ops = ['Z', str(rnd23.choice([0, 3])), str(rnd23.randint(0, 1)), '100', str(rnd23.randint(0, 1))]
    ops += ['UT', str(rnd23.randint(0, 1)), 'G']
    ops += P(pl[0]) + ['UT', str(rnd23.randint(0, 1)), 'U', 'G']
    for p in pl[1:]: ops += P(p)
    ops += ['UT', '1', 'U', 'X', 'G', 'UT', '0', 'G']
    print(' '.join(ops))

# w21: Modus B = eigenstaendiger Basis-TriangleContest (TriangleKind::Base; triangle_contest.rs:512 calculate_result Base,
# :454 update_trace ohne Neuberechnung: Punkte am gleichen Ort angehaengt, inc=0 oder Loesung unvollstaendig)
rnd21 = random.Random(2121)
for kind in ('tri', 'walk', 'static', 'outret', 'zig'):
    for pt in (0, 1):
        for inc in (0, 1):
            for hc in (100, 85):
                for rep in range(3):
                    pl = mk_points(track(kind, 40 + 20 * rep), 10)
                    ops = ['B', str(pt), str(hc), str(inc)]
                    ops += ['S', '1']                      # leere Spur
                    for p in pl[:2]: ops += P(p)
                    ops += ['S', '1']                      # < 3 Punkte
                    for p in pl[2:]: ops += P(p)
                    ops += ['S', '0', 'S', '0', 'S', '1', 'S', '1']
                    q = pl[-1]; t0 = q[0]
                    for j in range(3):                     # Punkte am gleichen Ort: Master nicht wesentlich veraendert
                        t0 += 10
                        ops += P((t0, q[1], q[2], q[3], q[4], q[5]))
                        ops += ['S', '1']
                    ops += P((t0 + 5, q[1], q[2], q[3], q[4], q[5])) + ['S', '0']
                    ops += PD((t0 + 500, q[1] + 0.02, q[2] - 0.01, q[3], q[4], q[5])) + ['S', '1']
                    ops += ['SI', str(1 - inc), 'S', '1', 'R', 'S', '1']
                    print(' '.join(ops))
