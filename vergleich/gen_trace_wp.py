#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-2.0-or-later
# Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
import random, struct, sys
random.seed(42)
N = int(sys.argv[1]) if len(sys.argv) > 1 else 2000
h = lambda x: struct.pack('>d', x).hex()
def hx(s): return 'x' + s.encode('latin-1').hex()
POOL = ['ALPHA', 'Alpha', 'ALPENHOF', 'Berg-Nord', 'berg nord', 'BERGSEE', 'Aachen', 'AACHEN2', 'Zug', 'Zugspitze',
        'Langenfeld Airfield', 'LANGEN', 'Flugplatz 7', 'EDDF', 'EDDS', 'ED-DS', 'a', 'ab', 'abc', 'abcdefg',
        'abcdefgh', 'abcdefghijklmnop', 'abcdefghijklmnoq', '1234567', '12345678', '123456789012345', '', '--', '(takeoff)',
        'Hohe Wand 1', 'Hohe Wand 2', 'HohenSteig', 'Kapelle', 'Kapellenberg', 'K', 'Kuh', 'Kuhstall']
def rname():
    r = random.random()
    if r < 0.6: return random.choice(POOL)
    n = random.randint(0, 22)
    return ''.join(random.choice('ABCDEFabcdef0123 -_.') for _ in range(n))
def pt(c):
    lon0, lat0, sp = c
    lon = lon0 + random.uniform(-sp, sp)
    lon = (lon + 180.0) % 360.0 - 180.0
    return (lon, max(-89.0, min(89.0, lat0 + random.uniform(-sp, sp))))
USED = []
def wp(c, grid):
    if grid and random.random() < 0.3:
        lon, lat = grid[random.randrange(len(grid))]
    else:
        lon, lat = pt(c)
    grid.append((lon, lat))
    el = random.choice([0.0, 100.0, 523.5, 1234.0, random.uniform(0, 3000)])
    typ = random.choice([0, 1, 2, 2, 1, 11, 3, random.randint(0, 19)])
    org = random.choice([0, 1, 1, 2, 3, 4, 5])
    if random.random() < 0.15: typ, org = 11, 1
    f = random.randint(0, 31) if random.random() < 0.3 else 0
    nm = rname(); USED.append((lon, lat, nm))
    return ['A', h(lon), h(lat), h(el), str(random.randint(0, 1)), str(typ), str(org), hx(nm), hx(rname() if random.random() < 0.5 else ''), f and str(f) or '0', str(random.randint(0, 99))][:11]
def fix(a):  # A lon lat el hasel type org name short flags origid  (10 Felder nach "A")
    return a
