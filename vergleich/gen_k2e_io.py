#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-2.0-or-later
# Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
# Erzeuger für drv_k2e_io: Zip-Archive (eigener Bitstrom-Erzeuger, Verfälschungen), Dateileser, Fortschritt, Wegpunktleser, Ausgabeströme.
import random, sys, zlib
from k2e_zip import *

N = int(sys.argv[1]) if len(sys.argv) > 1 else 2000
rnd = random.Random(20261205)


def hx(b):
    if isinstance(b, str):
        b = b.encode('utf-8')
    return 'x' + b.hex()


def maybe(p):
    return rnd.random() < p


def gbytes(n, seed):
    return bytes(((i * 131 + seed * 17 + (i >> 8)) & 255) for i in range(n))


def text_data(n):
    words = ['Alpha', 'Brno', 'Cham', 'Dorf', 'Eiger', 'Foehn', 'Gipfel', 'Hohe', 'Isen', 'Jura']
    s = ''
    while len(s) < n:
        s += rnd.choice(words) + ('\n' if maybe(0.2) else ' ')
    return s[:n].encode()


def payload():
    k = rnd.random()
    if k < 0.25:
        return b''
    if k < 0.55:
        return text_data(rnd.randint(1, 300))
    if k < 0.75:
        return bytes(rnd.randrange(256) for _ in range(rnd.randint(1, 400)))
    if k < 0.9:
        return (text_data(rnd.randint(5, 40)) * rnd.randint(50, 800))[:rnd.choice([32767, 32768, 32769, 65535, 65536, 65537, 70000, 150000, 4095, 4096, 4097])]
    return gbytes(rnd.choice([1, 100, 4096, 4097, 8191, 8192, 40000]), rnd.randrange(50))


NAMES = ['a.txt', 'dir/b.cup', 'waypoints.cup', 'waypoints.xcw', 'x', 'A.TXT', 'dir/', 'ü.bin', 'long' * 30]


def make_entry():
    nm = rnd.choice(NAMES).encode()
    data = payload()
    k = rnd.random()
    if k < 0.15:
        return Entry(nm, data, method=0)
    if k < 0.45:
        return Entry(nm, data, method=8, raw=deflate_zlib(data, rnd.choice([0, 1, 6, 9]), rnd.choice([0, 1, 2, 3, 4]), rnd.choice([1, 8, 9])))
    if k < 0.55:
        return Entry(nm, data, method=8, raw=deflate_flush_variants(data, rnd))
    if k < 0.65:
        return Entry(nm, data, method=8, raw=stored_block(data[:65535], True, rnd.choice([0, 0, 0, 1])))
    if k < 0.75:
        raw = fixed_block_literals(data[:200], True, [rnd.choice([('len_dist', rnd.randint(3, 258), rnd.randint(1, 40)), ('rawsym', rnd.randrange(286, 288)),
                                                                   ('rawdist', rnd.randrange(30, 32)), ('bits', rnd.randrange(256), 8)])] if maybe(0.5) else [])
        return Entry(nm, data[:200], method=8, raw=raw)
    if k < 0.93:
        b, _ = dynamic_block(rnd, True, nsyms=rnd.randint(5, 60), mode=rnd.choice([None, None, 'ok', 'oversub_ll', 'incomplete_ll', 'oversub_cl', 'incomplete_cl', 'norep', 'toomany', 'noeob', 'rep_over', 'dist_over', 'dist_inc', 'single_dist', 'nodist']))
        return Entry(nm, data, method=8, raw=b, usize=rnd.choice([None, 0, 10, 1000, 100000]))
    if k < 0.985:   # k2e2: abgeschnittener Deflate-Strom (Eingabe endet mitten im Block, Kopf, Tabelle, Symbol, Wiederholung)
        if maybe(0.5):
            raw = deflate_zlib(data, rnd.choice([1, 6, 9]), rnd.choice([0, 1, 2, 3, 4]), rnd.choice([1, 8, 9]))
        else:
            raw, _ = dynamic_block(rnd, True, nsyms=rnd.randint(5, 60), mode=rnd.choice([None, 'ok', 'rep_over']))
        if maybe(0.3):
            raw = rnd.choice([b'\x00', b'\x04', b'\x05', b'\x02', b'\x03', stored_block(data[:50], False, 0), stored_block(data[:50], False, 0) + b'\x00']) + (b'' if maybe(0.5) else raw)
        cut = rnd.choice([0, 1, 1, 2, 2, 3, 4, 5, 6, 8, 10, rnd.randint(0, max(len(raw) - 1, 0))])
        cut = min(cut, len(raw))
        return Entry(nm, data, method=8, raw=raw[:cut], usize=rnd.choice([None, len(data)]))
    return Entry(nm, data, method=rnd.choice([1, 9, 12, 99, 0xFFFF]), raw=data)


