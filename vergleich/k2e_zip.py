# SPDX-License-Identifier: GPL-2.0-or-later
# Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
# Gemeinsame Bausteine der k2e-Erzeuger: Zip-Archive aus Bytes (eigener Schreiber, kein Zip-Crate), handgebaute
# Deflate-Bitströme (jeder Inflate-Fehlerzweig), Archiv-Verfälschungen.
import random
import struct
import zlib


class Bits:
    """Bitschreiber für Deflate (LSB zuerst; Huffman-Codes MSB zuerst)."""

    def __init__(self):
        self.acc = 0
        self.n = 0
        self.out = bytearray()

    def put(self, v, nbits):
        self.acc |= (v & ((1 << nbits) - 1)) << self.n
        self.n += nbits
        while self.n >= 8:
            self.out.append(self.acc & 255)
            self.acc >>= 8
            self.n -= 8

    def huff(self, code, length):
        r = 0
        for i in range(length):
            r |= ((code >> i) & 1) << (length - 1 - i)
        self.put(r, length)

    def align(self):
        if self.n:
            self.put(0, 8 - self.n)

    def bytes(self, partial=True):
        b = bytearray(self.out)
        if partial and self.n:
            b.append(self.acc & 255)
        return bytes(b)


def canon(lengths):
    """Kanonische Codes (RFC 1951) zu Längenliste; Rückgabe Liste (code,len) oder None je Symbol."""
    maxl = max(lengths) if lengths else 0
    bl = [0] * (maxl + 2)
    for l in lengths:
        if l:
            bl[l] += 1
    code = 0
    nxt = [0] * (maxl + 2)
    for b in range(1, maxl + 1):
        code = (code + bl[b - 1]) << 1
        nxt[b] = code
    res = []
    for l in lengths:
        if l:
            res.append((nxt[l], l))
            nxt[l] += 1
        else:
            res.append(None)
    return res


FIXED_LL = [8] * 144 + [9] * 112 + [7] * 24 + [8] * 8
FIXED_D = [5] * 30
LBASE = [3, 4, 5, 6, 7, 8, 9, 10, 11, 13, 15, 17, 19, 23, 27, 31, 35, 43, 51, 59, 67, 83, 99, 115, 131, 163, 195, 227, 258]
LEXT = [0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 2, 2, 2, 2, 3, 3, 3, 3, 4, 4, 4, 4, 5, 5, 5, 5, 0]
DBASE = [1, 2, 3, 4, 5, 7, 9, 13, 17, 25, 33, 49, 65, 97, 129, 193, 257, 385, 513, 769, 1025, 1537, 2049, 3073, 4097,
         6145, 8193, 12289, 16385, 24577]
DEXT = [0, 0, 0, 0, 1, 1, 2, 2, 3, 3, 4, 4, 5, 5, 6, 6, 7, 7, 8, 8, 9, 9, 10, 10, 11, 11, 12, 12, 13, 13]
CLORDER = [16, 17, 18, 0, 8, 7, 9, 6, 10, 5, 11, 4, 12, 3, 13, 2, 14, 1, 15]


def put_sym(bw, codes, sym):
    c = codes[sym] if sym < len(codes) else None
    if c is None:
        return False
    bw.huff(c[0], c[1])
    return True


def put_len(bw, lcodes, length, rnd):
    """Länge 3..258 als Symbol + Extrabits."""
    for i in range(28, -1, -1):
        if length >= LBASE[i]:
            sym = 257 + i
            if i == 28 and length != 258:
                continue
            if not put_sym(bw, lcodes, sym):
                return False
            if LEXT[i]:
                bw.put(length - LBASE[i], LEXT[i])
            return True
    return False


def put_dist(bw, dcodes, dist):
    for i in range(29, -1, -1):
        if dist >= DBASE[i]:
            if not put_sym(bw, dcodes, i):
                return False
            if DEXT[i]:
                bw.put(dist - DBASE[i], DEXT[i])
            return True
    return False