def line():
    c = random.choice([(8.5, 50.0, 0.3), (8.5, 50.0, 3.0), (-70.0, 40.0, 1.0), (10.0, 85.0, 2.0), (179.8, 0.0, 0.5), (11.0, 48.0, 0.01), (8.5, 50.0, 0.0)])
    grid = []
    ops = []
    ids = 0
    n0 = random.choice([0, 1, 2, 3, 5, 8, 12, 20, 40])
    def app():
        nonlocal ids
        ops.extend(wp(c, grid)); ids += 1
    USED.clear(); used = USED
    for _ in range(n0): app()
    if random.random() < 0.55: ops.append('O')
    for _ in range(random.randint(3, 14)):
        r = random.random()
        if r < 0.10: app()
        elif r < 0.22: ops.append('O')
        elif r < 0.30: ops += ['N', hx(random.choice(POOL))]
        elif r < 0.40: ops += ['V', hx(random.choice([p[:random.randint(0, 6)] for p in POOL]))]
        elif r < 0.50:
            lon, lat = pt(c); ops += [random.choice('GLK'), h(lon), h(lat), h(random.choice([0.0, 100.0, 5000.0, 20000.0, 500000.0, random.uniform(0, 60000)]))]
        elif r < 0.56:
            lon, lat = pt(c); ops += ['R', h(lon), h(lat), h(random.choice([0.0, 1000.0, 10000.0, 100000.0, random.uniform(0, 80000)]))]
        elif r < 0.60: ops += ['I', str(random.randint(0, ids + 1))]
        elif r < 0.64: ops += ['H', str(random.randint(0, ids + 1))]
        elif r < 0.655:
            khz = random.choice([0, 117995, 118000, 118005, 118020, 118025, 122500, 123450, 136990, 136995, 137000, 140000, random.randint(110000, 140000)])
            mhz = random.choice([0.0, 118.0, 122.5, 123.45, 136.995, 137.0, random.uniform(100.0, 150.0)])
            txt = random.choice(['', 'abc', '118', '122.5', '123.450', '136.995', '137.0', '122,5', ' 122.5', '%.3f' % random.uniform(110, 140), '%.4f' % random.uniform(117, 138)])
            ops += ['Y', str(khz), str(random.choice([-25, -5, 5, 25, 8, -8, 0, 1000])), h(mhz), hx(txt)]
        elif r < 0.67: ops.append('F')
        elif r < 0.73: ops += ['S', hx(random.choice([p[:random.randint(0, 6)] for p in POOL])), str(random.randint(1, 30))]
        elif r < 0.77:
            a = wp(c, grid)
            if used and random.random() < 0.6:
                k = random.randrange(len(used)); lon, lat, nm = used[k]
                d = random.choice([0.0, 0.0003, 0.0005, 0.002])
                a[1], a[2], a[7] = h(lon + random.uniform(-d, d)), h(lat + random.uniform(-d, d)), hx(nm)
            a[0] = 'C'; ops.extend(a); ids += 1
        elif r < 0.81:
            lon, lat = pt(c); ops += ['T', h(lon), h(lat), h(random.uniform(0, 2000))]
        elif r < 0.86: ops += ['E', str(random.randint(1, ids + 1))]
        elif r < 0.91:
            a = wp(c, grid); a[0] = 'X'; ops += ['X', str(random.randint(1, ids + 1))] + a[1:]
        elif r < 0.94: ops.append('D')
        elif r < 0.955: ops.append('Z'); 
        else: ops.append('W')
    ops.append('W')
    return 'W ' + ' '.join(ops)
def trace_line():
    max_size = random.choice([4, 5, 6, 8, 12, 20, 40, 64, 100])
    no_thin = random.choice([0, 0, 10]) if max_size >= 40 else 0
    max_time = random.choice([4294967295, 4294967295, 120, 600, 5000])
    ops = []
    t = random.randint(100, 2000)
    lon = random.uniform(-170, 170); lat = random.uniform(-70, 70)
    alt = random.uniform(0, 3000)
    ops_n = random.randint(20, 300)
    for _ in range(ops_n):
        r = random.random()
        if r < 0.80:
            d = random.choice([2, 2, 3, 5, 10, 30, 1, 0, 4, 7, -1, -5, -15, -200])
            t = max(100, t + d)
            lon += random.uniform(-0.01, 0.01); lat += random.uniform(-0.01, 0.01)
            lon = (lon + 180.0) % 360.0 - 180.0; lat = max(-85.0, min(85.0, lat))
            alt = max(-100.0, alt + random.uniform(-50, 50))
            ops += ['P', str(t), h(lon), h(lat), h(alt), h(random.uniform(-5, 5)), str(random.randint(0, 255))]
        elif r < 0.84: ops += ['EE', h(max(0.0, t - random.uniform(0, 300)))]
        elif r < 0.88: ops += ['EL', h(max(0.0, t - random.uniform(0, 100)))]
        elif r < 0.89: ops.append('C')
        elif r < 0.91: ops.append('GP')
        elif r < 0.94: ops.append('GQ')
        elif r < 0.96: ops.append('SY')
        elif r < 0.98: ops += ['GR', str(max(0, t - random.randint(0, 600))), h(lon), h(lat), h(random.choice([0.0, 10.0, 100.0, 1000.0, 5000.0, 50000.0]))]
        elif r < 0.99: ops += ['PR', h(random.choice([0.0, 100.0, 5000.0, 50000.0]))]
        else: ops.append('FB')
    ops += ['GP']
    return 'Q %d %d %d ' % (no_thin, max_time, max_size) + ' '.join(ops)
