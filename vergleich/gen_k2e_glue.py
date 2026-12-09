#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-2.0-or-later
# Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
# Erzeuger für drv_k2e_glue: LoadWaypoints (Profil + Dateien + Karte), SetHome/SaveHome, SaveWaypoints/SaveWaypoint,
# OpenConfiguredFile/OpenMapFile/OpenInMapFile.
import math, random, struct, sys
from k2e_zip import *

N = int(sys.argv[1]) if len(sys.argv) > 1 else 2000
rnd = random.Random(20261206)
RAD100 = 100.0 / 6371000.0


def hx(b):
    if isinstance(b, str):
        b = b.encode('utf-8')
    return 'x' + b.hex()


def fb(d):
    return struct.pack('>d', d).hex()


def maybe(p):
    return rnd.random() < p


NAMES = ['Alpha', 'Brno', 'Cham', 'Dorf', 'Eiger', 'Foehn', 'Gipfel', 'Hohe', 'Zürich', 'Na"me', 'A, B', '', 'Na\r\nme', '"', 'Köln', 'x y']


SPECIAL = ['Na"me', 'Na\r\nme', 'A, B', '"', 'a\nb', 'x\ry', '""', ',']
HEAVY = [False]


BIG = [False]   # Kommentar > 32 KiB: BufferedOutputStream schreibt am Puffer vorbei (Fehler im write statt im flush)


def wp(lon=None, lat=None, flags=None):
    if lat is None:
        lat = math.radians(rnd.uniform(-85, 85))
    if lon is None:
        lon = math.radians(rnd.uniform(-179, 179))
    if maybe(0.05):
        lat = rnd.choice([0.0, -0.0, 1.5707963267948966, -1.5707963267948966])
    elev = rnd.choice([0.0, -0.0, 123.4, 1500.9, -50.7, 0.5, rnd.uniform(-500, 5000)])
    he = rnd.randint(0, 1)
    fl = rnd.randint(0, 31) if flags is None else flags
    return '%s %s %s %d %d %d %s %s %s %d %d %d %d %s %d' % (
        fb(lon), fb(lat), fb(elev), he, rnd.randint(0, 19), rnd.randint(0, 5), hx(rnd.choice(SPECIAL) + rnd.choice(NAMES) if HEAVY[0] and maybe(0.7) else rnd.choice(NAMES)), hx(rnd.choice(['', 'sh', 'sh"o'])),
        hx('k' * 40000 if BIG[0] else rnd.choice(SPECIAL + ['', 'Kommentar']) if HEAVY[0] and maybe(0.7) else rnd.choice(['', 'Kommentar', 'a"b', 'x\ny', 'q\r\nw'])), fl, rnd.choice([-1, -1, 0, 90, 359]), rnd.choice([-1, -1, 0, 800, 12345]),
        rnd.choice([-1, -1, 118000, 122800]), hx(rnd.choice(['', 'Details'])), rnd.randint(0, 99999)), lon, lat


def cup_text(n):
    lines = ['name,code,country,lat,lon,elev,style,rwdir,rwlen,freq,desc']
    for i in range(n):
        lat = rnd.uniform(40, 55)
        lon = rnd.uniform(5, 15)
        la = '%02d%06.3f%s' % (int(lat), (lat - int(lat)) * 60, 'N')
        lo = '%03d%06.3f%s' % (int(lon), (lon - int(lon)) * 60, 'E')
        lines.append('"Wp%d",%d,DE,%s,%s,%dm,%d,%d,%dm,%s,"c%d"' % (i, i, la, lo, rnd.randint(0, 3000), rnd.choice([1, 2, 3, 5]), rnd.randrange(360), rnd.randint(300, 1500), '123.500', i))
    return ('\r\n' if maybe(0.5) else '\n').join(lines).encode()