def stored_block(data, final, bad=0):
    """Gespeicherter Block; bad: 0 ok, 1 NLEN falsch."""
    bw = Bits()
    bw.put(1 if final else 0, 1)
    bw.put(0, 2)
    bw.align()
    n = len(data)
    nn = (~n) & 0xFFFF
    if bad == 1:
        nn ^= 0x0100
    return bw.bytes() + struct.pack('<HH', n, nn) + data


def fixed_block_literals(data, final, extra_syms=(), rnd=None):
    """Block mit festem Huffman: Literale, danach beliebige (sym, extrabits, nextra, dist) Einträge."""
    bw = Bits()
    bw.put(1 if final else 0, 1)
    bw.put(1, 2)
    lc = canon(FIXED_LL)
    dc = canon(FIXED_D + [5, 5])  # 32 Distanzsymbole (30,31 ungültig)
    for b in data:
        put_sym(bw, lc, b)
    for e in extra_syms:
        kind = e[0]
        if kind == 'len_dist':
            _, ln, ds = e
            put_len(bw, lc, ln, None)
            put_dist(bw, dc, ds)
        elif kind == 'rawsym':
            put_sym(bw, lc, e[1])
        elif kind == 'rawdist':
            put_sym(bw, dc, e[1])
        elif kind == 'bits':
            bw.put(e[1], e[2])
    put_sym(bw, lc, 256)
    return bw.bytes()