def make_zip():
    es = [make_entry() for _ in range(rnd.choice([0, 1, 1, 1, 2, 3, 5, 12, 40]))]
    kw = {}
    if maybe(0.12):
        kw['zip64_trailer'] = True
        if maybe(0.5):
            kw['cd_offset_delta'] = rnd.choice([0, 1, -1, 100, 1 << 40])
            kw['count_delta'] = rnd.choice([0, 1, -1, 5])
            kw['size_delta'] = rnd.choice([0, 1, -1, 100])
    if maybe(0.15):
        kw['comment'] = bytes(rnd.randrange(256) for _ in range(rnd.choice([1, 20, 21, 22, 100, 2000, 2046, 2047, 2048, 2049, 5000])))
    if maybe(0.05):
        kw['prefix'] = bytes(rnd.randrange(256) for _ in range(rnd.randint(1, 100)))
    if maybe(0.04):
        kw['eocd_comment_len'] = rnd.choice([0, 1, 65535])
    z = build_zip(es, **kw)
    if maybe(0.35):
        z, _ = mutate(z, rnd)
    return z, es


def zspec(z):
    if len(z) > 6000 and len(set(z[:3000])) < 4 and False:
        return hx(z)
    return hx(z)


def chunk_spec():
    k = rnd.random()
    if k < 0.2:
        return '-'
    pool = [1, 2, 3, 7, 16, 100, 511, 512, 513, 1000, 4095, 4096, 4097, 8191, 8192, 8193, 16384, 32767, 32768, 32769, 65535, 65536, 70000, 100000, 0]
    return 'c' + ','.join(str(rnd.choice(pool)) for _ in range(rnd.randint(1, 6)))


def op_zip():
    z, es = make_zip()
    names = [e.name for e in es] + [b'nix', b'', b'A.txt']
    nm = rnd.choice(names)
    var = rnd.choice([0, 0, 0, 0, 1, 2, 3, 4, 5])
    return 'zip %s %d %s %s' % (zspec(z), var, hx(nm), chunk_spec())


def file_data():
    k = rnd.random()
    if k < 0.2:
        return 'x'
    if k < 0.55:
        return 'g%d:%d' % (rnd.choice([0, 1, 5, 100, 1000, 4095, 4096, 4097, 8191, 8192, 8193, 16383, 16384, 16385, 32767, 32768, 32769, 65536, 100000]), rnd.randrange(30))
    return hx(bytes(rnd.randrange(256) for _ in range(rnd.randint(1, 300))))


def op_fr():
    return 'fr %d %s %s' % (rnd.choice([0, 0, 0, 0, 1, 2, 3]), file_data(), chunk_spec())


def total_spec():
    return rnd.choice(['s', 's', 's', 'h', 'd', 'a', 'b', 't0', 't1', 't1023', 't1024', 't1025', 't7', 't100000', 't4294967296', 't18446744073709551615'])


def op_pr():
    return 'pr %s %s %s' % (total_spec(), file_data(), chunk_spec())