def u_line():
    # W4B2: Abbruch-/Ziel-/Ausweichaufgabe ueber echte Waypoints (Modus U), auch Gleichstaende
    c = random.choice([(8.5, 50.0, 0.3), (8.5, 50.0, 1.0), (8.5, 50.0, 0.05), (-70.0, 40.0, 0.5), (10.0, 85.0, 1.0), (179.8, 0.0, 0.3), (11.0, 48.0, 0.01), (8.5, 50.0, 0.0)])
    grid = []
    USED.clear()
    n = random.choice([0, 1, 2, 3, 5, 8, 12, 20, 40])
    ws = []
    for _ in range(n):
        a = wp(c, grid)
        if random.random() < 0.35:   # fast landbar machen
            a[5] = str(random.choice([1, 2, 2, 1]))
        if random.random() < 0.15 and USED:   # Duplikat-Position, gleicher Name
            k = random.randrange(len(USED)); lon, lat, nm = USED[k]
            a[1], a[2], a[7] = h(lon), h(lat), hx(nm)
        ws += a[1:]
    ops = ['U', h(random.choice([0.0, 0.5, 1.0, 2.0, random.uniform(0, 4)])), h(random.choice([1.0, 1.0, 0.9, 0.8])),
           h(random.choice([0.0, 0.0, 50.0, 150.0])), str(n)] + ws
    ops.append(str(random.randint(0, n + 1)) if random.random() < 0.7 else '0')
    t = float(random.randint(100, 2000))
    lon, lat = pt(c)
    alt = random.choice([300.0, 1000.0, 2500.0, random.uniform(0, 4000)])
    def state():
        nonlocal t, lon, lat, alt
        t += random.choice([1.0, 1.0, 5.0, 0.0, 30.0])
        r = random.random()
        if r < 0.15 and USED:
            # knapp neben einem Wegpunkt, nie exakt darauf: Abstand 0 laesst MacCready::SolveVertical time_virtual uninitialisiert (UB als Sortierschluessel)
            k = random.randrange(len(USED)); lon, lat = USED[k][0] + random.choice([-1, 1]) * random.choice([0.0002, 0.001]), USED[k][1] + random.choice([-1, 1]) * random.choice([0.0002, 0.001])
        else:
            lon += random.uniform(-0.05, 0.05) * (c[2] + 0.01) * 10; lat += random.uniform(-0.05, 0.05) * (c[2] + 0.01) * 10
            lon = (lon + 180.0) % 360.0 - 180.0; lat = max(-85.0, min(85.0, lat))
        alt = max(0.0, alt + random.uniform(-200, 200))
        return ['ST', h(t), h(lon), h(lat), h(alt), h(random.choice([0.0, 20.0, 30.0, 40.0, random.uniform(0, 60)])),
                h(random.uniform(0, 6.2831853)), h(random.uniform(0, 6.2831853)), h(random.choice([0.0, 3.0, 10.0])),
                str(random.choice([1, 1, 1, 0]))]
    kind = random.choice(['AA', 'LA', 'GA', 'AA', 'LA'])
    ops += state()
    if random.random() < 0.4: ops += ['AI', h(random.choice([0.0, 500.0, 1500.0, 3000.0, 1e9]))]
    ops += [kind, str(random.choice([0, 1, 1]))]
    if random.random() < 0.3: ops += ['TB', str(random.randint(0, 1))]
    for _ in range(random.randint(2, 10)):
        r = random.random()
        if r < 0.35: ops += state() + ['UP']
        elif r < 0.50: ops += state() + ['RP']
        elif r < 0.58: ops += ['AS', str(random.randint(0, 8))]
        elif r < 0.64: ops.append('AR')
        elif r < 0.72 and kind == 'GA': ops += ['GD', str(random.randint(0, n + 1))]
        elif r < 0.78 and kind == 'GA':
            lo, la = pt(c); ops += ['GT', h(lo), h(la), h(random.choice([0.0, 100.0, 1000.0, 20000.0]))]
        elif r < 0.84 and kind == 'LA':
            lo, la = pt(c); ops += ['LD', h(lo), h(la)]
        elif r < 0.90: ops += ['AI', h(random.choice([0.0, 500.0, 1500.0, 3000.0, 1e9]))]
        else: ops += state() + ['UP', 'RP']
    ops += state() + ['UP', 'RP']
    return ' '.join(ops)
for i in range(N):
    print(trace_line() if i % 2 else line())
for i in range(N):
    print(u_line())

