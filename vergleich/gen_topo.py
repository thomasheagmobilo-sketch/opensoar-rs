#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-2.0-or-later
# Erzeugt Befehlszeilen fuer drv_topo (Differenztest Topography + shapelib). Aufruf: gen_topo.py [faelle] [seed]
# Jede Zeile traegt ihre Dateien selbst ("name hex", leer = "-"): .shp/.shx/.dbf/.qix aus diesem Skript.
# Befehle: shp, tree, dbf, xsh, upd, store, idx (Protokoll siehe drv_topo.cpp).
# Nicht erzeugt (UB/Absturz im Original): nRecords=0 (malloc(0)), korrupte qix-Offsets mit Rekursion,
# NaN-Bounds (fast-math), Namen > 1023 Zeichen, hex/inf/nan in strtod, DBF-Name < 4 Zeichen, nRecLen=0.
import math, os, sys, random, struct, sys

N = int(sys.argv[1]) if len(sys.argv) > 1 else 2000
rnd = random.Random(int(sys.argv[2]) if len(sys.argv) > 2 else 20261130)


def hd(x):
    return struct.pack('>d', x).hex()


def hx(b):
    return b.hex() if b else '-'


ICONS = ['landable', 'reachable', 'turnpoint', 'small', 'cruise', 'town', 'mark', 'terrainwarning', 'airport_reachable',
         'airport_unreachable', 'outfield_reachable', 'target', 'teammate_pos', 'airport_unreachable2',
         'outfield_unreachable2', 'airspacei', 'mountain_top', 'bridge', 'tunnel', 'tower', 'power_plant',
         'airport_marginal', 'outfield_marginal', 'airport_marginal2', 'outfield_marginal2', 'marginal',
         'traffic_safe', 'traffic_warning', 'traffic_alarm', 'taskturnpoint', 'obstacle', 'mountain_pass',
         'weather_station', 'thermal_hotspot', 'vor', 'ndb', 'castle', 'intersection', 'reporting_point',
         'pgtakeoff', 'pglanding']

# ------------------------------------------------------------------ Regionen (lon, lat, Ausdehnung in Grad)
NORMAL = [(8.0, 48.0, 3.0), (10.0, 50.0, 5.0), (0.0, 0.0, 2.0), (-100.0, 40.0, 10.0), (120.0, -30.0, 20.0),
          (13.4, 52.5, 0.3), (-70.0, -33.0, 4.0), (30.0, 60.0, 8.0)]
EDGE = [(179.5, 10.0, 0.45), (-179.5, -10.0, 0.45), (0.0, 89.5, 0.45), (0.0, -89.5, 0.45), (179.6, 0.0, 0.3),
        (-179.6, 0.0, 0.3), (90.0, 89.7, 0.25), (0.0, -89.7, 0.25)]
EDGE_BAD = [(179.5, 10.0, 1.5), (-179.5, -10.0, 1.5), (0.0, 89.5, 1.0), (0.0, -89.5, 1.0), (180.0, 0.0, 0.5),
            (-180.0, 0.0, 0.5), (90.0, 90.0, 0.2), (0.0, -90.0, 0.2)]
BIG = [(1.0e5, 2.0e5, 5.0e4), (3.0e9, -3.0e9, 1.0e9), (-1.0e6, 1.0e6, 1.0e3)]


def pick_region(allow_edge=True, allow_big=True, bad_ok=False):
    r = rnd.random()
    if r < 0.70 or not (allow_edge or allow_big):
        return rnd.choice(NORMAL), True
    if r < 0.90 and allow_edge:
        return (rnd.choice(EDGE_BAD) if bad_ok and rnd.random() < 0.3 else rnd.choice(EDGE)), False
    if allow_big:
        return rnd.choice(BIG), False
    return rnd.choice(NORMAL), True


def pt(reg):
    cx, cy, e = reg
    return cx + rnd.uniform(-e, e), cy + rnd.uniform(-e, e)


# ------------------------------------------------------------------ SHP/SHX
SHP_POINT, SHP_ARC, SHP_POLYGON, SHP_MULTIPOINT = 1, 3, 5, 8
SHP_POINTZ, SHP_ARCZ, SHP_POLYGONZ, SHP_MULTIPOINTZ = 11, 13, 15, 18
SHP_POINTM, SHP_ARCM, SHP_POLYGONM, SHP_MULTIPOINTM = 21, 23, 25, 28
KIND = {1: 'p', 11: 'p', 21: 'p', 3: 'l', 13: 'l', 23: 'l', 5: 'g', 15: 'g', 25: 'g', 8: 'm', 18: 'm', 28: 'm'}
ALL_TYPES = list(KIND)


def make_shape(ftype, reg):
    k = KIND[ftype]
    if k == 'p':
        parts = [[pt(reg)]]
    elif k == 'm':
        parts = [[pt(reg) for _ in range(rnd.randint(1, 8))]]
    else:
        parts = []
        x0, y0 = pt(reg)
        for _ in range(rnd.choice([1, 1, 1, 2, 3, 4])):
            n = rnd.choice([1, 2, 3, 3, 4, 5, 7, 12]) if k == 'l' else rnd.choice([1, 2, 3, 4, 4, 5, 8, 12])
            parts.append([(x0 + rnd.uniform(-0.3, 0.3) * reg[2] / 3, y0 + rnd.uniform(-0.3, 0.3) * reg[2] / 3) for _ in range(n)])
    if k in ('l', 'g'):  # Original kopiert Punkte mit dem Index der behaltenen Linie (UB bei uebersprungenen Zwischenlinien): zu kurze Teile nur hinten
        minp = 2 if k == 'l' else 3
        parts.sort(key=lambda q: len(q) < minp)
    flat = [p for part in parts for p in part]
    z = [rnd.uniform(-100, 5000) for _ in flat] if ftype in (11, 13, 15, 18) else None
    m = [rnd.uniform(0, 1000) for _ in flat] if ftype in (21, 23, 25, 28) else None
    box = [min(p[0] for p in flat), min(p[1] for p in flat), max(p[0] for p in flat), max(p[1] for p in flat)]
    r = rnd.random()
    if r < 0.08:  # Rechteck im Datensatz weicht von den Punkten ab (wird wie im Original einfach uebernommen)
        box = [box[0] - rnd.uniform(0, 1), box[1] - rnd.uniform(0, 1), box[2] + rnd.uniform(0, 1), box[3] + rnd.uniform(0, 1)]
    return {'t': ftype, 'parts': parts, 'z': z, 'm': m, 'box': box, 'null': False}


def null_shape():
    return {'t': 0, 'parts': [], 'z': None, 'm': None, 'box': None, 'null': True}