def op_prz():
    z, es = make_zip()
    nm = rnd.choice([e.name for e in es] + [b'nix']) if es else b'nix'
    return 'prz %s %s %s %s' % (total_spec(), zspec(z), hx(nm), chunk_spec())


def cup_text(n, big=False):
    lines = ['name,code,country,lat,lon,elev,style,rwdir,rwlen,freq,desc']
    for i in range(n):
        lat = rnd.uniform(40, 55)
        lon = rnd.uniform(5, 15)
        la = '%02d%06.3f%s' % (int(lat), (lat - int(lat)) * 60, 'N')
        lo = '%03d%06.3f%s' % (int(lon), (lon - int(lon)) * 60, 'E')
        lines.append('"Wp%d",%d,DE,%s,%s,%dm,%d,%d,%dm,%s,"c%d"' % (i, i, la, lo, rnd.randint(0, 3000), rnd.choice([1, 2, 3, 5]), rnd.randrange(360), rnd.randint(300, 1500), '123.500', i))
    if maybe(0.3):
        lines.append('-----Related Tasks-----')
        lines.append('"Task",...')
    return '\r\n'.join(lines).encode() if maybe(0.5) else '\n'.join(lines).encode()


def winpilot_text(n):
    lines = []
    for i in range(n):
        lines.append('%d,%d:%02d:%02d%s,%d:%02d:%02d%s,%dM,AT,Wp%d' % (i + 1, rnd.randint(40, 54), rnd.randrange(60), rnd.randrange(60), 'N', rnd.randint(5, 14), rnd.randrange(60), rnd.randrange(60), 'E', rnd.randint(0, 3000), i))
    return '\n'.join(lines).encode()


import k2e_fehlerproben
PROBEN = k2e_fehlerproben.proben()


def wp_data():
    k = rnd.random()
    if k < 0.45:
        return cup_text(rnd.choice([0, 1, 3, 20, 200, 1500, 4000]))
    if k < 0.65:
        return winpilot_text(rnd.choice([0, 1, 3, 30, 3000]))
    if k < 0.75:
        return b''
    return bytes(rnd.randrange(256) for _ in range(rnd.randint(1, 400)))


def op_rwf():
    kind = rnd.choice(['p', 'f', 'z', 'z', 'f'])
    ty = rnd.choice([0, 1, 2, 2, 2, 3, 4, 5, 6])
    origin = rnd.randrange(6)
    tm = rnd.choice([0, 0, 1, 2, 3, 4])
    d = wp_data()
    if kind == 'z':
        nm = rnd.choice([b'waypoints.cup', b'a.txt', b'nix'])
        e = rnd.choice([b'.cup', b'.xcw'])
        if maybe(0.12):
            ty, _, pbody = rnd.choice(PROBEN)
            nm = b'waypoints.cup'
            es = [Entry(b'waypoints.cup', pbody, method=rnd.choice([0, 8]))]
        elif maybe(0.85):
            es = [Entry(b'waypoints.cup', d, method=rnd.choice([0, 8])), Entry(b'a.txt', b'zzz')]
        else:
            es = []
        z = build_zip(es)
        if maybe(0.15):
            z, _ = mutate(z, rnd)
        return 'rwf z %d %d %d %s %s %s' % (ty, origin, tm, hx(e), hx(z), hx(nm))
    e = rnd.choice([b'.cup', b'.CUP', b'.xcw', b'.dat', b'.wpt', b'.txt', b'', b'.wpz'])
    if maybe(0.12):   # Fehlerproben je Format (Hochbytes im Namen/Kommentar), typisch oder nach Endung erkannt
        pty, pext, pbody = rnd.choice(PROBEN)
        return 'rwf %s %d %d %d %s %s' % (kind, pty, origin, tm, hx(pext), hx(pbody))
    if maybe(0.04):
        kind, e = rnd.choice(['d', 'c']), rnd.choice([b'.wpt', b'.cup', b'.WPT'])   # Verzeichnis statt Datei
    dd = hx(d) if d else 'x'
    return 'rwf %s %d %d %d %s %s' % (kind, ty, origin, tm, hx(e), dd)