def dynamic_block(rnd, final=True, nsyms=40, valid=True, mode=None, ndata=None):
    """Zufälliger dynamischer Block. mode: None=zufällig; Fehlerarten werden gezielt erzeugt.
    Rückgabe (bytes, beschreibung)."""
    # Ziel: gültige Längenlisten (Kraft-Ungleichung), außer mode verlangt Verfälschung
    def valid_lengths(n, maxl=15, count=None):
        # zufälliger vollständiger Präfixcode über zufällig gewählte Symbole
        k = count or rnd.randint(2, min(n, 40))
        syms = rnd.sample(range(n), k)
        # Längen so, dass Summe 2^-l = 1
        lens = [1] * k if k == 2 else None
        # einfache Konstruktion: Halbierung
        pool = [0]
        # Start mit einem Blatt der Tiefe 0, spalte zufällig bis k Blätter
        leaves = [0]
        while len(leaves) < k:
            i = rnd.randrange(len(leaves))
            d = leaves.pop(i)
            if d + 1 > maxl:
                leaves.append(d)
                break
            leaves += [d + 1, d + 1]
        out = [0] * n
        for s, d in zip(syms, leaves):
            out[s] = max(d, 1)
        return out

    mode = mode or rnd.choice(['ok'] * 6 + ['oversub_ll', 'incomplete_ll', 'oversub_cl', 'incomplete_cl', 'norep', 'toomany',
                                              'noeob', 'rep_over', 'dist_over', 'dist_inc', 'single_dist', 'nodist'])
    nlen = rnd.randint(257, 286)
    ndist = rnd.randint(1, 30)
    ll = valid_lengths(nlen, count=rnd.randint(2, min(nlen, 40)))
    if ll[256] == 0:
        # EOB-Symbol sicherstellen: ein anderes Symbol abgeben
        used = [i for i, v in enumerate(ll) if v]
        ll[256] = ll[used[0]]
        ll[used[0]] = 0 if len([x for x in ll if x]) > 2 else ll[used[0]]
        # ggf. wieder vollständig machen
        if sum(2.0 ** -v for v in ll if v) != 1.0:
            ll = valid_lengths(nlen, count=rnd.randint(2, 20))
            if ll[256] == 0:
                ll[256] = 1
                for i in range(nlen):
                    if i != 256:
                        ll[i] = 0
                ll[0] = 1
    dl = valid_lengths(ndist, count=rnd.randint(1, min(ndist, 10)))
    if sum(1 for v in dl if v) == 1:
        dl = [0] * ndist
        dl[rnd.randrange(ndist)] = 1
    if mode == 'oversub_ll':
        ll = [v if v else 0 for v in ll]
        ll[0] = 1
        ll[1] = 1
        ll[2] = 1
    elif mode == 'incomplete_ll':
        ll = [0] * nlen
        ll[256] = 2
        ll[65] = 3
        ll[66] = 3
    elif mode == 'dist_over':
        dl = [0] * ndist
        for i in range(min(3, ndist)):
            dl[i] = 1
    elif mode == 'dist_inc':
        dl = [0] * ndist
        dl[0] = 2
        if ndist > 1:
            dl[1] = 3
    elif mode == 'single_dist':
        dl = [0] * ndist
        dl[0] = 1
    elif mode == 'nodist':
        dl = [0] * ndist
        dl[0] = 0
    elif mode == 'noeob':
        ll[256] = 0
    if mode == 'toomany':
        nlen_hdr = rnd.choice([287, 288, 290, 300])
        ndist_hdr = rnd.choice([31, 32])
        while len(ll) < nlen_hdr:
            ll.append(0)
        while len(dl) < ndist_hdr:
            dl.append(0)
        nlen, ndist = nlen_hdr, ndist_hdr
    allv = ll[:nlen] + dl[:ndist]
    # Längen mit Lauflängencodes 16/17/18 kodieren
    items = []
    i = 0
    while i < len(allv):
        v = allv[i]
        run = 1
        while i + run < len(allv) and allv[i + run] == v:
            run += 1
        if v == 0 and run >= 3 and rnd.random() < 0.8:
            r = min(run, 138)
            if r >= 11:
                items.append((18, r - 11, 7))
            else:
                items.append((17, r - 3, 3))
            i += r
        elif v != 0 and run >= 4 and i > 0 and allv[i - 1] == v and rnd.random() < 0.8:
            r = min(run, 6)
            items.append((16, r - 3, 2))
            i += r
        else:
            items.append((v, 0, 0))
            i += 1
    if mode == 'norep':
        items = [(16, 0, 2)] + items
    if mode == 'rep_over':
        items = items + [(18, 127, 7), (18, 127, 7)]
    # Codelängen-Code über benutzte Symbole
    used = sorted(set(it[0] for it in items))
    if len(used) == 1:
        used.append((used[0] + 1) % 19)
    cl = [0] * 19
    # vollständigen Code mit Tiefen bauen
    leaves = [0]
    while len(leaves) < len(used):
        i = rnd.randrange(len(leaves))
        d = leaves.pop(i)
        leaves += [d + 1, d + 1]
    leaves.sort()
    order = used[:]
    rnd.shuffle(order)
    for s, d in zip(order, leaves):
        cl[s] = min(max(d, 1), 7)
    if mode == 'oversub_cl':
        cl = [0] * 19
        for s in used[:3]:
            cl[s] = 1
        if len(used) < 3:
            cl[18] = 1
            cl[17] = 1
            cl[0] = 1
    elif mode == 'incomplete_cl':
        cl = [0] * 19
        for s in used:
            cl[s] = 3
        if len(used) <= 1:
            cl[0] = 3
            cl[1] = 3
    ccodes = canon(cl)
    nclen = 19
    while nclen > 4 and cl[CLORDER[nclen - 1]] == 0:
        nclen -= 1
    bw = Bits()
    bw.put(1 if final else 0, 1)
    bw.put(2, 2)
    bw.put(nlen - 257 if nlen >= 257 else 0, 5)
    bw.put(ndist - 1, 5)
    bw.put(nclen - 4, 4)
    for k in range(nclen):
        bw.put(cl[CLORDER[k]], 3)
    for sym, ev, eb in items:
        if not put_sym(bw, ccodes, sym):
            bw.put(0, 1)
        if eb:
            bw.put(ev, eb)
    lcodes = canon(ll[:nlen]) if nlen <= len(ll) else canon(ll)
    dcodes = canon(dl[:ndist])
    # Nutzdaten: zufällige Symbole des definierten Codes
    lsyms = [s for s, c in enumerate(lcodes) if c is not None and s != 256]
    n = ndata if ndata is not None else rnd.randint(0, nsyms)
    produced = 0
    for _ in range(n):
        s = rnd.choice(lsyms) if lsyms else 256
        if s < 256:
            put_sym(bw, lcodes, s)
            produced += 1
        elif s <= 285:
            idx = s - 257
            put_sym(bw, lcodes, s)
            if LEXT[idx]:
                bw.put(rnd.randrange(1 << LEXT[idx]), LEXT[idx])
            ds = [d for d, c in enumerate(dcodes) if c is not None]
            if ds:
                d = rnd.choice(ds)
                put_sym(bw, dcodes, d)
                if d < 30 and DEXT[d]:
                    bw.put(rnd.randrange(1 << DEXT[d]), DEXT[d])
            else:
                bw.put(rnd.randrange(4), 2)
        else:
            put_sym(bw, lcodes, s)
    if lcodes[256] is not None:
        put_sym(bw, lcodes, 256)
    return bw.bytes(), mode