def winpilot_text(n):
    return '\n'.join('%d,%d:%02d:%02d%s,%d:%02d:%02d%s,%dM,AT,Wp%d' % (i + 1, rnd.randint(40, 54), rnd.randrange(60), rnd.randrange(60), 'N', rnd.randint(5, 14), rnd.randrange(60), rnd.randrange(60), 'E', rnd.randint(0, 3000), i) for i in range(n)).encode()


def wp_data():
    k = rnd.random()
    if k < 0.5:
        return cup_text(rnd.choice([0, 1, 3, 20, 60]))
    if k < 0.7:
        return winpilot_text(rnd.choice([0, 1, 3, 30]))
    if k < 0.8:
        return b''
    return bytes(rnd.randrange(256) for _ in range(rnd.randint(1, 200)))


def file_item(name, data=None, art=None):
    art = art or rnd.choice(['f'] * 8 + ['d', 'u'])
    if data is None:
        data = wp_data()
    return '%s:%s:%s' % (hx(name), art, hx(data) if data else 'x')


def pathval(name):
    k = rnd.random()
    if k < 0.45:
        return '@D@/' + name
    if k < 0.65:
        return '%LOCAL_PATH%\\' + name
    if k < 0.75:
        return name
    if k < 0.8:
        return ''
    if k < 0.88:
        return '@D@/nix_' + name
    if k < 0.94:
        return '@D@/' + name + '/'
    return '%LOCAL_PATH%/' + name


def map_zip():
    es = []
    if maybe(0.8):
        es.append(Entry(b'waypoints.xcw', rnd.choice([winpilot_text(rnd.randint(0, 20)), cup_text(2), b'']), method=rnd.choice([0, 8])))
    if maybe(0.8):
        es.append(Entry(b'waypoints.cup', rnd.choice([cup_text(rnd.randint(0, 20)), winpilot_text(2), b'']), method=rnd.choice([0, 8])))
    if maybe(0.5):
        es.append(Entry(b'other.txt', b'zzz'))
    rnd.shuffle(es)
    z = build_zip(es)
    if maybe(0.2):
        z, _ = mutate(z, rnd)
    if maybe(0.05):
        z = b''
    return z


def op_load():
    files = []
    prof = []
    keys = [('WPFile', 'wp1.cup'), ('AdditionalWPFile', 'wp2.cup'), ('WatchedWPFile', 'wp3.cup')]
    for k, fn in keys:
        if maybe(0.55):
            prof.append('%s:%s' % (hx(k), hx(pathval(fn))))
            if maybe(0.8):
                files.append(file_item(fn.encode()))
    if maybe(0.5):
        prof.append('%s:%s' % (hx('MapFile'), hx(pathval('map.xcm'))))
        if maybe(0.85):
            z = map_zip()
            files.append(file_item(b'map.xcm', z, rnd.choice(['f'] * 9 + ['u'])))
    if maybe(0.5):
        files.append(file_item(b'user.cup', rnd.choice([cup_text(rnd.randint(0, 6)), wp_data()]), rnd.choice(['f'] * 8 + ['d', 'u'])))
    if maybe(0.1):
        prof.append('%s:%s' % (hx('Foo'), hx('bar')))
    rnd.shuffle(prof)
    return 'load %d %s %s' % (rnd.choice([0, 0, 1, 2, 3, 4]), ','.join(files) or '-', ','.join(prof) or '-')