def op_fo():
    state = rnd.choice([0, 0, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 10, 10])
    mode = rnd.choice([0, 0, 1])
    ops = []
    for _ in range(rnd.randint(1, 8)):
        k = rnd.random()
        sz = rnd.choice([0, 1, 5, 100, 4096, 32767, 32768, 32769, 40000, 70000])
        if k < 0.6:
            ops.append('w:g%d:%d' % (sz, rnd.randrange(9)))
        elif k < 0.75:
            ops.append('W:g%d:%d' % (min(sz, 40000), rnd.randrange(9)))
        else:
            ops.append('f')
    if maybe(0.7):
        if maybe(0.7):
            ops.append('f')
        ops.append('c')
    return 'fo %d %d %s' % (state, mode, ','.join(ops))


def sweep_lines():
    # k2e2: Alle Abschneidepunkte einiger Deflate-Ströme (jeder Zustand des Entpackers mit zu wenig Eingabe)
    out = []
    raws = []
    for mode in (None, 'ok', 'rep_over', 'dist_over', 'single_dist'):
        for _ in range(3):
            b, _ = dynamic_block(rnd, True, nsyms=rnd.randint(5, 25), mode=mode)
            raws.append(b)
    raws.append(fixed_block_literals(b'abcabcabcabc', True, [('len_dist', 10, 3)]))
    raws.append(stored_block(b'hello world', True, 0))
    raws.append(stored_block(b'hello', False, 0) + stored_block(b'world', True, 0))
    raws.append(deflate_zlib(text_data(200), 9, 0, 8))
    for raw in raws:
        for cut in range(len(raw) + 1):
            e = Entry(b'a.txt', b'x' * 40, method=8, raw=raw[:cut], usize=40)
            out.append('zip %s 0 %s %s' % (hx(build_zip([e])), hx(b'a.txt'), rnd.choice(['-', 'c7', 'c1'])))
    return out