# cova: Abdeckung (Waypoint-Praedikate, Runway, TracePoint) mit eigenem Zufallsstrom
rnd2 = random.Random(777)
def cova_line():
    r = rnd2
    ops = []
    n = r.randint(1, 6)
    for _ in range(n):
        a = wp((8.5, 50.0, 0.5), [])
        ops.extend(a)
    if r.random() < 0.6: ops.append('O')
    for _ in range(r.randint(2, 8)):
        k = r.random()
        if k < 0.35:
            ops += ['PW', str(r.randint(0, n + 1)), str(r.randint(0, n + 1)), str(r.randint(-300, 300)), str(r.randint(-300, 300))]
        elif k < 0.70:
            m = r.randint(1, 10)
            ops += ['RW', str(m)]
            for _ in range(m):
                o = r.choice([0, 1, 2, 2, 3, 3, 4, 4])
                if o == 2: arg = h(r.choice([0.0, 359.6, 360.0, -30.0, 725.5, r.uniform(-400, 800), 4.4, 5.0, 94.9, 95.0]))
                elif o == 3: arg = str(r.choice([0, 4, 5, 94, 95, 355, 359, r.randint(0, 359)]))
                elif o == 4: arg = str(r.choice([0, 1, 800, 65535, r.randint(0, 4000)]))
                else: arg = '0'
                ops += [str(o), arg]
        else:
            ops += ['TP', h(r.choice([0.0, 0.5, 1.0, 100.25, r.uniform(0, 80000)])), h(r.uniform(-1.4, 1.4)), h(r.uniform(-3.1, 3.1)),
                    h(r.choice([0.0, 123.4, 3000.0, r.uniform(-50, 5000)])), h(r.choice([0.0, 100.0, 1000.0, 0.01, r.uniform(0, 600)])),
                    h(r.choice([0.0, 2.5, -3.2, r.uniform(-9, 9)])), h(r.choice([0.0, 1.0, 5.0, 3600.0, r.uniform(0, 100)]))]
    return 'W ' + ' '.join(ops)
TXT = ['', '122.5', '-0', '-0.0004', '+122.5', '.5', '122.', '-', '+', '1.2.3', '122.5e', '1.5e2', '1.5E+2', '1e', '4000.5', '0x1A', '0x1.8p1',
       '122.5MHz', '122500kHz', '122.5 kHz', '  122.5', '122.5mhz', '118.000KHZ', 'abc', '12345678901234567890', '0.0004', '0.0005', '136.9995',
       '123,45', '123.450abc', '\t118.1', '.', '+.5', '-.0001', '5.', '007.250']
def cova_y_line():
    ops = []
    for _ in range(rnd2.randint(2, 6)):
        t = rnd2.choice(TXT)
        if rnd2.random() < 0.5:
            ops += ['YP', hx(t)]
        else:
            ops += ['Y', '118000', '0', h(118.0), hx(t)]
    return 'W ' + ' '.join(ops)