def rec_bytes(s):
    t = s['t']
    if s['null']:
        return struct.pack('<i', 0)
    k = KIND[t]
    flat = [p for part in s['parts'] for p in part]
    if k == 'p':
        b = struct.pack('<idd', t, flat[0][0], flat[0][1])
        if t == 11:
            b += struct.pack('<d', s['z'][0])
        if t == 21:
            b += struct.pack('<d', s['m'][0])
        return b
    box = struct.pack('<4d', *s['box'])
    if k == 'm':
        b = struct.pack('<i', t) + box + struct.pack('<i', len(flat)) + b''.join(struct.pack('<dd', *p) for p in flat)
    else:
        starts, c = [], 0
        for part in s['parts']:
            starts.append(c)
            c += len(part)
        b = struct.pack('<i', t) + box + struct.pack('<ii', len(s['parts']), len(flat)) + \
            b''.join(struct.pack('<i', x) for x in starts) + b''.join(struct.pack('<dd', *p) for p in flat)
    if s['z'] is not None:
        b += struct.pack('<2d', min(s['z']), max(s['z'])) + b''.join(struct.pack('<d', v) for v in s['z'])
    if s['m'] is not None:
        b += struct.pack('<2d', min(s['m']), max(s['m'])) + b''.join(struct.pack('<d', v) for v in s['m'])
    return b