def extra_lines():
    # k2e2: gezielte Ströme (jede Abschneidestelle), Zip64-Trailer ohne 32-Bit-Trailer, falsche Kopfversätze, csize über das Dateiende
    out = []
    for nm, raw in hand_streams():
        cuts = range(len(raw) + 1) if len(raw) < 100 else list(range(0, 12)) + list(range(len(raw) - 16, len(raw) + 1))
        for cut in cuts:
            e = Entry(b'a.txt', b'x' * 40, method=8, raw=raw[:cut], usize=100000)
            out.append('zip %s 0 %s %s' % (hx(build_zip([e])), hx(b'a.txt'), rnd.choice(['-', 'c7', 'c4096'])))
    # Fehlerproben je Format fest eingeplant: als Datei mit Typ, als Datei mit Erkennung nach Endung, als Zip-Eintrag
    for pty, pext, pbody in PROBEN:
        out.append('rwf f %d 0 0 %s %s' % (pty, hx(pext), hx(pbody)))
        out.append('rwf p %d 0 0 %s %s' % (pty, hx(pext), hx(pbody)))
        out.append('rwf z %d 0 0 %s %s %s' % (pty, hx(b'.cup'), hx(build_zip([Entry(b'waypoints.cup', pbody, method=8)])), hx(b'waypoints.cup')))
    for e in (b'.wpt', b'.cup', b'.wpz'):   # nicht lesbare Datei (Mode 0) bzw. Verzeichnis, mit Erkennung nach Endung
        out.append('rwf c 0 0 0 %s %s' % (hx(e), hx(PROBEN[0][2])))
        out.append('rwf d 0 0 0 %s %s' % (hx(e), hx(PROBEN[0][2])))
    # Name mit eingebettetem NUL im Zentralverzeichnis, Ausgabe laenger als das 64-KiB-Fenster
    out.append('zip %s 0 %s -' % (hx(build_zip([Entry(b'a\x00bc.txt', b'zzz', method=8)])), hx(b'a')))
    rr = random.Random(7)
    big = bytes(rr.randrange(256) for _ in range(20000)) * 8
    out.append('zip %s 0 %s c7' % (hx(build_zip([Entry(b'a.txt', big, method=8)])), hx(b'a.txt')))
    out.append('zip %s 0 %s c4096' % (hx(build_zip([Entry(b'a.txt', big, method=8)])), hx(b'a.txt')))   # lesen bis Ende: Ausgabe > 64 KiB (Verlaufsfenster)
    z0 = build_zip([Entry(b'a.txt', b'hello world' * 10, method=8)], zip64_trailer=True)
    for sd in (0, 1 << 31, (1 << 32) + 5, -1, 3):
        for co in (0, 1 << 63, 1 << 40, -1, 7):
            z = build_zip([Entry(b'a.txt', b'hello world' * 10, method=8)], zip64_trailer=True, size_delta=sd, cd_offset_delta=co)
            i = z.rfind(b'PK\x05\x06')
            z = z[:i + 3] + b'\x00' + z[i + 4:]
            out.append('zip %s 0 %s -' % (hx(z), hx(b'a.txt')))
    z1 = build_zip([Entry(b'a.txt', b'hello world' * 10, method=8)])
    off_at = z1.find(b'PK\x01\x02') + 42
    for v in (1, 5, len(z1) - 10, len(z1) + 100, 0xFFFFFFF0):
        z = z1[:off_at] + le32(v) + z1[off_at + 4:]
        out.append('zip %s 0 %s -' % (hx(z), hx(b'a.txt')))
    for v in (len(z1) - 25, len(z1) - 30):
        z = z1[:off_at] + le32(v) + z1[off_at + 4:]
        out.append('zip %s 0 %s -' % (hx(z), hx(b'a.txt')))
    ei = z1.rfind(b'PK\x05\x06')   # Groesse des Zentralverzeichnisses im Endsatz kleiner als ein Eintrag (46 Byte)
    for v in (1, 10, 45):
        z = z1[:ei + 12] + le32(v) + z1[ei + 16:]
        out.append('zip %s 0 %s -' % (hx(z), hx(b'a.txt')))
    # Verfahren im Zentralverzeichnis: uint8_t d_compr schneidet ab (0x4008 -> 8, 0x0100 -> 0, 0x0109 -> 9 unbekannt)
    cd_at = z1.find(b'PK\x01\x02') + 10
    for m in (0x4008, 0x0108, 0x0100, 0x0109, 0x00ff, 9, 0x8000):
        z = z1[:cd_at] + m.to_bytes(2, 'little') + z1[cd_at + 2:]
        out.append('zip %s 0 %s c7' % (hx(z), hx(b'a.txt')))
    for ch in ('-', 'c70000', 'c3'):
        for us in (100000, 70000):
            e = Entry(b'a.txt', b'x', method=8, raw=bytes([0, 0xFF, 0xFF, 0, 0]), usize=us, csize=1 << 20)
            out.append('zip %s 0 %s %s' % (hx(build_zip([e])), hx(b'a.txt'), ch))
    return out


EX = extra_lines()
SW = sweep_lines()
step = max(1, -(-len(SW) // max(1, N // 4)))
for l in EX + SW[::step]:
    print(l)
N -= min(len(EX) + len(SW[::step]), N // 2)
ops = [(op_zip, 40), (op_fr, 8), (op_pr, 10), (op_prz, 8), (op_rwf, 14), (op_fo, 14)]
tot = sum(w for _, w in ops)
for i in range(N):
    r = rnd.uniform(0, tot)
    for f, w in ops:
        r -= w
        if r <= 0:
            print(f())
            break