for i in range(max(400, N // 4)):
    print(cova_line())
for i in range(300):
    print(cova_y_line())

def cova_trace_line():
    r = rnd2
    max_size = r.choice([6, 8, 12, 20, 40, 64])
    no_thin = r.choice([0, 0, 3]) if max_size >= 40 else 0  # Original: Schutzfenster ohne entfernbare Punkte = UB (Endlosschleife)
    max_time = r.choice([4294967295, 4294967295, 600])
    ops = []
    t = r.randint(100, 2000)
    lon = r.uniform(-170, 170); lat = r.uniform(-70, 70)
    alt = r.uniform(0, 3000)
    for _ in range(r.randint(10, 120)):
        k = r.random()
        if k < 0.62:
            t = max(100, t + r.choice([2, 3, 5, 10, 30, 4, 7]))
            lon += r.uniform(-0.01, 0.01); lat += r.uniform(-0.01, 0.01)
            lon = (lon + 180.0) % 360.0 - 180.0; lat = max(-85.0, min(85.0, lat))
            alt = max(-100.0, alt + r.uniform(-50, 50))
            ops += ['P', str(t), h(lon), h(lat), h(alt), h(r.uniform(-5, 5)), str(r.randint(0, 255))]
        elif k < 0.68: ops += ['RT', str(r.choice([0, 1, 10, 60, 100000, t, t // 2]))]
        elif k < 0.76: ops += ['ED', str(r.choice([2, 3, 4, 5, 8, 12])), str(r.choice([0, 0, 5, 30, 100, 100000]))]
        elif k < 0.82: ops += ['ES', str(max(0, r.choice([0, 1, t - 5, t - 50, t - 400, t + 5, r.randint(100, t + 10)])))]
        elif k < 0.88: ops += ['EM', str(max(0, r.choice([0, t - 5, t - 20, r.randint(1, t + 10)])))]
        elif k < 0.94: ops += ['GG', str(r.choice([0, 5, 30, 200, 100000]))]
        elif k < 0.97: ops.append('C')
        else: ops.append('SB' if t % 2 else 'GQ')
    ops += ['GG', '0', 'GG', '30']
    return 'Q %d %d %d %s' % (no_thin, max_time, max_size, ' '.join(ops))
for i in range(500):
    print(cova_trace_line())

# --- cova: QuadTree (Modus K) und RadixTree (Modus X) direkt ---
rk = random.Random(31337)
def cova_quad_line():
    r = rk
    span = r.choice([5, 40, 1000, 100000])
    ids = []
    nid = [0]
    def pt():
        return r.randint(-span, span), r.randint(-span, span)
    def newid():
        nid[0] += 1; ids.append(nid[0]); return nid[0]
    ops = []
    for _ in range(r.randint(0, 6)):
        x, y = pt(); ops += ['q', str(x), str(y), str(newid())]
    for _ in range(r.randint(1, 140)):
        k = r.random()
        if k < 0.30:
            x, y = pt(); ops += [r.choice(['a', 'a', 'n', 'd', 's', 'q']), str(x), str(y), str(newid())]
        elif k < 0.36: ops += ['O']
        elif k < 0.40: ops += [r.choice(['F', 'S', 'b'])]
        elif k < 0.43:
            ops += ['B', str(-span), str(-span), str(span), str(span)] if r.random() < 0.7 else ['B'] + [str(r.randint(-span, span)) for _ in range(4)]
        elif k < 0.47: ops += ['E', str(r.choice([2, 3, 5, 7])), str(r.randint(0, 2))]
        elif k < 0.54 and ids: ops += ['X', str(r.choice(ids))]
        elif k < 0.60 and ids: ops += ['P', str(r.choice(ids))]
        elif k < 0.67 and ids:
            x, y = pt(); ops += ['R', str(r.choice(ids)), str(x), str(y), str(r.choice(ids + [newid()]))]
        elif k < 0.76:
            x, y = pt(); ops += ['N', str(x), str(y), str(r.choice([0, 1, span // 10, span, 4 * span, 3000000000 % 2**31]))]
        elif k < 0.82:
            x, y = pt(); ops += ['M', str(x), str(y), str(r.choice([span // 5, span, 2 * span])), str(r.choice([2, 3])), str(r.randint(0, 1))]
        elif k < 0.90:
            x, y = pt(); ops += ['V', str(x), str(y), str(r.choice([0, span // 10, span // 2, span, 3 * span]))]
        elif k < 0.93:
            x, y = pt(); ops += ['I', str(x), str(y), '0']
        elif k < 0.95: ops += [r.choice(['C', 'c'])]
        else:
            x, y = pt(); ops += ['a', str(x), str(y), str(newid())]
    return 'K ' + ' '.join(ops)
def cova_radix_line():
    r = rk
    alpha = r.choice(['ab', 'abc', 'abcdef'])
    pool = []
    def newkey():
        n = r.choice([0, 1, 2, 3, 5, 7, 8, 9, 14, 20])
        if pool and r.random() < 0.5:
            b = r.choice(pool); k = b[:r.randint(0, len(b))] + ''.join(r.choice(alpha) for _ in range(r.randint(0, 4)))
        else:
            k = ''.join(r.choice(alpha) for _ in range(n))
        pool.append(k); return k
    def K():
        k = r.choice(pool) if pool and r.random() < 0.6 else newkey()
        return k if k else '-'
    ops = []
    for _ in range(r.randint(1, 120)):
        k = r.random()
        if k < 0.40: ops += ['a', K(), str(r.randint(0, 40))]
        elif k < 0.46: ops += ['r', K()]
        elif k < 0.54: ops += ['v', K(), str(r.randint(0, 40))]
        elif k < 0.62: ops += ['g', K()]
        elif k < 0.70: ops += ['i', K(), str(r.choice([2, 3, 5]))]
        elif k < 0.80: ops += ['s', K(), str(r.choice([1, 2, 3, 8, 30]))]
        elif k < 0.84: ops += ['A']
        elif k < 0.88: ops += ['P']
        elif k < 0.97: ops += ['F', K()]
        else: ops += ['C']
    return 'X ' + ' '.join(ops)
for i in range(400): print(cova_quad_line())
for i in range(400): print(cova_radix_line())

# --- cova: strtod-Sonderformen, lange Namen, Waypoints-Reste (eigener Zufallsstrom) ---
rw3 = random.Random(2468)
TXT2 = ['inf', '-inf', '+INF', 'infinity', '-Infinity', 'INFINITYx', 'infx', 'nan', '-nan', 'NaN', 'nan(abc)', 'nan(', '  nan',
        '0x', '0X', '-0x', '0xg', '0x.', '0x.p1', '0x1p', '0x1p+', '0x1p-2', '0x1p+3', '0x1P-1', '0x1.8p-1', '0x.8', '0x1.', '0xA.8p0', '0x1.4p5',
        '0x7fffffffffffffffff', '0x1fffffffffffffffffff', '0x1fffffffffffffffff.8', '0x123456789abcdef01', '0x1p-1074', '0x1p99999999999', '0x1p-99999999999',
        '0x1p2x', '0x1.1.1', '-0x1p-3', '+0x2p1', '0xfp-2', '0x0.0001p4']
def cova_y2_line():
    ops = []
    for _ in range(rw3.randint(2, 6)):
        t = rw3.choice(TXT2)
        if rw3.random() < 0.5:
            ops += ['YP', hx(t)]
        else:
            ops += ['Y', '118000', '0', h(118.0), hx(t)]
    return 'W ' + ' '.join(ops)
def cova_w2_line():
    r = rw3
    c = (8.5, 50.0, r.choice([0.2, 2.0, 5.0]))
    grid = []
    ops = []
    n = r.randint(1, 12)
    for _ in range(n):
        ops.extend(wp(c, grid))
    ops.append('O')
    names = [hx('X' * r.choice([4095, 4096, 4097, 5000])), hx('A' * 4094), hx('')]
    for _ in range(r.randint(3, 12)):
        k = r.random()
        if k < 0.20: ops += ['N', r.choice(names)]
        elif k < 0.32: ops += ['V', r.choice(names)]
        elif k < 0.44: ops += ['S', r.choice(names), str(r.randint(1, 30))]
        elif k < 0.62:
            a = wp(c, grid); a[0] = 'X'
            ops += ['X', str(r.randint(1, n + 1))] + a[1:]
        elif k < 0.80:
            lon, lat = pt(c); ops += ['K', h(lon), h(lat), h(r.choice([0.0, 1.0, 50.0, 10000.0]))]
        elif k < 0.92:
            lon, lat = pt(c); ops += ['J', h(lon), h(lat)]
        else:
            ops += ['W']
    return 'W ' + ' '.join(ops)
for i in range(400): print(cova_y2_line())
for i in range(400): print(cova_w2_line())
# ---- cova (Teil 3): Default-Konstruktor, Leerraeumen gesplitteter QuadTrees, LookupLocation mit Versatz, Radix-H
rk3 = random.Random(60221)
def cova_trace_def_line():
    r = rk3
    ops = []; t = r.randint(100, 2000)
    lon = r.uniform(-170, 170); lat = r.uniform(-70, 70); alt = r.uniform(0, 3000)
    for _ in range(r.randint(5, 80)):
        k = r.random()
        if k < 0.85:
            t += r.choice([1, 2, 5, 30]); lon += r.uniform(-0.01, 0.01); lat += r.uniform(-0.01, 0.01)
            lon = (lon + 180.0) % 360.0 - 180.0; lat = max(-85.0, min(85.0, lat)); alt = max(-100.0, alt + r.uniform(-50, 50))
            ops += ['P', str(t), h(lon), h(lat), h(alt), h(r.uniform(-5, 5)), str(r.randint(0, 255))]
        elif k < 0.93: ops.append('GP')
        else: ops.append('SB')
    ops += ['GP', 'SB']
    return 'Q 0 4294967295 1000 ' + ' '.join(ops)
def cova_quad_empty_line():
    r = rk3
    span = r.choice([40, 1000, 100000])
    ops = []; ids = []
    for i in range(1, r.randint(20, 90)):
        ops += ['a', str(r.randint(-span, span)), str(r.randint(-span, span)), str(i)]; ids.append(i)
    if r.random() < 0.5: ops.append('O')
    if r.random() < 0.5: ops += ['E', '1', '0']
    else:
        for i in ids: ops += ['X', str(i)]
    ops += ['O', 'F', 'a', '1', '1', '9999']
    return 'K ' + ' '.join(ops)
def cova_lookup_off_line():
    r = rk3
    c = (8.5, 50.0, 0.5)
    grid = []; ops = []
    n = r.randint(1, 6)
    for _ in range(n): ops.extend(wp(c, grid))
    ops.append('O')
    for (lon, lat) in grid:
        d = r.choice([1e-7, -1e-7, 3e-6, 0.0])
        ops += ['K', h(lon + d), h(lat), h(0.0), 'K', h(lon), h(lat + d), h(r.choice([0.0, 0.5]))]
    return 'W ' + ' '.join(ops)
for i in range(300): print(cova_trace_def_line())
for i in range(300): print(cova_quad_empty_line())
for i in range(300): print(cova_lookup_off_line())
def cova_adapter_line():
    r = rk3
    c = (8.5, 50.0, 1.0)
    grid = []; ops = []; lst = []
    for _ in range(r.randint(1, 6)):
        a = wp(c, grid); lst.append(a); ops.extend(a)
    if r.random() < 0.7: ops.append('O')
    for _ in range(r.randint(1, 5)):
        b = list(r.choice(lst))
        k = r.random()
        if k < 0.35: pass                                   # gleicher Name + Ort -> gefunden
        elif k < 0.55: b[1] = h(struct.unpack('>d', bytes.fromhex(b[1]))[0] + 0.01)  # gleicher Name, ca. 700 m entfernt -> angehaengt
        elif k < 0.75:
            b[7] = hx('N%d' % r.randint(0, 10**6))           # neuer Name
        else:
            lon, lat = pt(c); b[1] = h(lon); b[2] = h(lat); b[7] = hx('Z%d' % r.randint(0, 10**6))
        b[5] = str(r.randint(0, 19)); b[6] = str(r.randint(0, 5)); b[9] = str(r.choice([0, 1, 31]))
        ops += ['ZA'] + b[1:]
    return 'W ' + ' '.join(ops)
for i in range(300): print(cova_adapter_line())
def cova_quad_near_line():
    r = rk3
    span = r.choice([10, 40, 300])
    pts = {}; ops = []
    for i in range(1, r.randint(6, 40)):
        x = r.randint(-span, span); y = r.randint(-span, span); pts[i] = (x, y)
        ops += ['a', str(x), str(y), str(i)]
    if r.random() < 0.6: ops.append('O')
    for _ in range(r.randint(2, 8)):
        k = r.random()
        if k < 0.4:
            ops += [r.choice('MN'), str(r.randint(-span, span)), str(r.randint(-span, span)), str(r.choice([50, 1000, 100000]))]
            if ops[-4] == 'M': ops += ['1', '0']
        elif k < 0.8:
            i = r.choice(list(pts)); ops += ['R', str(i), str(pts[i][0]), str(pts[i][1]), str(i)]
        else:
            ops += ['M', str(r.randint(-span, span)), str(r.randint(-span, span)), '100000', '2', str(r.randint(0, 1))]
    return 'K ' + ' '.join(ops)
NUMTXT = ['1' * 25, '1' * 25 + '.5', '18446744073709551616', '18446744073709551616.5', '1.' + '9' * 25, '118.x', '118.-5', '1.', '.x', '118.5.5', '+.', '-', '+']
def cova_num_line():
    r = rk3
    ops = []
    for _ in range(r.randint(2, 6)):
        ops += ['Y', '118000', '0', h(118.0), hx(r.choice(NUMTXT))]
    return 'W ' + ' '.join(ops)
for i in range(300): print(cova_quad_near_line())
for i in range(300): print(cova_num_line())
