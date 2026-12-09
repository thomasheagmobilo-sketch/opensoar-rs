#!/usr/bin/env python3
# Eingaben fuer drv_k27c_map: erst feste Grenzfaelle, dann Zufall mit festem Startwert.
# Zeile: ereignis misc auto circlezoom showmap hasmap active mappan valid list circling panning ox oy scale mapscale vmin dist
import random
import sys

ZOOM = ['auto toggle', 'auto on', 'auto off', 'auto show', 'slowout', 'slowin', 'out', 'in', '-', '+', '--', '++',
        'circlezoom toggle', 'circlezoom on', 'circlezoom off', 'circlezoom show']
PAN = ['toggle', 'on', 'off', 'up', 'down', 'left', 'right']
FALSCH = ['', ' ', 'x', 'Toggle', 'ON', 'Off', 'Auto on', 'AUTO TOGGLE', 'CircleZoom on', 'In', 'OUT', 'Up', 'on ', ' on',
          'auto', 'show', '+++', '---', '+ ', '- ', '.', '-.', '+.e1', 'e5', '--5', '+-1', 'in 5']
ZAHL = ['0', '-0', '1', '-1', '+1', '1.5', '-2.5', '.5', '5.', '  7', '\t8', '12abc', '3,5', '1e', '1e+', '2e3x',
        '1e400', '-1e400', '1e-400', '4.9e-324', '0x1A', '0x', '0X1.8p1', '010', 'inf', '-inf', 'INFINITY', 'infx',
        'nan', 'NaN', 'nan(1)', '9.999999999999999', '10', '10.000000000000002', '159999.99999999997', '160000',
        '160000.00000000003', '12', '0.0000001', '100 km']


def zeile(ev, misc, auto=1, cz=0, show=1, has=1, active=1, mappan=1, valid=1, lst=0, circ=0, pan=0, ox=320, oy=240,
          scale=1, mapscale=1000.0, vmin=25.0, dist=1.0):
    print(ev, misc.encode().hex() or '-', auto, cz, show, has, active, mappan, valid, lst, circ, pan, ox, oy, scale,
          repr(float(mapscale)), repr(float(vmin)), repr(float(dist)))


def fest():
    n = 0

    def z(*a, **k):
        nonlocal n
        n += 1
        zeile(*a, **k)
    for m in ZOOM + FALSCH + ZAHL:
        z('eventZoom', m)
    for m in PAN + FALSCH:
        z('eventPan', m)
    # Zoom-Minimum/-Maximum und kleinste Schritte, ohne und mit Kreisen
    for ms in [0, -0.0, 9.999999999999998, 10, 10.000000000000002, 14.142135623730951, 20, 299.99999999999994, 300,
               300.00000000000006, 113137.0849898476, 160000, 160000.00000000003, 226274.16997969522, 320000, -1000,
               1e308, 5e-324, float('inf'), float('-inf'), float('nan')]:
        for m in ['+', '-', '++', '--']:
            for circ in (0, 1):
                z('eventZoom', m, mapscale=ms, circ=circ)
        z('eventZoom', '+', mapscale=ms, lst=1)
        z('eventZoom', '--', mapscale=ms, lst=1)
    # vmin um die Schwelle 100 m, sehr gross (min > max), negativ, nan
    for v in [0, -25, 0.8333333333333333, 0.8333333333333334, 0.8333333333333335, 13333.333333333334, 20000,
              float('inf'), float('nan')]:
        for val in ['0', '10', '12', '160000', '200000']:
            z('eventZoom', val, vmin=v)
            z('eventZoom', val, vmin=v, circ=1)
    # Abschalten des Auto-Zooms: alle Kombinationen
    for k in range(64):
        a, c, ci, p, s, h = ((k >> i) & 1 for i in range(6))
        z('eventZoom', '50', auto=a, cz=c, circ=ci, pan=p, show=s, has=h)
        z('eventZoom', 'auto toggle', auto=a, cz=c, circ=ci, pan=p, show=s, has=h)
        for m in ['auto on', 'auto off', 'auto show', 'circlezoom show', 'circlezoom toggle']:
            z('eventZoom', m, auto=a, cz=c, has=h)
    # Karte fehlt / Projektion ungueltig / Schwenken
    for k in range(32):
        s, ac, mp, va, h = ((k >> i) & 1 for i in range(5))
        for m in ['+', '--', '5']:
            z('eventZoom', m, show=s, valid=va, has=h)
        for m in ['up', 'down', 'left', 'right']:
            z('eventPan', m, active=ac, mappan=mp, valid=va)
    for ox, oy, sc in [(0, 0, 0), (0, 0, 1), (-5, 7, 2), (100000, -100000, 3), (39, -39, 1)]:
        for m in ['up', 'down', 'left', 'right']:
            z('eventPan', m, ox=ox, oy=oy, scale=sc)
    return n


def main():
    total = int(sys.argv[1]) if len(sys.argv) > 1 else 2000
    n = fest()  # immer vollstaendig, auch bei kleiner Anzahl
    r = random.Random(0x27C)
    b = lambda p=0.5: int(r.random() < p)
    fl = lambda grenz, a, z: r.choice(grenz) if r.random() < 0.4 else r.uniform(a, z)
    for _ in range(max(total - n, 0)):
        if r.random() < 0.75:
            ev = 'eventZoom'
            w = r.random()
            if w < 0.55:
                m = r.choice(ZOOM)
            elif w < 0.65:
                m = r.choice(FALSCH)
            elif w < 0.75:
                m = r.choice(ZAHL)
            elif w < 0.93:
                m = repr(r.choice([-1, 1, 1, 1]) * 10 ** r.uniform(-2, 7))
            else:
                m = ''.join(r.choice('0123456789.+-eExXinfa ') for _ in range(r.randrange(1, 7)))
        else:
            ev = 'eventPan'
            m = r.choice(PAN) if r.random() < 0.85 else r.choice(FALSCH + PAN)
        zeile(ev, m, b(), b(), b(0.9), b(0.8), b(0.85), b(0.8), b(0.9), b(0.2), b(), b(0.3),
              r.randrange(-2000, 2000), r.randrange(-2000, 2000), r.randrange(0, 6),
              fl([10.0, 300.0, 160000.0], 1, 400000), fl([0.0, 0.8333333333333334, 25.0], -5, 80),
              fl([1.0, 1000.0, 1852.0], 0.001, 2000))


main()