def build_shp(ftype, shapes):
    """liefert (shp, shx, offsets) mit ftype im Kopf; Bounds = Vereinigung der Datensatzrechtecke."""
    boxes = [s['box'] for s in shapes if s['box'] is not None]
    if boxes:
        fb = [min(b[0] for b in boxes), min(b[1] for b in boxes), max(b[2] for b in boxes), max(b[3] for b in boxes)]
    else:
        fb = [0.0, 0.0, 0.0, 0.0]
    zs = [v for s in shapes if s['z'] for v in s['z']]
    ms = [v for s in shapes if s['m'] for v in s['m']]
    zr = [min(zs), max(zs)] if zs else [0.0, 0.0]
    mr = [min(ms), max(ms)] if ms else [0.0, 0.0]
    body, shx_rec, off = b'', b'', 50
    offsets = []
    for i, s in enumerate(shapes):
        c = rec_bytes(s)
        assert len(c) % 2 == 0
        offsets.append(off * 2)
        body += struct.pack('>ii', i + 1, len(c) // 2) + c
        shx_rec += struct.pack('>ii', off, len(c) // 2)
        off += 4 + len(c) // 2

    def head(words):
        return struct.pack('>i5ii', 9994, 0, 0, 0, 0, 0, words)[:28] + struct.pack('>i', words) if False else \
            struct.pack('>i', 9994) + b'\0' * 20 + struct.pack('>i', words) + struct.pack('<ii', 1000, ftype) + \
            struct.pack('<8d', fb[0], fb[1], fb[2], fb[3], zr[0], zr[1], mr[0], mr[1])
    shp = head(50 + len(body) // 2) + body
    shx = head(50 + 4 * len(shapes)) + shx_rec
    return shp, shx, offsets, fb


def corrupt_shp(shp, shx, offsets, shapes, kind):
    shp, shx = bytearray(shp), bytearray(shx)
    n = len(shapes)
    if kind == 'badmagic':
        shx[3] = 0x0b
    elif kind == 'shortshx':
        shx = shx[:rnd.randint(0, 99)]
    elif kind == 'smallhalf':
        shx[24:28] = struct.pack('>i', rnd.randint(0, 49))
    elif kind == 'shxtrunc' and n > 1:
        shx = shx[:100 + 8 * rnd.randint(0, n - 1)]
    elif kind == 'shptrunc':
        shp = shp[:rnd.randint(0, len(shp))]
    elif kind in ('negparts', 'negmulti'):
        cand = [i for i, sh in enumerate(shapes) if not sh['null'] and KIND[sh['t']] == ('m' if kind == 'negmulti' else 'l')
                or (kind == 'negparts' and not sh['null'] and KIND[sh['t']] == 'g')]
        if cand:
            i = rnd.choice(cand)
            o = offsets[i]
            if kind == 'negparts':
                shp[o + 8 + 36:o + 8 + 40] = struct.pack('<i', rnd.choice([-1, 10000001, 7]))
            else:
                shp[o + 8 + 36:o + 8 + 40] = struct.pack('<i', rnd.choice([-1, 50000001, 999]))
    elif kind in ('smallsize', 'shortsize'):
        cand = [i for i, sh in enumerate(shapes) if not sh['null']]
        if cand:
            i = rnd.choice(cand)
            old = struct.unpack('>i', bytes(shx[100 + 8 * i + 4:100 + 8 * i + 8]))[0]
            new = rnd.randint(5, 30) if kind == 'smallsize' else max(5, old - rnd.randint(1, 6))
            shx[100 + 8 * i + 4:100 + 8 * i + 8] = struct.pack('>i', new)
    elif kind == 'noshx':
        pass
    elif kind == 'nanbox':
        cand = [i for i, sh in enumerate(shapes) if not sh['null'] and KIND[sh['t']] != 'p']
        if cand:
            i = rnd.choice(cand)
            shp[offsets[i] + 12:offsets[i] + 20] = struct.pack('<Q', 0x7ff8000000000000)
    elif kind == 'badtype':
        t = rnd.choice([2, 4, 6, 7, 9, 31, 99])
        shp[32:36] = struct.pack('<i', t)
        shx[32:36] = struct.pack('<i', t)
    elif kind == 'zerooff':
        i = rnd.randrange(n)
        shx[100 + 8 * i:100 + 8 * i + 4] = struct.pack('>i', rnd.choice([0, 0, -5, 1]))
    elif kind == 'zerosize':
        i = rnd.randrange(n)
        shx[100 + 8 * i + 4:100 + 8 * i + 8] = struct.pack('>i', rnd.choice([0, 1, 1]))
    elif kind in ('badparts', 'hugepoints', 'emptypart'):
        cand = [i for i, s in enumerate(shapes) if not s['null'] and KIND[s['t']] in ('l', 'g')]
        if cand:
            i = rnd.choice(cand)
            o = offsets[i]
            if kind == 'hugepoints':
                shp[o + 8 + 40:o + 8 + 44] = struct.pack('<i', rnd.choice([-1, 1000000, 49999999, 50000001]))
            elif kind == 'emptypart' and len(shapes[i]['parts']) > 1:
                shp[o + 8 + 44 + 4:o + 8 + 44 + 8] = struct.pack('<i', 0)
            else:
                shp[o + 8 + 44:o + 8 + 48] = struct.pack('<i', rnd.choice([-1, 5000]))
    return bytes(shp), bytes(shx)


CORR = ['badmagic', 'shortshx', 'smallhalf', 'shxtrunc', 'shptrunc', 'zerosize', 'badparts', 'hugepoints', 'emptypart', 'smallsize', 'shortsize', 'negparts', 'negmulti', 'noshx', 'zerooff']


# ------------------------------------------------------------------ DBF
def txt_value():
    return rnd.choice([b'Berlin', b'  Leading', b'Trailing   ', b'a b c', 'Zürich'.encode(), b'caf\xe9', b'', b'UNK',
                       b'RAILWAY STATION', b'  RAILWAY STATION', b'RAILROAD STATION', b'Sankt Gallen', b'x', b'\xff\xfe',
                       'Ostsee – Nord'.encode(), b'\xed\xa0\x80', b'\xc0\x80', b'\xf4\x90\x80\x80', b' \t Tab',
                       b'Mont Blanc 4808', b'NUL\x00hidden', b'\xf8\x88\x80\x80\x80', b'\xfc\x84\x80\x80\x80\x80', b'\x80abc'])


def num_value(size, dec):
    c = rnd.choice(['int', 'dec', 'blank', 'star', 'neg', 'zero', 'sp'])
    if c == 'int':
        s = str(rnd.randint(0, 10 ** min(size, 9) - 1))
    elif c == 'dec':
        s = ('%.' + str(dec) + 'f') % rnd.uniform(0, 1000)
    elif c == 'blank':
        s = ''
    elif c == 'star':
        s = '*' * size
    elif c == 'neg':
        s = str(-rnd.randint(1, 999))
    elif c == 'zero':
        s = '0'
    else:
        s = '  7'
    return s.encode()


def make_dbf(nrec, fields=None, bad=None):
    if fields is None:
        fields = []
        for i in range(rnd.randint(1, 5)):
            t = rnd.choice('CCCNFDL')
            size = {'C': rnd.choice([1, 5, 12, 30, 80, 300]), 'N': rnd.randint(1, 12), 'F': rnd.randint(2, 15),
                    'D': rnd.choice([8, 8, 8, 3]), 'L': 1}[t]
            dec = rnd.randint(0, min(size - 1, 6)) if t in 'NF' else 0
            fields.append(('FLD%d' % i, t, size, dec))
    hl = 32 + 32 * len(fields) + 1
    rl = 1 + sum(f[2] for f in fields)
    h = bytearray(32)
    h[0] = 3
    h[1:4] = bytes([126, 11, 30])
    h[4:8] = struct.pack('<I', nrec)
    h[8:10] = struct.pack('<H', hl)
    h[10:12] = struct.pack('<H', rl)
    desc = b''
    for (name, t, size, dec) in fields:
        d = bytearray(32)
        d[0:len(name)] = name.encode()
        d[11] = ord(t)
        if t in 'NF':
            d[16], d[17] = size, dec
        else:
            d[16], d[17] = size & 255, size >> 8
        desc += bytes(d)
    recs = b''
    for _ in range(nrec):
        r = rnd.choice([b' ', b' ', b' ', b'*'])
        for (name, t, size, dec) in fields:
            if t == 'C':
                v = txt_value()
            elif t in 'NF':
                v = num_value(size, dec)
            elif t == 'D':
                v = rnd.choice([b'20261130', b'        ', b'19990101', b'00000000'])
            else:
                v = rnd.choice([b'T', b'F', b'?', b' '])
            v = v[:size].ljust(size, b' ')
            if v[:1] == b'\x00' and False:
                pass
            r += v
        recs += r
    data = bytes(h) + desc + b'\x0d' + recs
    if bad == 'short':
        data = data[:rnd.randint(0, 31)]
    elif bad == 'hdrlen':
        b = bytearray(data)
        b[8:10] = struct.pack('<H', rnd.choice([0, 32, 20]))
        data = bytes(b)
    elif bad == 'hdrcut':
        data = data[:32 + (hl - 32) // 2] if hl > 40 else data[:33]
    elif bad == 'fldover':
        b = bytearray(data)
        b[10:12] = struct.pack('<H', max(1, rl - rnd.randint(1, rl - 1)))
        data = bytes(b)
    elif bad == 'cut':
        data = data[:rnd.randint(hl, len(data))]
    elif bad == 'hirec':
        b = bytearray(data)
        b[7] = rnd.choice([128, 200, 255])  # Byte 7 >= 128 -> nRecords = 0 (mapxbase.c:177-180)
        data = bytes(b)
    return data, fields


DBF_BAD = ['short', 'hdrlen', 'hdrcut', 'fldover', 'cut', 'hirec']


# ------------------------------------------------------------------ QIX
def qix_build(boxes, rect, depth, order, old, negsub=False):
    pre = '<' if order == 'L' else '>'

    def node(ids, r, d):
        kids = []
        if d < depth and len(ids) > 1:
            cx, cy = (r[0] + r[2]) / 2, (r[1] + r[3]) / 2
            quads = [(r[0], r[1], cx, cy), (cx, r[1], r[2], cy), (r[0], cy, cx, r[3]), (cx, cy, r[2], r[3])]
            sub = [[] for _ in quads]
            rest = []
            for i in ids:
                b = boxes[i]
                for qi, q in enumerate(quads):
                    if b is not None and b[0] >= q[0] and b[2] <= q[2] and b[1] >= q[1] and b[3] <= q[3]:
                        sub[qi].append(i)
                        break
                else:
                    rest.append(i)
            ids = rest
            kids = [node(sub[qi], quads[qi], d + 1) for qi in range(4) if sub[qi]]
        return (r, ids, kids)

    def ser(n):
        r, ids, kids = n
        ch = b''.join(ser(k) for k in kids)
        return struct.pack(pre + 'i', len(ch)) + struct.pack(pre + '4d', *r) + struct.pack(pre + 'i', len(ids)) + \
            b''.join(struct.pack(pre + 'i', i) for i in ids) + struct.pack(pre + 'i', -1 if (negsub and r == tuple(rect)) else len(kids)) + ch
    root = node(list(range(len(boxes))), tuple(rect), 0)
    head = struct.pack(pre + 'ii', len(boxes), depth)
    if not old:
        head = b'SQT' + bytes([1 if order == 'L' else 2, 1, 0, 0, 0]) + head
    return head + ser(root)


def make_qix(shapes, fb, mode=None):
    boxes = [s['box'] for s in shapes]
    order = rnd.choice('LM')
    old = rnd.random() < 0.25
    depth = rnd.choice([0, 1, 2, 3, 4, 5])
    negsub = rnd.random() < 0.05
    pad = rnd.choice([0, 0, 0.5])
    root = [fb[0] - pad, fb[1] - pad, fb[2] + pad, fb[3] + pad]
    q = qix_build(boxes, root, depth, order, old, negsub)
    mode = mode or rnd.choice(['ok'] * 8 + ['trunc', 'count', 'badid'])
    if mode == 'badid':  # Ids ausserhalb 0..nShapes-1: Kopfzahl auf n verkleinert, Knoten tragen weiter n+1 Ids
        qb = bytearray(qix_build(boxes + [boxes[0]], root, depth, order, old))
        fmt = '<i' if order == 'L' else '>i'
        ho = 0 if old else 8
        qb[ho:ho + 4] = struct.pack(fmt, len(boxes))
        return bytes(qb)
    if mode == 'trunc':
        q = q[:rnd.randint(0, len(q))]
    elif mode == 'count':  # Formfehler "Anzahl stimmt nicht" -> Index wird abgelehnt
        q = qix_build(boxes + [None], root, depth, order, old)
    return q


# ------------------------------------------------------------------ Dateisatz
def make_set(base, nshapes, reg, ftype=None, qix=None, corrupt=None, dbf_n=None, nulls=0.1, dbf_bad=None, allow_null=True):
    """liefert (dateien-dict, meta). base z.B. 'dir/t' ohne Endung."""
    ftype = ftype or rnd.choice(ALL_TYPES)
    shapes = []
    for i in range(nshapes):
        if allow_null and rnd.random() < nulls:
            shapes.append(null_shape())
        else:
            shapes.append(make_shape(ftype, reg))
    shp, shx, offs, fb = build_shp(ftype, shapes)
    if corrupt:
        shp, shx = corrupt_shp(shp, shx, offs, shapes, corrupt)
    dbf, fields = make_dbf(nshapes if dbf_n is None else dbf_n, bad=dbf_bad)
    files = {base + '.shp': shp, base + '.shx': shx, base + '.dbf': dbf}
    if qix is None:
        qix = rnd.random() < 0.55
    if qix:
        files[base + '.qix'] = make_qix(shapes, fb)
    boxes_ok = all(s['box'] is None or (-180 <= s['box'][0] <= s['box'][2] <= 180 and -90 <= s['box'][1] <= s['box'][3] <= 90)
                   for s in shapes)
    loadable = (not corrupt) and (not dbf_bad) and boxes_ok and not any(s['null'] for s in shapes) and \
        -180 <= fb[0] <= fb[2] <= 180 and -90 <= fb[1] <= fb[3] <= 90
    return files, {'shapes': shapes, 'fb': fb, 'n': nshapes, 'nf': len(fields), 'loadable': loadable, 'reg': reg,
                   'type': ftype}


def hxp(v):
    # (Kopf, n) = Kopf-Bytes gefolgt von n Nullbytes ("hex:n"), fuer riesige Dateien ohne riesige Zeile
    return hx(v[0]) + ':%d' % v[1] if isinstance(v, tuple) else hx(v)


def fs_tokens(files):
    return str(len(files)) + ''.join(' %s %s' % (k, hxp(v)) for k, v in files.items())


def make_big(reg, nrec):
    """Shapefile mit nrec Datensaetzen laut SHX-Kopf (SHX = Kopf + Nullbytes); nur der Kopf ist echt."""
    files, meta = make_set('t', 1, reg, qix=False, nulls=0.0, dbf_n=1)
    shx = bytearray(files['t.shx'])
    shx[24:28] = struct.pack('>i', 50 + 4 * nrec)
    files['t.shx'] = (bytes(shx[:100]), 8 * nrec)
    return files, meta


def rect_for(meta, mode=None):
    fb = meta['fb']
    reg = meta['reg']
    w = fb[2] - fb[0]
    h = fb[3] - fb[1]
    mode = mode or rnd.choice(['in', 'in', 'part', 'part', 'all', 'out', 'inv', 'pt'])
    if mode == 'all':
        return [fb[0] - 1, fb[1] - 1, fb[2] + 1, fb[3] + 1]
    if mode == 'out':
        return [fb[2] + 1 + abs(w), fb[3] + 1 + abs(h), fb[2] + 2 + 2 * abs(w), fb[3] + 2 + 2 * abs(h)]
    if mode == 'pt':
        x, y = pt(reg)
        return [x, y, x, y]
    if mode == 'inv':
        a = [fb[0] + w * rnd.random(), fb[1] + h * rnd.random(), fb[0] + w * rnd.random(), fb[1] + h * rnd.random()]
        return a
    x0 = fb[0] + w * rnd.random()
    y0 = fb[1] + h * rnd.random()
    s = rnd.choice([0.05, 0.2, 0.5, 1.0]) if mode == 'in' else rnd.choice([0.5, 1.0, 2.0])
    return [x0, y0, x0 + max(w, 1e-3) * s, y0 + max(h, 1e-3) * s]


RAD_TO_DEG = 57.2957795131


def edge_values(meta):
    """Kanten, auf die ein Suchrechteck genau fallen soll: Shape-Bounds, Dateigrenzen, Mitte (qix-Knoten)."""
    fb = meta['fb']
    xs = {fb[0], fb[2], (fb[0] + fb[2]) / 2}
    ys = {fb[1], fb[3], (fb[1] + fb[3]) / 2}
    for sh in meta['shapes']:
        b = sh['box']
        if b is not None:
            xs.update((b[0], b[2]))
            ys.update((b[1], b[3]))
    return sorted(xs), sorted(ys)


def _axis_screen(x1, x2, ok):
    """Bildschirmgrenzen (Bogenmass) so waehlen, dass Scale(2) nach Umrechnung in Grad genau x1/x2 trifft
    (Rechnung des Originals nachgebildet: Angle*DEG_TO_RAD, Breite/2, Rueckrechnung mit RAD_TO_DEG)."""
    w = (x2 - x1) / RAD_TO_DEG / 2
    a = x1 / RAD_TO_DEG + w / 2
    b = a + w
    sa = [a]
    sb = [b]
    for _ in range(4):
        sa = [math.nextafter(sa[0], -math.inf)] + sa + [math.nextafter(sa[-1], math.inf)]
        sb = [math.nextafter(sb[0], -math.inf)] + sb + [math.nextafter(sb[-1], math.inf)]
    best = None
    for u in sa:
        for v in sb:
            wd = (v - u) / 2
            lo = (u - wd) * RAD_TO_DEG
            hi = (v + wd) * RAD_TO_DEG
            hit = (lo == x1) + (hi == x2)
            if hit == 2:
                return u, v
            if hit and best is None:
                best = (u, v)
    return best if ok else None


def edge_query(meta):
    """Update-Anfrage, deren cache_bounds-Kanten (nach ConvertRect) genau auf Shape-/Baumgrenzen liegen."""
    xs, ys = edge_values(meta)
    boxes = [sh['box'] for sh in meta['shapes'] if sh['box'] is not None]
    for _ in range(30):
        x1, x2 = sorted(rnd.sample(xs, 2)) if len(xs) > 1 else (xs[0], xs[0] + 1e-3)
        y1, y2 = sorted(rnd.sample(ys, 2)) if len(ys) > 1 else (ys[0], ys[0] + 1e-3)
        if boxes and rnd.random() < 0.6:  # Kante beruehrt die Shape-Box genau (West-Kante = Ost-Kante der Box)
            b = rnd.choice(boxes)
            x1, x2 = b[2], b[2] + rnd.choice([1e-3, 0.05, 0.5, 2.0])
            y1, y2 = b[1], b[3] if b[3] > b[1] else b[1] + 1e-3
        if x2 <= x1 or y2 <= y1 or x2 - x1 > 300 or y2 - y1 > 150:
            continue
        ax = _axis_screen(x1, x2, True)
        ay = _axis_screen(y1, y2, True)
        if ax is None or ay is None:
            continue
        w, h = rnd.choice([200, 480, 800]), rnd.choice([200, 480, 600])
        scale = (min(w, h) // 8) / 500.0
        if os.environ.get('TOPO_DEBUG'):
            sys.stderr.write('EDGE %r %r\n' % (x1, (ax[0] - (ax[1] - ax[0]) / 2) * RAD_TO_DEG))
        return ['U', str(w), str(h), hd(scale), hd(ax[0]), hd(ax[1]), hd(ay[0]), hd(ay[1])]
    return None


def edge_rect(meta):
    """Suchrechteck fuer tree: Kanten identisch mit Shape-/Dateigrenzen (auch nur eine Seite)."""
    xs, ys = edge_values(meta)
    x1, x2 = sorted(rnd.choice(xs) for _ in range(2))
    y1, y2 = sorted(rnd.choice(ys) for _ in range(2))
    if rnd.random() < 0.3:
        x1 = x2 = rnd.choice(xs)
    return [x1, y1, x2, y2]


# ------------------------------------------------------------------ Befehle
def upper_names(files):
    """manchmal Grossbuchstaben-Endungen (Rueckfall .SHX/.DBF/.SHP im Original); liefert (Dateien, angefragter Name)"""
    req = 't.shp'
    if rnd.random() < 0.2:
        files = dict(files)
        for ext in ('shx', 'dbf'):
            if rnd.random() < 0.7 and 't.' + ext in files:
                files['t.' + ext.upper()] = files.pop('t.' + ext)
        if rnd.random() < 0.5 and 't.shp' in files:
            files['t.SHP'] = files.pop('t.shp')
            req = 't.SHP' if rnd.random() < 0.7 else 't.shp'
    return files, req


def cmd_shp(force_req=None):
    reg, _ = pick_region(bad_ok=True)
    n = rnd.choice([1, 2, 3, 5, 8, 12, 30])
    if rnd.random() < 0.02:
        n = rnd.randint(1030, 1100)  # mehr als eine SHX-Seite
    corr = rnd.choice(CORR + ['negmulti', 'negmulti', 'zerooff', 'shptrunc', 'smallsize', 'nanbox', 'nanbox', 'badtype', 'badtype']) if rnd.random() < 0.55 else None
    if rnd.random() < 0.04:
        n, corr = 0, None  # leere Shapefile (nRecords = 0)
    files, meta = make_set('t', n, reg, corrupt=corr, qix=False, dbf_n=(1 if n == 0 else None))
    if rnd.random() < 0.03:
        del files['t.dbf']
    elif rnd.random() < 0.03:
        del files['t.shx']
    idx = [rnd.randint(-1, n + 1) for _ in range(rnd.randint(2, 6))] + list(range(min(n, 6)))
    files, req = upper_names(files)
    if force_req is not None:
        req = force_req
    if n == 0:
        idx = [-1, 0, 1]
    if n > 1030:
        idx = [0, 1, 1023, 1024, 1025, n - 1, n, rnd.randrange(n)]
    return 'shp %s %s %d %s' % (fs_tokens(files), req, len(idx), ' '.join(map(str, idx)))


def cmd_vshp():
    reg, _ = pick_region(bad_ok=True)
    n = rnd.choice([0, 1, 2, 3, 8])
    corr = rnd.choice(CORR + ['nanbox', 'badtype']) if rnd.random() < 0.3 else None
    if n == 0:
        corr = None
    files, _m = make_set('t', n, reg, corrupt=corr, qix=False, dbf_n=(1 if n == 0 else None),
                         dbf_bad=(rnd.choice(DBF_BAD) if rnd.random() < 0.25 else None))
    nm = rnd.choice([b'abc', b'x' * 1023, b'y' * 1024, b'z' * 1100, b'a.shp', b'Zeile \xc3\xa4'])
    return 'vshp %s t.shp t.shx t.dbf %s' % (fs_tokens(files), nm.hex())


def cmd_tree(force_shp=None):
    reg, _ = pick_region()
    n = rnd.choice([1, 2, 4, 7, 12, 25, 60])
    mode = rnd.choice(['ok'] * 6 + ['trunc', 'count', 'none'])
    corr = rnd.choice(['zerosize', 'shxtrunc', 'badparts']) if rnd.random() < 0.06 else None
    files, meta = make_set('t', n, reg, qix=(mode != 'none'), corrupt=corr)
    if mode in ('trunc', 'count'):
        files['t.qix'] = make_qix(meta['shapes'], meta['fb'], mode)
    if rnd.random() < 0.04 and 't.qix' in files:
        files['t.QIX'] = files.pop('t.qix')
    rects = [rect_for(meta) for _ in range(rnd.randint(3, 8))]
    if rnd.random() < 0.5:
        rects = [edge_rect(meta) for _ in range(rnd.randint(2, 5))] + rects[:2]
    shpname = 't.shp'
    if rnd.random() < 0.08 and 't.shp' in files and 't.shx' in files and 't.dbf' in files:
        # Dateiname um die 1023-Zeichen-Grenze von strlcpy(source, filename, 1024): Kuerzung vor ".shp"/".qix"
        stem = 'd' * rnd.choice([1015, 1017, 1018, 1019, 1020, 1021, 1022, 1023, 1024, 1030]) + 'x'
        files = {(stem + k[1:]): v for k, v in files.items()}
        shpname = stem + '.shp'
        if rnd.random() < 0.7 and (stem + '.qix') in files:
            files[shpname[:1023] + '.qix'] = files[stem + '.qix']
    if force_shp is not None:
        shpname = force_shp
    return 'tree %s %s %d %s' % (fs_tokens(files), shpname, len(rects), ' '.join(hd(v) for r in rects for v in r))


def cmd_str():
    # msStrdup (mapstring.cpp): Strings mit eingebettetem NUL, leer, ohne NUL
    n = rnd.choice([0, 1, 2, 5, 17, 300])
    b = bytes(rnd.choice([0, 0, 1, 65, 97, 127, 128, 200, 255, rnd.randrange(256)]) for _ in range(n))
    return 'str %s' % hx(b)


def cmd_bit():
    n = rnd.choice([1, 7, 8, 31, 32, 33, 64, 65, 100, 1000])
    ops = []
    for _ in range(rnd.randint(4, 24)):
        c = rnd.choice('SSSFGGNNA')
        if c == 'S':
            ops.append('S %d %d' % (rnd.randrange(n), rnd.choice([0, 1, 1])))
        elif c == 'F':
            ops.append('F %d' % rnd.randrange(n))
        elif c == 'G':
            ops.append('G %d' % rnd.randrange(n))
        elif c == 'N':
            ops.append('N %d' % rnd.randint(0, n))
        else:
            ops.append('A %d' % rnd.choice([0, 1]))
    return 'bit %d %d %s' % (n, len(ops), ' '.join(ops))


def cmd_rect():
    def rc():
        x0, y0 = rnd.choice([-10.0, 0.0, 1.5, 3.0]), rnd.choice([-5.0, 0.0, 2.0])
        w, h = rnd.choice([0.0, 1.0, 4.0, 10.0, -1.0]), rnd.choice([0.0, 1.0, 3.0, -2.0])
        return [x0, y0, x0 + w, y0 + h]
    a, b = rc(), rc()
    if rnd.random() < 0.3:
        b = list(a)
    if rnd.random() < 0.3:
        b = [a[0] + rnd.choice([-1, 0, 1]), a[1] + rnd.choice([-1, 0, 1]), a[2] + rnd.choice([-1, 0, 1]), a[3] + rnd.choice([-1, 0, 1])]
    p = [rnd.choice([a[0], a[2], (a[0] + a[2]) / 2, a[0] - 1, a[2] + 1]), rnd.choice([a[1], a[3], (a[1] + a[3]) / 2, a[1] - 1, a[3] + 1])]
    return 'rect %s' % ' '.join(hd(v) for v in a + b + p)


def cmd_prim():
    nl = rnd.choice([0, 1, 2, 3])
    return 'prim %d %s %d %d' % (nl, ' '.join(str(rnd.choice([0, 1, 2, 5])) for _ in range(nl)), rnd.randint(0, 3), rnd.randint(-1, 9))


def cmd_dbf(force_nm=None):
    nrec = rnd.choice([1, 2, 3, 8, 30])
    bad = rnd.choice(DBF_BAD) if rnd.random() < 0.15 else None
    data, fields = make_dbf(nrec, bad=bad)
    nm = rnd.choice(['t.dbf', 't.DBF', 'a.shp', 'q.dbf', 'A.SHP', 'a.shx', 'A.SHX', 'a.SHP', 'x.dbf2'])
    if nm in ('a.shp', 'a.shx'):
        files = {'a.dbf': data}
    elif nm in ('A.SHP', 'A.SHX'):
        files = {'A.DBF': data}  # Grossschreibung: Original sucht zuerst ".DBF" (mapxbase.c)
    elif nm == 'a.SHP':
        files = {'a.dbf': data, 'a.DBF': data}
    else:
        files = {nm: data}
    if force_nm is not None:
        nm = force_nm
        files = {nm: data}
    if rnd.random() < 0.06:
        nm = rnd.choice(['nope.DBF', 'nope.dbf2', 'nope.xyz', 'nope.SHP'])  # Datei fehlt, Name ohne ".dbf"-Ende
    pairs = []
    for _ in range(rnd.randint(6, 16)):
        pairs.append((rnd.randint(-1, nrec), rnd.randint(-1, len(fields))))
    pairs += [(0, 0), (nrec - 1, len(fields) - 1)]
    return 'dbf %s %s %d %s' % (fs_tokens(files), nm, len(pairs),
                                ' '.join('%d %d' % p for p in pairs))


def label_tok():
    r = rnd.random()
    if r < 0.15:
        return 'N'
    v = rnd.choice([b'Berlin', b'  Leading', b'', b'UNK', b'RAILWAY STATION', b'  RAILROAD STATION', b'\xff\xfe',
                    'Zürich'.encode(), b'\xed\xa0\x80', b'\xc0\x80', b'\xf4\x90\x80\x80', b'\xf0\x9f\x98\x80',
                    b'\xe2\x82', b' \t x', b'a', b'\xf8\x88\x80\x80\x80', b'\xfc\x84\x80\x80\x80\x80', b'\x80abc'])
    return 'L' + (v.hex() if v else '')


def cmd_xsh():
    r = rnd.random()
    t = rnd.choice([0, 0, 1, 1, 2, 2, 2, 3, 5])
    reg, normal = pick_region(bad_ok=True)
    cx, cy, e = reg
    if r < 0.12:
        b = [rnd.uniform(-400, 400), rnd.uniform(-100, 100), rnd.uniform(-400, 400), rnd.uniform(-100, 100)]
    elif r < 0.25:  # minx > maxx / miny > maxy
        b = [cx + e, cy + e, cx - e, cy - e]
    else:
        b = [cx - e, cy - e, cx + e, cy + e]
    center = (math.radians(cx), math.radians(cy)) if normal else (rnd.uniform(-3, 3), rnd.uniform(-1.5, 1.5))
    nl = rnd.choice([0, 1, 1, 2, 3, 5, 32, 33, 40])
    parts = []
    raw = []
    for _ in range(nl):
        kind = rnd.choice(['E', 'E', 'E', 'G'])
        if kind == 'G':
            n = rnd.choice([1, 2, 3, 100, 16383, 16384, 16385, 20000])
            raw.append((n, '%d G %d' % (n, rnd.randint(0, 2 ** 40))))
        else:
            n = rnd.choice([0, 1, 2, 3, 4, 6])
            pts = []
            for _ in range(n):
                x, y = pt(reg)
                pts.append('%s %s' % (hd(x), hd(y)))
            raw.append((n, '%d E %s' % (n, ' '.join(pts))))
    minp = {0: 1, 1: 2, 2: 3}.get(t, 0)
    raw.sort(key=lambda q: q[0] < minp)  # zu kurze Linien nur hinten (sonst UB im Original, siehe make_shape)
    parts = [q[1] for q in raw]
    return 'xsh %d %s %s %s %s %s %d %s' % (t, ' '.join(hd(v) for v in b), hd(center[0]), hd(center[1]), label_tok(),
                                           '', len(parts), ' '.join(parts)) if False else \
        'xsh %d %s %s %s %s %d %s' % (t, ' '.join(hd(v) for v in b), hd(center[0]), hd(center[1]), label_tok(),
                                      len(parts), ' '.join(parts))


def gen_queries(meta, nq, allow_all):
    reg = meta['reg']
    q = []
    prev = None
    for _ in range(nq):
        if allow_all and rnd.random() < 0.08:
            q.append(['A'])
            continue
        w = rnd.choice([200, 320, 480, 800, 1080])
        h = rnd.choice([200, 480, 600, 1920])
        target = math.exp(rnd.uniform(math.log(300), math.log(3e6)))
        scale = (min(w, h) // 8) / target
        if prev is not None and rnd.random() < 0.45:
            hw, hh, cxx, cyy = prev
            cxx += rnd.uniform(-0.2, 0.2) * hw
            cyy += rnd.uniform(-0.2, 0.2) * hh
        else:
            hw = math.exp(rnd.uniform(math.log(0.02), math.log(10)))
            hh = hw * rnd.uniform(0.5, 1.5)
            cxx, cyy = pt(reg)
            if rnd.random() < 0.3:
                cxx, cyy = meta['fb'][0] + (meta['fb'][2] - meta['fb'][0]) * rnd.random(), \
                    meta['fb'][1] + (meta['fb'][3] - meta['fb'][1]) * rnd.random()
        prev = (hw, hh, cxx, cyy)
        lon_w, lon_e = cxx - hw, cxx + hw
        if lon_e > 180:
            lon_e -= 360
        if lon_w < -180:
            lon_w += 360
        n_, s_ = min(cyy + hh, 90), max(cyy - hh, -90)
        q.append(['U', str(w), str(h), hd(scale), hd(math.radians(lon_w)), hd(math.radians(lon_e)),
                  hd(math.radians(s_)), hd(math.radians(n_))])
    return q


def cmd_upd():
    reg, _ = pick_region(allow_big=rnd.random() < 0.08)
    n = rnd.choice([1, 2, 5, 9, 20, 45])
    bad = rnd.random() < 0.10
    corr = rnd.choice(['zerosize', 'badparts', 'badmagic', 'shxtrunc', 'smallsize', 'shortsize']) if bad else None
    files, meta = make_set('t', n, reg, nulls=0.05 if rnd.random() < 0.3 else 0.0, corrupt=corr,
                           dbf_bad=rnd.choice(DBF_BAD) if rnd.random() < 0.03 else None)
    rr = rnd.random()
    if rr < 0.03:  # leere Shapefile -> "Empty shapefile"
        files, meta = make_set('t', 0, reg, qix=False, dbf_n=1)
    elif rr < 0.045:  # mehr als 16 Mi Datensaetze -> "Too many shapes"
        files, meta = make_big(reg, 16 * 1024 * 1024 + rnd.choice([1, 5]))
    files, req = upper_names(files)
    thr = math.exp(rnd.uniform(math.log(1000), math.log(2e6)))
    lthr = thr * rnd.choice([0.1, 0.5, 1.0, 1.0, 2.0])
    ithr = thr * rnd.choice([0.0, 0.05, 0.3])
    r, g, b = rnd.randint(0, 255), rnd.randint(0, 255), rnd.randint(0, 255)
    a = rnd.choice([255, 255, 128, 0])
    lf = rnd.choice([-1, 0, 0, 1, 2, 6])
    pen = rnd.choice([1, 2, 3, 31, 40])
    qs = gen_queries(meta, rnd.randint(3, 8), meta['loadable'] or rnd.random() < 0.5)
    if rnd.random() < 0.5:
        eq = edge_query(meta)
        if eq:
            qs = [eq] + qs
    qtxt = ' '.join(' '.join(x) for x in qs)
    return 'upd %s %s %s %s %s %d %d %d %d %d %d %d %s' % (fs_tokens(files), req, hd(thr), hd(lthr), hd(ithr), r, g, b, a, lf,
                                                              pen, len(qs), qtxt)


def num_tok(lo, hi):
    c = rnd.choice(['int', 'dec', 'dec', 'sp', 'plus', 'exp', 'big'] + (['huge'] if rnd.random() < 0.15 else []))
    if c == 'huge':
        return rnd.choice(['99999999999999999999999999', '-99999999999999999999999999', '18446744073709551616', 'abc', '-1', '.', '-.', '5e', '5e+', '2.5e-', '.e3', '7.', '+.', '1e+x'])
    v = rnd.uniform(lo, hi)
    if c == 'int':
        return str(int(v))
    if c == 'dec':
        return ('%.' + str(rnd.randint(1, 6)) + 'f') % v
    if c == 'sp':
        return ' ' + str(int(v))
    if c == 'plus':
        return '+' + str(int(v))
    if c == 'exp':
        return '%de%d' % (rnd.randint(1, 99), rnd.randint(-1, 3))
    return '%.3f' % (v * 1e6)


def idx_line():
    r = rnd.random()
    if r < 0.04:
        return ''
    if r < 0.07:
        return '*comment,100,town,1,1,2,3'
    name = rnd.choice(['roads', 'water', 'cities', 'a', 'Zeile ä', 'x.y', 'big_lakes', 'mountain'])
    icon = rnd.choice([''] * 3 + ICONS + ['nonexistent', 'TOWN'])
    f = [name, num_tok(0, 500), icon, str(rnd.choice([-1, 0, 1, 2, 5, 10, 4294967297, -3]))]
    f += [str(rnd.choice([0, 255, 128, 300, -1, 17, 256, 70000])) for _ in range(3)]
    f += [str(rnd.choice([1, 2, 5, 31, 32, 0, -5, 100])), num_tok(0, 300), num_tok(0, 100), str(rnd.choice([255, 255, 128, 0, 1, 256, 300]))]
    cut = rnd.choice([11, 11, 11, 11, 10, 9, 8, 7, 6, 5, 4, 3, 2, 1])
    line = ','.join(f[:cut])
    if rnd.random() < 0.08:
        line += 'x'
    if rnd.random() < 0.05:
        line = line.replace(',', ',,', 1)
    if rnd.random() < 0.05:
        line = ',' + line
    return line


def cmd_idx():
    return 'idx %s' % hx(idx_line().encode())


def tpl_line(name, ok=True):
    if rnd.random() < 0.02:
        name = 'L' * rnd.choice([4090, 4100])
    def iv(v):  # gelegentlich Ueberlauf-/Unsinnswerte fuer strtol/strtoul
        if rnd.random() < 0.04:
            return rnd.choice(['99999999999999999999999999', '-99999999999999999999999999', '18446744073709551616', 'abc',
                               '-1', '9223372036854775808'])
        return str(v)
    return '%s,%s,%s,%s,%s,%s,%s,%s,%s,%s,%s' % (name, num_tok(10, 600), rnd.choice(['', 'town', 'castle', 'x']),
                                                  iv(rnd.choice([0, 1, 2, 4])), iv(rnd.randint(0, 255)), iv(rnd.randint(0, 255)),
                                                  iv(rnd.randint(0, 255)), iv(rnd.choice([1, 2, 5])), num_tok(0, 400), num_tok(0, 100),
                                                  iv(rnd.choice([255, 255, 255, 128, 0])))


def cmd_store():
    reg, _ = pick_region(allow_big=False)
    nfile = rnd.randint(1, 4)
    use_dir = rnd.random() < 0.6
    dirn = rnd.choice(['maps/topo', 'd', 'data', '/abs/dir', 'a.b/c']) if use_dir else None
    files = {}
    lines = []
    metas = []
    safe = True
    for i in range(nfile):
        nm = 'lay%d' % i
        if rnd.random() < 0.1:
            nm = 'sp%dx' % i
        prefix = (dirn + '/') if dirn else ''
        state = rnd.choice(['ok'] * 6 + ['missing', 'corrupt', 'empty'])
        n = rnd.choice([1, 3, 6, 15])
        if state == 'missing':
            pass
        else:
            fs, meta = make_set(prefix + nm, n, reg, corrupt=(rnd.choice(['badmagic', 'shortshx', 'smallhalf']) if state == 'corrupt' else None),
                                nulls=0.0 if state != 'ok' or rnd.random() < 0.7 else 0.15)
            files.update(fs)
            if state != 'corrupt':
                metas.append(meta)
                if not meta['loadable']:
                    safe = False
        if rnd.random() < 0.15:
            lines.append(rnd.choice(['', '*kommentar', 'ohne komma', ',leer,1,x']))
        lines.append(tpl_line(nm))
    if rnd.random() < 0.1:
        lines.append(idx_line() or 'zz,1,,1,1,1,1')
    if not metas:
        meta = {'fb': [reg[0] - 1, reg[1] - 1, reg[0] + 1, reg[1] + 1], 'reg': reg, 'loadable': True}
    else:
        meta = rnd.choice(metas)
    # Dateien, die zwar geparst, aber nicht vorhanden sind, werden sauber uebersprungen; alle uebrigen muessen ladbar sein
    for ln in lines:
        pass
    tpl = '\n'.join(lines) + ('\n' if rnd.random() < 0.7 else '')
    qs = []
    for _ in range(rnd.randint(2, 4)):
        c = rnd.choice(['S', 'S', 'S', 'T', 'A'])
        if c == 'T':
            qs.append('T %s' % hd(math.exp(rnd.uniform(math.log(300), math.log(1e6)))))
        elif c == 'A':
            qs.append('A')
        else:
            w = rnd.choice([320, 480, 800])
            h = rnd.choice([320, 600, 1080])
            target = math.exp(rnd.uniform(math.log(300), math.log(6e5)))
            qq = gen_queries(meta, 1, False)[0]
            qq[3] = hd((min(w, h) // 8) / target)
            qq[1], qq[2] = str(w), str(h)
            qs.append(' '.join(qq) + ' %d' % rnd.choice([1, 2, 5, 10]))
    qs = [q.replace('U ', 'S ', 1) if q.startswith('U ') else q for q in qs]
    return 'store %s %s %s %d %d %s' % (fs_tokens(files), hx(dirn.encode()) if dirn else '-', hx(tpl.encode()), 1 if safe else 0,
                                        len(qs), ' '.join(qs))


# ------------------------------------------------------------------ Verteilung
plan = [('shp', 0.15, cmd_shp), ('tree', 0.15, cmd_tree), ('dbf', 0.15, cmd_dbf), ('xsh', 0.15, cmd_xsh),
        ('upd', 0.20, cmd_upd), ('store', 0.15, cmd_store), ('idx', 0.05, cmd_idx), ('str', 0.03, cmd_str), ('bit', 0.05, cmd_bit), ('rect', 0.05, cmd_rect), ('prim', 0.02, cmd_prim), ('vshp', 0.04, cmd_vshp)]
lines = []
for name, frac, fn in plan:
    for _ in range(max(1, int(N * frac))):
        lines.append(fn())
rnd.shuffle(lines)
for l in lines:
    assert '\t' not in l and '\n' not in l
    print(l)
# covd2: zusaetzliche Zeilen NACH den seed-festen (Namen ohne Punkt/kurz, Store ohne zzip-Verzeichnis)
for _ in range(80):
    print(cmd_shp('t'))
for _ in range(80):
    print(cmd_tree('t'))
for _ in range(60):
    print(cmd_dbf(rnd.choice(['x', 'ab', 'abc'])))
for _ in range(80):
    print(cmd_store().replace('store ', 'store0 ', 1))

def cmd_shp0():
    """covd2: Polygon/Linien-Datensatz mit 0 Teilen und 0 Punkten (erster Datensatz => panParts bleibt NULL)"""
    reg, _ = pick_region(bad_ok=False)
    ft = rnd.choice([t for t in ALL_TYPES if KIND[t] in ('l', 'g') and t not in (13, 15, 18, 23, 25, 28, 11, 21)] or [3, 5])
    n = rnd.choice([1, 2, 3])
    shapes = []
    for i in range(n):
        if i == 0 or rnd.random() < 0.5:
            b = pt(reg)
            shapes.append({'t': ft, 'parts': [], 'z': None, 'm': None, 'box': [b[0], b[1], b[0], b[1]], 'null': False})
        else:
            shapes.append(make_shape(ft, reg))
    shp, shx, offs, fb = build_shp(ft, shapes)
    dbf, fields = make_dbf(n)
    files = {'t.shp': shp, 't.shx': shx, 't.dbf': dbf}
    files, req = upper_names(files)
    idx = list(range(n)) + [-1, n]
    return 'shp %s %s %d %s' % (fs_tokens(files), req, len(idx), ' '.join(map(str, idx)))
for _ in range(60):
    print(cmd_shp0())
