#!/usr/bin/env python3
# Endvergleich mit ECHTEN Flügen: IGC-B-Sätze aus OpenSoar test/data -> Modus Z von drv_contest
# (alle 15 Wettbewerbsarten, exhaustiv und im Takt wie die App). Aufruf: flug_contest_erzeuger.py <igc>...
import struct, sys
h = lambda x: struct.pack('>d', x).hex()

def fixes(pfad):
    out, tag, letzt = [], 0, -1
    for z in open(pfad, 'rb').read().decode('latin-1').splitlines():
        if not z.startswith('B') or len(z) < 35 or z[24] != 'A':
            continue
        t = int(z[1:3]) * 3600 + int(z[3:5]) * 60 + int(z[5:7]) + tag
        if t < letzt - 43200: tag += 86400; t += 86400   # Mitternacht
        if t <= letzt: continue                          # nur streng steigende Zeit
        lat = int(z[7:9]) + int(z[9:14]) / 60000.0; lat = -lat if z[14] == 'S' else lat
        lon = int(z[15:18]) + int(z[18:23]) / 60000.0; lon = -lon if z[23] == 'W' else lon
        alt = float(int(z[30:35]) if z[30:35].strip('0-') else int(z[25:30]))
        va = 0.0 if not out else (alt - out[-1][3]) / (t - out[-1][0])
        out.append((t, lon, lat, alt, va, 0)); letzt = t
    return out

for pfad in sys.argv[1:]:
    fl = fixes(pfad)
    for c in range(15):
        for pt in (0, 1):
            ops = ['Z', str(c), str(pt), '100', '0']
            for p in fl: ops += ['P', str(p[0]), h(p[1]), h(p[2]), h(p[3]), h(p[4]), str(p[5])]
            print(' '.join(ops + ['X']))
            ops = ['Z', str(c), str(pt), '100', '1']
            for i, p in enumerate(fl):
                ops += ['P', str(p[0]), h(p[1]), h(p[2]), h(p[3]), h(p[4]), str(p[5])]
                if i % 60 == 59: ops += ['U']
            print(' '.join(ops + ['U', 'U', 'X']))