def deflate_zlib(data, level=6, strategy=0, memlevel=8, wbits=-15):
    c = zlib.compressobj(level, zlib.DEFLATED, wbits, memlevel, strategy)
    return c.compress(data) + c.flush()


def deflate_flush_variants(data, rnd):
    """Deflate mit Z_SYNC_FLUSH/Z_FULL_FLUSH zwischen Teilen (mehrere Blöcke, leere gespeicherte Blöcke)."""
    c = zlib.compressobj(rnd.choice([1, 6, 9]), zlib.DEFLATED, -15, 8, rnd.choice([0, 1, 2, 3, 4]))
    out = b''
    pos = 0
    while pos < len(data):
        n = rnd.randint(1, max(1, len(data) // 2 + 1))
        out += c.compress(data[pos:pos + n])
        out += c.flush(rnd.choice([zlib.Z_SYNC_FLUSH, zlib.Z_FULL_FLUSH, zlib.Z_SYNC_FLUSH]))
        pos += n
    out += c.flush()
    return out


def le16(v):
    return struct.pack('<H', v & 0xFFFF)


def le32(v):
    return struct.pack('<I', v & 0xFFFFFFFF)


def le64(v):
    return struct.pack('<Q', v & 0xFFFFFFFFFFFFFFFF)


class Entry:
    def __init__(self, name, data, method=8, raw=None, usize=None, csize=None, crc=None, extra=b'', cextra=b'',
                 comment=b'', flags=0):
        self.name = name
        self.data = data
        self.method = method
        self.raw = raw  # fertige Rohbytes (Deflate-Strom oder gespeichert); sonst aus data berechnet
        self.usize = usize
        self.csize = csize
        self.crc = crc
        self.extra = extra
        self.cextra = cextra
        self.comment = comment
        self.flags = flags


def build_zip(entries, comment=b'', zip64_trailer=False, cd_offset_delta=0, count_delta=0, size_delta=0,
              prefix=b'', method_override=None, lie_sizes=None, eocd_comment_len=None):
    """Baut ein Archiv. Rückgabe bytes. Verfälschungsparameter ändern nur die Trailer-Felder."""
    out = bytearray(prefix)
    cd = bytearray()
    for e in entries:
        raw = e.raw
        if raw is None:
            if e.method == 0:
                raw = e.data
            else:
                raw = deflate_zlib(e.data)
        usize = len(e.data) if e.usize is None else e.usize
        csize = len(raw) if e.csize is None else e.csize
        crc = zlib.crc32(e.data) & 0xFFFFFFFF if e.crc is None else e.crc
        off = len(out)
        name = e.name
        out += b'PK\x03\x04' + le16(20) + le16(e.flags) + le16(e.method) + le16(0) + le16(0x21) + le32(crc) + le32(csize) \
            + le32(usize) + le16(len(name)) + le16(len(e.extra)) + name + e.extra + raw
        cd += b'PK\x01\x02' + le16(20) + le16(20) + le16(e.flags) + le16(e.method) + le16(0) + le16(0x21) + le32(crc) \
            + le32(csize) + le32(usize) + le16(len(name)) + le16(len(e.cextra)) + le16(len(e.comment)) + le16(0) + le16(0) \
            + le32(0) + le32(off - len(prefix) if False else off) + name + e.cextra + e.comment
    cd_off = len(out)
    out += cd
    n = len(entries)
    if zip64_trailer:
        z64_off = len(out)
        out += b'PK\x06\x06' + le64(44) + le16(45) + le16(45) + le32(0) + le32(0) + le64(n + count_delta) + le64(n + count_delta) \
            + le64(len(cd) + size_delta) + le64(cd_off + cd_offset_delta)
        out += b'PK\x06\x07' + le32(0) + le64(z64_off) + le32(1)
    cl = len(comment) if eocd_comment_len is None else eocd_comment_len
    out += b'PK\x05\x06' + le16(0) + le16(0) + le16(min(n + count_delta, 0xFFFF)) + le16(min(n + count_delta, 0xFFFF)) \
        + le32(len(cd) + size_delta) + le32(cd_off + cd_offset_delta) + le16(cl) + comment
    return bytes(out)


def mutate(z, rnd):
    """Zufällige Verfälschung eines fertigen Archivs. Rückgabe (bytes, kennung)."""
    z = bytearray(z)
    k = rnd.choice(['trunc', 'trunc_tail', 'flip', 'flip_cd', 'flip_eocd', 'junk_prefix', 'junk_suffix', 'cut_front',
                    'zero_eocd', 'patch16', 'patch32', 'dup_eocd', 'big_comment'])
    n = len(z)
    if n == 0:
        return bytes(z), 'empty'
    if k == 'trunc':
        z = z[:rnd.randrange(n)]
    elif k == 'trunc_tail':
        z = z[:max(0, n - rnd.randint(1, 30))]
    elif k == 'flip':
        for _ in range(rnd.randint(1, 4)):
            z[rnd.randrange(n)] ^= 1 << rnd.randrange(8)
    elif k == 'flip_cd':
        lo = max(0, n - 120)
        for _ in range(rnd.randint(1, 3)):
            z[rnd.randrange(lo, n)] ^= 1 << rnd.randrange(8)
    elif k == 'flip_eocd':
        lo = max(0, n - 22)
        z[rnd.randrange(lo, n)] ^= 1 << rnd.randrange(8)
    elif k == 'junk_prefix':
        z = bytearray(bytes(rnd.randrange(256) for _ in range(rnd.randint(1, 3000)))) + z
    elif k == 'junk_suffix':
        z = z + bytes(rnd.randrange(256) for _ in range(rnd.randint(1, 3000)))
    elif k == 'cut_front':
        z = z[rnd.randrange(n):]
    elif k == 'zero_eocd':
        i = bytes(z).rfind(b'PK\x05\x06')
        if i >= 0:
            z[i + 3] = 0
    elif k == 'patch16':
        i = rnd.randrange(max(1, n - 1))
        z[i:i + 2] = le16(rnd.choice([0, 1, 0xFFFF, 0x8000, rnd.randrange(65536)]))
    elif k == 'patch32':
        i = rnd.randrange(max(1, n - 3))
        z[i:i + 4] = le32(rnd.choice([0, 1, 0xFFFFFFFF, 0x80000000, rnd.randrange(1 << 32)]))
    elif k == 'dup_eocd':
        i = bytes(z).rfind(b'PK\x05\x06')
        if i >= 0:
            z = z + z[i:]
    elif k == 'big_comment':
        i = bytes(z).rfind(b'PK\x05\x06')
        if i >= 0 and i + 22 <= len(z):
            cl = rnd.choice([100, 2047, 2048, 2049, 4096, 40000, 65535, 70000])
            z[i + 20:i + 22] = le16(min(cl, 65535))
            z = z[:i + 22] + bytes(rnd.randrange(256) for _ in range(cl))
    return bytes(z), k


def hand_dyn(ll, dl, body=None, items=None, final=True):
    """Dynamischer Block mit vorgegebenen Längenlisten (k2e2: gezielte Randfälle). items = (Symbol, Extrawert, Extrabits) der Längenkodierung,
    sonst eine Länge je Eintrag. body(bw, lcodes, dcodes) schreibt die Nutzdaten."""
    allv = list(ll) + list(dl)
    if items is None:
        items = [(v, 0, 0) for v in allv]
    used = sorted(set(it[0] for it in items))
    if len(used) == 1:
        used.append((used[0] + 1) % 19)
    leaves = [0]
    while len(leaves) < len(used):
        d = leaves.pop(0)
        leaves += [d + 1, d + 1]
    cl = [0] * 19
    for sym, d in zip(used, sorted(leaves)):
        cl[sym] = max(d, 1)
    ccodes = canon(cl)
    nclen = 19
    while nclen > 4 and cl[CLORDER[nclen - 1]] == 0:
        nclen -= 1
    bw = Bits()
    bw.put(1 if final else 0, 1)
    bw.put(2, 2)
    bw.put(len(ll) - 257, 5)
    bw.put(len(dl) - 1, 5)
    bw.put(nclen - 4, 4)
    for k in range(nclen):
        bw.put(cl[CLORDER[k]], 3)
    for sym, ev, eb in items:
        put_sym(bw, ccodes, sym)
        if eb:
            bw.put(ev, eb)
    if body:
        body(bw, canon(list(ll)), canon(list(dl)))
    return bw.bytes()


def hand_streams():
    """Gezielte Deflate-Ströme für Inflate-Zweige, die Zufallsblöcke kaum treffen (Name, Bytes)."""
    out = []
    # leerer Codelängencode: jede Länge ist ein Symbol 0 mit 1 Bit, danach fehlt das Endesymbol
    bw = Bits()
    bw.put(1, 1)
    bw.put(2, 2)
    bw.put(0, 5)
    bw.put(0, 5)
    bw.put(0, 4)
    bw.put(0, 12)
    bw.put(0, 258)
    bw.put(0xA5, 8)
    out.append(('cl_none', bw.bytes()))
    # Literal/Länge-Code nur mit Endesymbol (1 Bit, unvollständig erlaubt): Bit 1 ist unbelegt
    ll = [0] * 257
    ll[256] = 1
    for nm, bit in (('ll_inc_bad', 1), ('ll_inc_eob', 0)):
        out.append((nm, hand_dyn(ll, [1], lambda bw, lc, dc, b=bit: bw.put(b, 1))))
    # Distanzcode mit einem Symbol (unvollständig erlaubt): Bit 1 ist unbelegt; Variante gültig; leerer Distanzcode
    ll2 = [0] * 258
    ll2[65], ll2[256], ll2[257] = 1, 2, 2

    def lit_len_dist(dbit):
        def f(bw, lc, dc):
            put_sym(bw, lc, 65)
            put_sym(bw, lc, 257)
            if dbit is not None:
                bw.put(dbit, 1)
            put_sym(bw, lc, 256)
        return f
    out.append(('d_inc_bad', hand_dyn(ll2, [1], lit_len_dist(1))))
    out.append(('d_inc_ok', hand_dyn(ll2, [1], lit_len_dist(0))))
    out.append(('d_none', hand_dyn(ll2, [0], lit_len_dist(1))))
    # fester Code: Distanzsymbol 30 und 31 nach Längensymbol
    for ds in (30, 31):
        out.append(('fixed_dist%d' % ds, fixed_block_literals(b'A', True, [('rawsym', 257), ('rawdist', ds)])))
    # Wiederholcode 16 ganz am Anfang
    ll3 = [0] * 257
    ll3[256] = 1
    ll3[0] = 1
    out.append(('rep16_first', hand_dyn(ll3, [1, 1], None, items=[(16, 0, 2)] + [(v, 0, 0) for v in ll3 + [1, 1]])))
    # alle Wiederholcodes 16/17/18 (jede Abschneidestelle wird später durchlaufen)
    l4 = [0] * 65 + [3] * 7 + [0] * 184 + [3]
    items = [(17, 7, 3), (18, 44 - 11 + 11 - 11, 7), (3, 0, 0), (16, 3, 2), (18, 127, 7), (18, 35, 7), (3, 0, 0), (1, 0, 0), (1, 0, 0), (0, 0, 0), (0, 0, 0)]
    # 65 Nullen = 17 (3+7=10) + 18 (11+44=55); Werte vorn: 18 -> 11 + 44 = 55 (Extra 44)
    items[1] = (18, 44, 7)
    out.append(('rep_all', hand_dyn(l4, [1, 1, 0, 0], lambda bw, lc, dc: [put_sym(bw, lc, 65), put_sym(bw, lc, 68), put_sym(bw, lc, 256)], items=items)))
    # Längen- und Distanzextrabits (lange Literalfolge, damit die Distanz zulässig ist)
    l5 = [0] * 274
    l5[65], l5[256], l5[273] = 1, 2, 2
    d5 = [0] * 21
    d5[0] = d5[20] = 1

    def ext(bw, lc, dc):
        for _ in range(1400):
            put_sym(bw, lc, 65)
        put_sym(bw, lc, 273)
        bw.put(5, 3)
        put_sym(bw, dc, 20)
        bw.put(300, 9)
        put_sym(bw, lc, 256)
    out.append(('ext', hand_dyn(l5, d5, ext)))
    # k2e2: Blocktyp 3, zu viele Längen-/Distanzcodes (nlen 287, ndist 31)
    bw = Bits(); bw.put(1, 1); bw.put(3, 2); bw.put(0, 40)
    out.append(('type3', bw.bytes()))
    for nm, nl, nd in (('nlen287', 30, 0), ('ndist31', 0, 30)):
        bw = Bits(); bw.put(1, 1); bw.put(2, 2); bw.put(nl, 5); bw.put(nd, 5); bw.put(0, 4); bw.put(0, 40)
        out.append((nm, bw.bytes()))
    # Bitversatz: Wiederholcode 16 und Längenextrabits knapp vor dem Ende eines Bytes (Abschneidestelle zwischen Code und Extrabits)
    for k in range(1, 8):
        lk = [3] * k + [0] * (65 - k) + [3] * 7 + [0] * 184 + [3]
        itk = [(3, 0, 0)] * k + [(17, 7, 3), (18, 44 - k, 7), (3, 0, 0), (16, 3, 2), (18, 127, 7), (18, 35, 7), (3, 0, 0), (1, 0, 0), (1, 0, 0), (0, 0, 0), (0, 0, 0)]
        out.append(('rep_pad%d' % k, hand_dyn(lk, [1, 1, 0, 0], lambda bw, lc, dc: [put_sym(bw, lc, 65), put_sym(bw, lc, 68), put_sym(bw, lc, 256)], items=itk)))

        def ext2(bw, lc, dc, k=k):
            for _ in range(1400 + k):
                put_sym(bw, lc, 65)
            put_sym(bw, lc, 273)
            bw.put(5, 3)
            put_sym(bw, dc, 20)
            bw.put(300, 9)
            put_sym(bw, lc, 256)
        out.append(('ext_pad%d' % k, hand_dyn(l5, d5, ext2)))
    # Wiederholung ueber die Gesamtzahl der Laengen hinaus (have + copy > nlen + ndist)
    out.append(('rep_over', hand_dyn([0] * 257, [1], None, items=[(18, 127, 7), (18, 127, 7)])))
    out.append(('rep_over17', hand_dyn([0] * 257, [1], None, items=[(18, 127, 7), (18, 120, 7), (17, 7, 3)])))
    out.append(('stored2', stored_block(b'hello', False, 0) + stored_block(b'world', True, 0)))
    return out