def op_home():
    n = rnd.choice([0, 1, 2, 3, 5, 8, 20])
    ws = [wp() for _ in range(n)]
    parts = [w[0] for w in ws]
    hw = rnd.choice([-1, -1, 0, 1, 2, n - 1, n, n + 5, 999999, -5]) if n else rnd.choice([-1, 0, 3])
    hla = rnd.randint(0, 1)
    if ws and maybe(0.7):
        b = rnd.choice(ws)
        off = rnd.choice([0.0, -0.0, 1e-9, RAD100 * 0.5, RAD100 * 0.999, RAD100, RAD100 * 1.001, RAD100 * 1.5, 1e-3])
        sx = rnd.choice([1, -1])
        hlon, hlat = b[1] + sx * off * rnd.choice([0, 1]), b[2] + (sx * off if maybe(0.5) else 0.0)
    else:
        hlon, hlat = math.radians(rnd.uniform(-179, 179)), math.radians(rnd.uniform(-85, 85))
    hea = rnd.randint(0, 1)
    hel = rnd.choice([0.0, -0.0, 100.5, rnd.uniform(0, 3000)])
    team = rnd.choice([-1, -1, 0, 1, n - 1, n, n + 3, 77777])
    reset = rnd.randint(0, 1)
    dev = rnd.randint(0, 1)
    tm = rnd.choice([0, 0, 1, 2, 3, 4])
    clon = rnd.choice([0.0, -0.0, math.radians(rnd.uniform(-179, 179))])
    clat = rnd.choice([0.0, -0.0, math.radians(rnd.uniform(-85, 85))])
    nlu = rnd.randint(0, 6)
    lu = ' '.join(str(rnd.randint(0, 9)) for _ in range(nlu))
    return 'home %d %s %d %d %s %s %d %s %d %d %d %d %s %s %d %s' % (n, ' '.join(parts), hw, hla, fb(hlon), fb(hlat), hea, fb(hel), team, reset, dev, tm, fb(clon), fb(clat), nlu, lu)


def op_save():
    n = rnd.choice([0, 1, 2, 3, 8, 40, 300])
    HEAVY[0] = True
    ws = [wp()[0] for _ in range(n)]
    HEAVY[0] = False
    state = rnd.choice([0, 0, 0, 1, 2, 3, 4, 5, 6, 10])
    ops = []
    for _ in range(rnd.randint(1, 5)):
        ops.append('s' if maybe(0.5) else 'a%d' % rnd.randint(0, max(n, 1)))
    return 'save %d %d %s %s' % (state, n, ' '.join(ws), ','.join(ops))


def op_cfg():
    files = []
    prof = []
    which = rnd.random()
    key = rnd.choice(['WPFile', 'MapFile', 'Foo', 'AirspaceFile'])
    if maybe(0.8):
        prof.append('%s:%s' % (hx(key), hx(pathval('data.bin'))))
    if maybe(0.7):
        prof.append('%s:%s' % (hx('MapFile'), hx(pathval('map.xcm'))))
    if maybe(0.8):
        files.append(file_item(b'data.bin', bytes(rnd.randrange(256) for _ in range(rnd.choice([0, 5, 4096, 4097, 9000]))), rnd.choice(['f'] * 8 + ['d', 'u'])))
    if maybe(0.8):
        files.append(file_item(b'map.xcm', map_zip(), rnd.choice(['f'] * 8 + ['d', 'u'])))
    if which < 0.35:
        what = 'c' + hx(key)
    elif which < 0.6:
        what = 'm'
    else:
        what = 'i' + hx(rnd.choice(['waypoints.cup', 'waypoints.xcw', 'other.txt', 'nix']))
    return 'cfg %s %s %s' % (','.join(files) or '-', ','.join(prof) or '-', what)


def op_poi():
    return 'poi %d %d %s %s %d %s' % (rnd.choice([-1, 0, 5, 77]), rnd.randint(0, 1), fb(math.radians(rnd.uniform(-179, 179))), fb(math.radians(rnd.uniform(-85, 85))), rnd.randint(0, 1), fb(rnd.choice([0.0, 100.5, rnd.uniform(0, 3000)])))


BIG[0] = True
for st in (0, 10):
    print('save %d 1 %s s,a0' % (st, wp()[0]))
BIG[0] = False
ops = [(op_load, 35), (op_home, 35), (op_save, 15), (op_cfg, 15), (op_poi, 3)]
tot = sum(w for _, w in ops)
for i in range(N):
    r = rnd.uniform(0, tot)
    for f, w in ops:
        r -= w
        if r <= 0:
            print(f())
            break
