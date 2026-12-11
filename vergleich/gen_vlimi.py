#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-2.0-or-later
# Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
# Generator für drv_vlimi (w8b: Volkslogger + IMI). Argument N = Grundzahl; je Befehl werden mindestens 250 Fälle erzeugt.
# Format je Zeile: <befehl> <arg>...; Argumente Hex ("-" = leer) oder Dezimal. Keine Tabs.
# Erzeugt NIE: pressure2altitude(0) (UB: inf nach long), Original-UB, uneinheitliche bfv-Wechsel in einem Flug (zweiter Durchlauf
# im Original liest dann über den Puffer), Datumswerte außerhalb des Plausiblen (BrokenDateTime-Arithmetik).
import random, sys, os
R = random.Random(20261201)
N = int(sys.argv[1]) if len(sys.argv) > 1 else 2000
HIGH = os.environ.get("VLIMI_HIGH", "0") == "1"   # Bytes >= 0x80 in Texten (Mac signed / Android unsigned)

def h(b):
    b = bytes(b)
    return b.hex() if b else "-"

def crc16(data, crc=0xffff):
    for b in data:
        crc ^= b << 8
        for _ in range(8):
            crc = ((crc << 1) ^ 0x1021) & 0xffff if crc & 0x8000 else (crc << 1) & 0xffff
    return crc

def cnt(n):
    return max(250, n)

lines = []
def emit(*a):
    lines.append(" ".join(str(x) for x in a))

def rbytes(n):
    return bytes(R.randrange(256) for _ in range(n))

def text(maxlen, high=None):
    """Text mit IGC-gültigen und ungültigen Zeichen."""
    if high is None:
        high = HIGH
    n = R.randrange(0, maxlen + 1)
    pool = "ABCXYZabcxyz0123456789 .-/:()+#%&'\"=;<>?@[]_`{|}!$*,~\\^\t\r\n"
    s = bytes(ord(R.choice(pool)) for _ in range(n))
    if high and R.random() < 0.3 and n:
        s = bytes((c if R.random() < 0.7 else R.randrange(0x80, 0x100)) for c in s)
    return s

# ---------------- CRC ----------------
emit("crctab")
emit("crc", h(b"123456789"), 65535)
emit("crc", h(b"123456789"), 0)
emit("crc", "-", 65535)
for i in range(cnt(N)):
    n = R.choice([0, 1, 2, 3, 7, 8, 16, 255, 256, 1000, R.randrange(0, 300)])
    d = rbytes(n)
    init = R.choice([0xffff, 0, 1, 0x8000, 0x1021, R.randrange(65536)])
    emit("crc", h(d), init)
for i in range(cnt(N)):
    n = R.choice([0, 1, 2, 3, 12, 14, 255, R.randrange(0, 300)])
    emit("icrc", h(rbytes(n)))
# Prüfsumme 0xFF -> 0xAA: gezielt Folgen, deren XOR 0xFF ergibt
for i in range(cnt(300)):
    k = R.randrange(1, 12)
    d = bytearray(rbytes(k))
    x = 0
    for b in d: x ^= b
    d.append(x ^ 0xFF)
    emit("icrc", h(d))

# ---------------- G-Record ----------------
for i in range(cnt(N)):
    n = R.choice([0, 1, 2, 3, 4, 5, 6, 53, 54, 55, 56, 57, 107, 108, 109, 110, 161, 162, 163, 216, 217, 220, R.randrange(0, 700)])
    emit("grec", h(rbytes(n)))
for n in range(0, 60 * 5):
    emit("grec", h(bytes([0xff] * n)))

# ---------------- Util / vlapihlp ----------------
for i in range(cnt(300)):
    s = text(R.choice([0, 3, 10, 60, 120]), high=HIGH)
    if R.random() < 0.15 and s:
        s = s + b"\x00" + text(5)
    emit("igcf", h(s))
for i in range(cnt(300)):
    emit("w2s", R.choice([0, 1, 35, 36, 1295, 1296, 46655, 46656, 65535, 65536, 2**32 - 1, R.randrange(0, 2**32)]))
for i in range(cnt(300)):
    emit("p2a", R.choice([1, 2, 100, 910, 911, 2048, 4095, 4096, 4097, 65535, 2**20, 2**31, 2**32 - 1, R.randrange(1, 4096), R.randrange(1, 4096)]))
for i in range(cnt(300)):
    s = text(R.choice([0, 3, 8, 40]), high=HIGH)
    s = s.replace(b"\x00", b"a")
    if R.random() < 0.1: s += b"\x00" + b"xyz"
    emit(R.choice(["cpad", "cpadup"]), h(s), R.choice([0, 1, 2, 3, 5, 8, 16, 32, 64]))
for i in range(cnt(300)):
    s = text(R.choice([0, 3, 8, 40]), high=HIGH)
    if R.random() < 0.5: s = s.replace(b"\x00", b"a")
    emit("cterm", h(s), R.choice([0, 1, 2, 3, 5, 8, 16, 32, 64]))

# ---------------- IMI-Nachrichtenparser ----------------
def imi_msg(sn=None, mid=None, p1=None, p2=None, p3=None, payload=None, crc_bad=False, size_off=0):
    sn = R.randrange(65536) if sn is None else sn
    mid = R.randrange(256) if mid is None else mid
    p1 = R.randrange(256) if p1 is None else p1
    p2 = R.randrange(65536) if p2 is None else p2
    p3 = R.randrange(65536) if p3 is None else p3
    if payload is None:
        payload = rbytes(R.choice([0, 1, 2, 5, 16, 100, R.randrange(0, 300), 2047, 2048]))
    hdr = bytes([sn & 255, sn >> 8, mid, p1, p2 & 255, p2 >> 8, p3 & 255, p3 >> 8])
    ps = (len(payload) + size_off) & 0xffff
    body = hdr + bytes([ps & 255, ps >> 8]) + payload
    c = crc16(body)
    if crc_bad:
        c ^= 1 << R.randrange(16)
    return b"EX" + body + bytes([c >> 8, c & 255])

def chunks(data):
    r = R.random()
    if r < 0.35:
        return [data]
    if r < 0.55:
        return [bytes([b]) for b in data]
    out = []; i = 0
    while i < len(data):
        k = R.randrange(1, 40)
        out.append(data[i:i + k]); i += k
    return out

for i in range(cnt(N)):
    parts = []
    for _ in range(R.choice([1, 1, 1, 2, 3])):
        k = R.random()
        if k < 0.45:
            m = imi_msg()
        elif k < 0.6:
            m = imi_msg(crc_bad=True)
        elif k < 0.7:
            m = imi_msg(size_off=R.choice([1, -1, 2, 7]))
        elif k < 0.78:
            m = imi_msg(payload=rbytes(R.choice([2049, 2050, 2100, 3000, 5000])))
        elif k < 0.86:
            m = b"EX" + rbytes(R.randrange(0, 20))
        elif k < 0.93:
            m = rbytes(R.randrange(0, 30))
        else:
            m = b"E" * R.randrange(1, 4) + imi_msg()[:R.randrange(1, 14)]
        if R.random() < 0.3:
            m = rbytes(R.randrange(1, 6)) + m
        parts.append(m)
    data = b"".join(parts)
    cs = chunks(data)
    if len(cs) > 150:
        cs = [data]
    emit("imsg", ",".join(h(c) if c else "-" for c in cs) or "-")

# ---------------- Volkslogger: Flug-Speicherauszug ----------------
def vrb(unter, data):
    return bytes([0x20, 3 + len(data), unter]) + bytes(data)

def vrt(dt, unter, data):
    return bytes([0x00, 4 + len(data), dt, unter]) + bytes(data)

def var_rec(unter, data):
    return R.choice([vrb(unter, data), vrt(R.randrange(0, 4), unter, data)])

def fixed(n, s):
    s = s[:n - 1]
    return s + b"\x00" * (n - len(s)) if R.random() < 0.7 else s + bytes(R.choice([0, 0x41, 0x20]) for _ in range(n - len(s)))

def bcd(x):
    return ((x // 10) << 4) | (x % 10)

def dim(y, m):
    return [31, 29 if (y % 4 == 0 and (y % 100 != 0 or y % 400 == 0)) else 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31][m - 1]

def tnd(rel=None, t=None, y=None, m=None, d=None):
    rel = R.choice([0, 0, 1, 5, 200]) if rel is None else rel
    t = R.choice([0, 1, 3599, 3600, 43200, 86399, 86390, R.randrange(86400), R.randrange(86400)]) if t is None else t
    if y is None:
        y = R.choice([R.randrange(1990, 2000), R.randrange(2000, 2080), 2000, 2024, 2023, 1999, 2079])
    if m is None:
        m = R.choice([1, 2, 3, 12, R.randrange(1, 13)])
    if d is None:
        d = R.choice([1, 2, 28, dim(y, m), R.randrange(1, dim(y, m) + 1)])
    return bytes([0xA0, rel, t >> 16, (t >> 8) & 255, t & 255, bcd(y % 100), bcd(m), bcd(d)])

def packed_wp():
    name = bytes(R.choice(b"ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789 -/") for _ in range(R.randrange(0, 7)))
    name = (name + b"\x00" * 6)[:6]
    if R.random() < 0.15: name = bytes(R.randrange(1, 256) if HIGH else R.randrange(1, 128) for _ in range(6))
    typ = R.randrange(0, 128) | (R.choice([0, 0x80]))
    lat = R.choice([0, 1, 5400000, 5400001, 2**23 - 1, R.randrange(0, 5400000)])
    lon = R.choice([0, 1, 10800000, 10800001, 2**24 - 1, R.randrange(0, 10800000)])
    b7 = ((lat >> 16) & 0x7f) | R.choice([0, 0x80])
    return name + bytes([typ, b7, (lat >> 8) & 255, lat & 255, lon >> 16, (lon >> 8) & 255, lon & 255])

def pos_rec(bfv, valid=None, press=None, dt=None, poc=False):
    valid = R.random() < 0.8 if valid is None else valid
    press = (R.choice([1, 2, 100, 2000, 4095, R.randrange(1, 4096), R.randrange(1, 4096)])) if press is None else press
    dt = R.choice([0, 1, 1, 2, 5, 10, 59, 60, 100, 127, R.randrange(0, 128)]) if dt is None else dt
    b0 = (0xE0 if poc else 0x80) | (0x10 if valid else 0) | (press >> 8)
    b1 = press & 255
    hdop = R.randrange(16)
    galt = R.randrange(0, 1024)
    if not poc:
        lat = R.choice([0, 1, 5400000, 2**23 - 1, R.randrange(0, 5400000), R.randrange(0, 5400000)])
        lon = R.choice([0, 1, 10800000, 2**24 - 1, R.randrange(0, 10800000), R.randrange(0, 10800000)])
        rec = bytes([b0, b1, dt, ((lat >> 16) & 0x7f) | R.choice([0, 0x80]), (lat >> 8) & 255, lat & 255,
                     lon >> 16, (lon >> 8) & 255, lon & 255, ((galt >> 4) & 0x70) | hdop | R.choice([0, 0x80]), galt & 255])
        if bfv == 1:
            rec += bytes([R.randrange(256)])
        return rec
    dlat = R.choice([0, 1, 2047, R.randrange(0, 2048)])
    dlon = R.choice([0, 1, 2047, R.randrange(0, 2048)])
    return bytes([b0, b1, dt, ((dlat >> 8) & 7) | ((dlon >> 5) & 0x78) | R.choice([0, 0x80]), dlat & 255, dlon & 255,
                  ((galt >> 4) & 0x70) | hdop | R.choice([0, 0x80]), galt & 255, R.randrange(256)])

def end_rec():
    return bytes([0x60]) + rbytes(40)

def hdr_rec():
    b = bytes([R.randrange(256), R.randrange(256), R.randrange(256), R.randrange(256), R.randrange(256), R.randrange(256), R.randrange(256)])
    return var_rec(0x50, b)

def gen_flight(allow_bad=True):
    bfv = R.choice([0, 1])
    b = bytearray()
    b += bytes([0x40 | bfv])
    plt_total = 0
    recs = []
    recs.append(hdr_rec())   # ohne HDR bleibt IGCHEADER.A im Original unbelegt (UB), daher immer
    for u in R.sample([1, 2, 3, 4], R.choice([0, 1, 1, 2])):
        s = text(R.choice([5, 19, 38]))
        s = s[:78 - plt_total] if True else s
        plt_total += len(s) + 1
        if plt_total >= 78: break
        recs.append(var_rec(u, fixed(40, s)))
    for u in (5, 6, 7, 8):
        if R.random() < 0.6:
            recs.append(var_rec(u, fixed(50, text(R.choice([3, 20, 48])))))
    if R.random() < 0.5: recs.append(var_rec(0x09, bytes([R.choice([0, 4, 8, 127, 128, 200, 252, 255, R.randrange(256)])])))
    if R.random() < 0.7:
        ntp = R.choice([0, 1, 2, 3, 5, 12, 13, 20, 255])
        recs.append(var_rec(0x10, bytes([ntp])))
        if R.random() < 0.8: recs.append(var_rec(0x12, bytes([R.choice([0, 1, 39, 99]), R.randrange(256)])))
        if R.random() < 0.6: recs.append(var_rec(0x11, bytes([R.choice([0, 0, 31, 32, 255, R.randrange(256)]), R.choice([0, 12, 13, 255, R.randrange(256)]), R.choice([0, 99, 100, 255, R.randrange(256)])])))
        for u in R.sample([0x20, 0x21, 0x22, 0x23] + list(range(0x31, 0x3d)), R.randrange(0, 12)):
            recs.append(var_rec(u, packed_wp()))
    if R.random() < 0.2: recs.append(var_rec(R.choice([0x70, 0x13, 0x30, 0x55]), rbytes(R.randrange(0, 5))))
    R.shuffle(recs)
    for r in recs: b += r
    b += tnd()
    npos = R.choice([0, 1, 2, 5, 20, R.randrange(0, 60)])
    first = True
    for _ in range(npos):
        k = R.random()
        if k < 0.08:
            b += var_rec(R.choice([0x60, 0x61]), rbytes(R.randrange(0, 3)))
        elif k < 0.12:
            b += bytes([0xC0])
        elif k < 0.15:
            b += bytes([0x40 | bfv])
        elif k < 0.18:
            b += tnd(rel=R.randrange(0, 40), t=R.randrange(86400))
        elif first or bfv == 0 or k < 0.6:
            b += pos_rec(bfv)
        else:
            b += pos_rec(bfv, poc=True)
        first = False
    r = R.random()
    if r < 0.1:
        b += bytes([R.choice([0x80, 0xE0]), 1, 0x80 | R.randrange(128)]) + rbytes(R.randrange(0, 8))  # Ende per Zeitbyte Bit 7 (kein END)
    elif r < 0.15 and False:
        pass
    else:
        b += end_rec()
    return bytes(b), bfv

def corrupt(b, bfv):
    k = R.random()
    b = bytearray(b)
    if k < 0.3 and len(b) > 2:
        return bytes(b[:R.randrange(1, len(b))])
    if k < 0.4:
        b[0] = 0x42  # bfv = 2
        return bytes(b)
    if k < 0.5:
        return bytes([0x20, 0, 0x01]) + bytes(b)  # VRB mit Länge 0
    if k < 0.6:
        return bytes(b) + b""  # unverändert
    if k < 0.7:
        i = R.randrange(len(b)); b[i] = R.randrange(256)
        return bytes(b) if False else bytes(b[:max(1, i + 1)])
    if k < 0.8:
        return bytes([0xA0]) + rbytes(R.randrange(0, 6))   # TND zu kurz
    if k < 0.9:
        return bytes([0x40, 0x80, 0x01, 0x00])             # POS zu kurz
    return b""

nf = cnt(N * 2)
for i in range(nf):
    b, bfv = gen_flight()
    if R.random() < 0.15:
        b = corrupt(b, bfv)
    emit("vlconv", h(b), R.choice([0, 1]))
# alle Präfixe einiger Flüge: Abschneiden mitten in jedem Satz (Längenprüfungen von vlconv)
for _k in range(4):
    b, bfv = gen_flight()
    for _n in range(0, min(len(b), 500)):
        emit("vlconv", h(b[:_n]), _n & 1)

# mut3 (vl_vlconv.rs:382): Fuellbyte 0xff hinter den Daten (Betrieb: read_bulk) - ein hinter dem Ende gelesenes Bit 7 wuerde sonst als Ende-Kennung gelten
for _k in range(4):
    b, bfv = gen_flight()
    for _n in range(0, min(len(b), 300)):
        emit("vlconv", h(b[:_n]), 2 + (_n & 1))
# VRB/VRT-Satz mit abgeschnittenen Nutzdaten (Längenprüfungen je Untertyp von vlconv)
for _bfv in (0, 1):
    for _vt in (0x20, 0x00):
        for _ut in range(0, 0x40):
            for _k in range(0, 5):
                emit("vlconv", h(bytes([0x40 | _bfv]) + hdr_rec() + tnd() + bytes([_vt, 6, _ut]) + rbytes(_k)), _k & 1)   # HDR zuerst: sonst ist IGCHEADER.A im Original unbelegt (UB)
# ---------------- Volkslogger: Flugliste (Verzeichnis) ----------------
def dir_flight(bfv, with_tnd=True):
    b = bytearray([0x40 | bfv])
    recs = []
    if R.random() < 0.9: recs.append(var_rec(0x50, bytes([R.randrange(256), R.randrange(256)]) + rbytes(R.randrange(0, 6))))
    for u in R.sample([1, 2, 3, 4], R.choice([0, 1, 2, 4])):
        recs.append(var_rec(u, fixed(17, text(16))))
    if R.random() < 0.7: recs.append(var_rec(7, fixed(4, text(3))))
    if R.random() < 0.7: recs.append(var_rec(6, fixed(8, text(7))))
    if R.random() < 0.4: recs.append(var_rec(0x61, b""))
    if R.random() < 0.2: recs.append(var_rec(R.choice([0x10, 0x30, 0x62]), rbytes(R.randrange(0, 4))))
    R.shuffle(recs)
    for r in recs: b += r
    if with_tnd:
        b += tnd()
    for _ in range(R.choice([0, 1, 3, 8])):
        k = R.random()
        if k < 0.5:
            b += bytes([0x80 | R.randrange(32)]) + rbytes(10 if bfv == 0 else 11)  # POS: Inhalt egal, erstes Zeitbyte wird nicht gelesen
        elif k < 0.7 and bfv == 1:
            b += bytes([0xE0, R.randrange(256), R.randrange(0, 128)]) + rbytes(6)
        elif k < 0.8:
            b += bytes([0xC0])
        else:
            b += var_rec(R.choice([0x60, 0x61]), rbytes(R.randrange(0, 3)))
    rec = R.randrange(1 << 24); t = R.choice([0, 1, 3600, 86399, R.randrange(86400)])
    b += bytes([0x60, rec >> 16, (rec >> 8) & 255, rec & 255, t >> 16, (t >> 8) & 255, t & 255])
    return bytes(b)

for i in range(cnt(N)):
    bfv = R.choice([0, 1])
    d = b"".join(dir_flight(bfv) for _ in range(R.choice([0, 1, 1, 2, 3, 5])))
    r = R.random()
    if r < 0.25:
        d += bytes([0xE0, 1, 0x80 | R.randrange(128)]) + rbytes(R.randrange(0, 3))   # Ende-Marke im POC-Zeitbyte
    elif r < 0.35 and d:
        d = d[:R.randrange(0, len(d))]
    elif r < 0.4:
        d += bytes([0x40 | R.choice([2, 3, 31])])
    elif r < 0.45:
        d += bytes([0x20, 0, 1])
    elif r < 0.5:
        d += bytes([R.choice([0xA0, 0xE0, 0x60, 0x20, 0x00])]) + rbytes(R.randrange(0, 4))
    emit("vldir", h(d))
for _k in range(3):
    d = b"".join(dir_flight(R.choice([0, 1])) for _ in range(2))
    for _n in range(0, min(len(d), 400)):
        emit("vldir", h(d[:_n]))
for _t in ([0x20, 0, 0x70, 1, 2, 3], [0x00, 0, 0, 0x70, 1, 2, 3], [0x20, 0, 0x13, 1, 2, 3], [0x00, 0, 5, 0x30, 1, 2, 3]):
    emit("vldir", h(bytes(_t)))
    emit("vldir", h(dir_flight(0) + bytes(_t)))

# ---------------- IMI IGC ----------------
def bits_set(buf, off, n, val):
    for k in range(n):
        bit = (val >> k) & 1
        i = off + k
        if bit: buf[i >> 3] |= 1 << (i & 7)
        else: buf[i >> 3] &= ~(1 << (i & 7))

def fixsum(b15):
    c = 0
    for x in b15:
        c ^= x
    return 0xAA if c == 0xFF else c

for i in range(cnt(N)):
    emit("isn", R.choice([R.randrange(0, 32768), R.randrange(32760, 32780), R.randrange(65536), 0, 1, 31, 32, 1023, 1024, 32767, 32768, 65535]))
for i in range(cnt(N)):
    emit("inames", R.choice([R.randrange(0, 6), R.randrange(0x80, 0x88), R.randrange(256), R.randrange(1 << 32)]))

def dtsec(): return R.choice([0, 1, 86399, 86400, 31622399, 31622400, 31708800, R.randrange(1 << 22), R.randrange(1 << 29), R.randrange(1 << 32), 3155760000 - 5, 3155760000 + R.randrange(100000)])

for i in range(cnt(N)):
    d = bytearray(768)
    def put16(o, v): d[o] = v & 255; d[o+1] = (v >> 8) & 255
    def put32(o, v):
        for k in range(4): d[o+k] = (v >> (8*k)) & 255
    def pstr(o, ln, fill=True):
        t = text(R.randrange(0, ln + 1))
        if R.random() < 0.15: t = t[:R.randrange(0, len(t)+1)] + b"\0" + rbytes(2)
        t = t[:ln]
        d[o:o+len(t)] = t
        if R.random() < 0.1:
            for k in range(len(t), ln): d[o+k] = R.randrange(1, 256)   # ohne Abschluss
    d[0] = R.randrange(256)
    d[1] = R.choice([0, 1, 2, 0x80, 0x81, R.randrange(256)])
    put16(2, R.choice([0, 1, 32767, 32768, R.randrange(65536)]))
    put32(4, R.randrange(1 << 32))
    d[8] = R.randrange(256); d[9] = R.randrange(256)
    d[10] = R.choice([0, 1, 2, 3, R.randrange(256)])
    d[11] = R.choice([0, 1, 2, 3, 0x80, 0x81, 0x82, 0x83, R.randrange(256)])
    put32(12, dtsec())
    pstr(16, 30)
    if R.random() < 0.6:
        d[46] = R.randrange(31); d[47] = R.randrange(12); put16(48, R.choice([1950, 1999, 2000, 2026, R.randrange(65536)]))
    elif R.random() < 0.3: d[46] = R.randrange(256); d[47] = R.randrange(256); put16(48, R.randrange(65536))
    if R.random() < 0.6:
        pstr(50, 30)
        if R.random() < 0.7: d[80] = R.randrange(31); d[81] = R.randrange(12); put16(82, R.choice([1950, 2000, R.randrange(65536)]))
    pstr(84, 20); pstr(104, 12)
    if R.random() < 0.7: pstr(116, 4)
    if R.random() < 0.7: pstr(120, 20)
    if R.random() < 0.5: pstr(140, 20)
    if R.random() < 0.5: pstr(160, 20)
    pstr(180, 30)
    put16(210, R.choice([0, 1, 9999, 10000, 65535, R.randrange(65536)]))
    d[212] = R.randrange(31); d[213] = R.randrange(12); put16(214, R.choice([0, 0, 2026, R.randrange(65536)]))
    put32(216, R.randrange(1 << 32)); put16(220, R.choice([0, 7, 999, 1000, 65535, R.randrange(65536)])); put32(224, R.randrange(1 << 32))
    nwp = R.choice([0, 1, 2, 3, 4, 8, 14, 15, 15])
    for w in range(nwp):
        base = 256 + 32 * w
        if w == 0 and R.random() < 0.5: continue
        lon = R.randrange(1 << 25); lat = R.randrange(1 << 25)
        if R.random() < 0.7:
            lon = (R.randrange(2) << 24) | (R.randrange(180) << 16) | R.randrange(60000)
            lat = (R.randrange(2) << 24) | (R.randrange(90) << 16) | R.randrange(60000)
        tmp = bytearray(d[base:base+8])
        bits_set(d, base * 8, 25, lon)
        bits_set(d, base * 8 + 32, 25, lat)
        nm = text(R.randrange(0, 13))[:12]
        d[base+8:base+8+len(nm)] = nm
        for k in range(len(nm), 12): d[base+8+k] = 0
    # Wegpunkt-Liste nach nwp beenden (wp[nwp] leer) – Byte 8.. und lat/lon null
    if nwp < 15:
        base = 256 + 32 * nwp
        for k in range(32): d[base+k] = 0
        for w in range(nwp + 1, 15):
            if R.random() < 0.5:
                b2 = 256 + 32 * w
                for k in range(32): d[b2+k] = R.randrange(256)
    emit("ihdr", h(bytes(d)), R.choice([0, 0, 1, 255]))


def mkfix(kind):
    f = bytearray(rbytes(16))
    f[0] = (f[0] & 0xF8) | kind
    if kind == 2:   # B-Satz: sinnvolle Felder
        bits_set(f, 3, 17, R.choice([0, 1, 86399, R.randrange(86400), R.randrange(1 << 17)]))
        bits_set(f, 20, 2, R.randrange(4))
        bits_set(f, 22, 10, R.choice([0, 999, 1023, R.randrange(1024)]))
        bits_set(f, 32, 25, (R.randrange(2) << 24) | (R.randrange(256) << 16) | R.randrange(65536))
        bits_set(f, 57, 25, (R.randrange(2) << 24) | (R.randrange(256) << 16) | R.randrange(65536))
        bits_set(f, 82, 14, R.choice([0, 999, 1000, 1001, R.randrange(1 << 14)]))
        bits_set(f, 96, 14, R.choice([0, 999, 1000, 1001, R.randrange(1 << 14)]))
        bits_set(f, 110, 10, R.randrange(1024))
    if kind == 4:   # E-Satz
        bits_set(f, 20, 4, R.choice([0, 1, 2, 3, 3, 3, R.randrange(16)]))
        if R.random() < 0.6:
            t = bytearray(f[3:15])
            for k in range(12):
                if R.random() < 0.4: t[k] = 0
            if (f[2] >> 4) == 3: t[0] = R.choice([0, 1, 2, 3, 4, 255]); t[1] = R.choice([0, 1, 12, 99, 255])
            f[3:15] = t
        if R.random() < 0.5:
            t = text(R.randrange(0, 13))[:12]
            f[3:15] = t + bytes(12 - len(t))
    f[15] = fixsum(f[:15])
    if R.random() < 0.08: f[15] ^= 1 << R.randrange(8)
    return bytes(f)

for i in range(cnt(N) * 2):
    k = R.choice([2, 2, 2, 3, 3, 4, 4, 5, 5, 0, 1, 6, 7])
    emit("ifix", h(mkfix(k)), R.choice([0, 0, 1]), R.choice([0, 0, 1, -1, 5]))

for i in range(cnt(N)):
    sig = bytearray(rbytes(160))
    rb = R.choice([512, 768, 1024, 0, 1, 256, 2048, R.randrange(65536)])
    sig[2] = rb & 255; sig[3] = rb >> 8
    sig[157] = R.choice([0, 0, 0, 1, 255])
    emit("isig", h(bytes(sig)), R.choice([0, 1, 12345, 32767, 65535, R.randrange(65536)]))

# ---------------- IMI Konversion ----------------
def dbl():
    k = R.random()
    if k < 0.1: return R.choice([0.0, -0.0, 0.5, -0.5, 1.0, -1.0, 90.0, -90.0, 180.0, -180.0, 179.99999, 255.99, 359.9999999])
    if k < 0.3: return R.randrange(-180, 181) + R.choice([0.0, 1/60.0, 59.999/60.0, 0.999999, 1e-9, 0.0166667])
    return R.uniform(-360.0, 360.0)
for i in range(cnt(N)):
    emit("iang", repr(dbl()))
for i in range(cnt(N)):
    emit("idt", dtsec())
for i in range(cnt(N)):
    emit("ictc", h(text(R.randrange(0, 40)) if R.random() < 0.8 else text(R.randrange(0, 10)) + b"\0" + text(5)), R.choice([1, 2, 5, 12, 13, 31]))
for i in range(cnt(N)):
    nm = bytes(x for x in text(R.randrange(0, 30)) if x != 0)
    emit("iwp", h(rbytes(32)), repr(dbl()), repr(dbl()), h(nm))
for i in range(cnt(N)):
    sh = R.choice([0, 1, 2, 3]); st = R.choice([0, 1]); fi = 0 if st else R.choice([0, 1])
    if sh == 2 and not st and not fi: sh = R.choice([0, 1, 3])   # LINE als Zwischenpunkt = assert(0) im Original
    emit("ioz", h(rbytes(32)), sh, R.choice([0, 1, 1500, 249999, 250000, 250001, R.randrange(1 << 32), R.randrange(100000)]), st, fi)

# ---------------- Volkslogger vlapi2 / DBB ----------------
def nzname(n, hi=False):
    b = bytes(x for x in text(n, high=hi) if x != 0) if n else b""
    if len(b) > 2 and R.random() < 0.04: i = R.randrange(1, len(b)); b = b[:i] + b"\x00" + b[i:]   # eingebettetes NUL (StaticString kürzt)
    return b if b else b"A"
def lonlat():
    k = R.random()
    if k < 0.1: return R.choice(["0", "-0.0", "180", "-180", "90", "-90", "179.9999", "-179.9999", "0.0000166", "89.99999"])
    if k < 0.5: return repr(R.randrange(-179, 180) + R.randrange(0, 60000) / 60000.0)
    return repr(R.uniform(-180, 180))
def lat_():
    k = R.random()
    if k < 0.1: return R.choice(["0", "-0.0", "90", "-90", "89.9999", "-89.9999", "0.0000166"])
    if k < 0.5: return repr(R.randrange(-89, 90) + R.randrange(0, 60000) / 60000.0)
    return repr(R.uniform(-90, 90))
for i in range(cnt(N)):
    emit("vwpt", h(rbytes(13) if R.random() < 0.8 else text(R.randrange(0, 13), high=True)))
for i in range(cnt(N)):
    emit("vwptp", h(nzname(R.randrange(1, 9), True)), lonlat(), lat_(), R.choice([0, 1, 2, 5, 127, 128, 255]))
for i in range(cnt(N)):
    emit("vdwpt", h(rbytes(16)))
for i in range(cnt(N)):
    sh = R.choice([0, 1])
    lw = R.choice([0, 1, 2, 7, 15, 16, 17, 30, 100, 150, 225, 226, 13 * 7, 255, R.randrange(300)])
    emit("vdwptp", h(nzname(R.randrange(1, 9), True)), lonlat(), lat_(), R.choice([0, 1, 127, 255]), sh,
         lw, R.choice([0, 100, 1500, 1599, 1600, 3000, 5000]), R.choice([0, 1000, 15000, 15999, 16000]), R.choice([0, 2, 100, 510, 511, 512, 600]))
for i in range(cnt(N)):
    emit("vroute", h(rbytes(144)))
for i in range(cnt(N)):
    emit("vpilot", h(rbytes(16) if R.random() < 0.7 else text(R.randrange(0, 16), high=True)))

def hx(b): return b.hex() if b else "-"
def mkwp13(): return bytes(rbytes(6)[:6]) + bytes([R.randrange(256)]) + rbytes(6)
def mkroute(): return text(14) + b"\0" + b"".join(mkwp13() for _ in range(10))
def mkroute144():
    b = bytearray(144); n = nzname(R.randrange(1, 15)); b[:len(n)] = n
    for j in range(10): b[14 + j * 13 + 1: 14 + j * 13 + 14] = mkwp13()[:13] if False else mkwp13()
    return bytes(b[:144])
POKE = "p:0:" + "0030ffff0d06" + "0030ffff1010" + "0030ffff0707" + "0030ffff900e"
def tab_ops(nw, nr, npl):
    ops = [POKE, "o"]
    for _ in range(nw): ops.append("a:0:" + hx(mkwp13()))
    ops.append("c:0")
    for _ in range(npl): ops.append("a:1:" + hx(bytes(R.choice([0x41, 0x61, 0x20, 0x7a, 0x30, 0x80, 0xe4]) if R.random() < 0.9 else 0 for _ in range(16))))
    ops.append("c:1")
    for _ in range(nr): ops.append("a:3:" + hx(rbytes(144)))
    ops.append("c:3")
    return ops
def image(nw, nr, npl):
    wp = b"".join(mkwp13() for _ in range(nw))
    pl = b"".join(bytes(R.choice([0x41, 0x61, 0x20, 0x7a, 0x30, 0x80, 0xe4]) if R.random() < 0.9 else 0 for _ in range(16)) for _ in range(npl))
    rt = b"".join(rbytes(144) for _ in range(nr))
    s0 = 48; s1 = s0 + len(wp); s3 = s1 + len(pl)
    hd = b"".join(bytes([x >> 8, x & 255]) for x in (s0, s0 + (nw - 1) * 13)) + bytes([13, 6])
    hd += b"".join(bytes([x >> 8, x & 255]) for x in (s1, s1 + (npl - 1) * 16)) + bytes([16, 16])
    hd += bytes([0, 48, 0, 48, 7, 7])
    hd += b"".join(bytes([x >> 8, x & 255]) for x in (s3, s3 + (nr - 1) * 144)) + bytes([144, 14])
    return ["p:0:" + hx(hd), "p:48:" + hx(wp + pl + rt)]
for i in range(cnt(N)):
    ops = image(R.randrange(1, 40), R.randrange(1, 8), R.randrange(1, 20)) + ["o", "cf"]
    if R.random() < 0.7:
        ops += ["z", POKE, "o", "ct", "cf"]
    emit("vdbb", ";".join(ops))
# CopyFrom mit FDF-Feldern (Teilstrecke gefunden / nicht gefunden)
for i in range(cnt(N)):
    ops = image(R.randrange(1, 40), R.randrange(1, 8), R.randrange(1, 20))
    # leere Tabellen (Kopf 0xffff) NICHT: dsfirst bleibt 0xffffffff, CopyFrom prüft nur != 0xffff und liest dann ausserhalb (UB des Originals)
    if R.random() < 0.7:
        ntp = R.choice([0, 1, 2, 3])
        ops.append("p:12288:" + hx(bytes([3, 0x10, ntp, 18, 0x31]) + rbytes(16)))
    ops += ["o", "cf"]
    emit("vdbb", ";".join(ops))
# DBB-Randfälle (ohne cf/ct): Tabellen, Felder, Überlauf, Suche
for i in range(cnt(N)):
    ops = []
    for _ in range(R.randrange(1, 12)):
        k = R.random()
        if k < 0.15: ops.append("o")
        elif k < 0.3: ops.append("p:0:" + R.choice(["0030ffff0d06", "0030ffff1010", "0030ffff0707", "0030ffff900e", "0030ffff0d060030ffff1010"]))
        elif k < 0.55: ops.append("a:%d:%s" % (R.choice([0, 1, 2, 3]), hx(rbytes(256))))
        elif k < 0.7: ops.append("c:%d" % R.choice([0, 1, 2, 3]))
        elif k < 0.85:
            n = R.choice([0, 1, 2, 3, 13, 16, 17, 100, 253, 1000, 4000]); ops.append("f:%d:%d:%s" % (R.randrange(256), n, hx(rbytes(min(n, 40)))))
        elif k < 0.93: ops.append("u:%d:%s" % (R.randrange(256), hx(nzname(R.randrange(1, 20), True))))
        elif k < 0.96: ops.append("p:12288:" + R.choice(["0000", "00", "0001", "000102", "0302"]))   # Feldkette mit Länge 0 / Ende
        else: ops.append("s:%d" % R.randrange(256))
    ops.append("s:%d" % R.randrange(1, 20))
    emit("vdbb", ";".join(ops))
def ds_args():
    tp = ",".join(hx(rbytes(16)) for _ in range(R.randrange(0, 13)))
    return [hx(bytes(x for x in text(R.randrange(1, 64), high=True) if x != 0) or b"A"), hx(nzname(R.randrange(1, 8))), hx(nzname(R.randrange(1, 13))), hx(nzname(R.randrange(1, 13))),
            hx(nzname(R.randrange(1, 4))), hx(rbytes(16)), hx(rbytes(16)), hx(rbytes(16)), str(R.randrange(0, 13)), tp or "-"]
for i in range(cnt(N)):
    emit("vdbb", "ds:" + ":".join(ds_args()) + ";dp;dg" + (";s:%d" % R.randrange(1, 0x61)))
# FDF-Bereich vor dem Schreiben fast füllen: AddFDF liefert nullptr, put bricht ab
for i in range(cnt(N) // 2):
    fill = ["f:%d:%d:%s" % (R.choice([0x40, 0x50, 0x60, 0x70]), R.choice([200, 250, 253]), hx(rbytes(8))) for _ in range(R.randrange(14, 18))]
    emit("vdbb", "ds:" + ":".join(ds_args()) + ";" + ";".join(fill) + ";dp;dg;s:%d" % R.randrange(1, 0x61))
def fdf_poke(fields):
    off = 0; out = []
    for fid, payload in fields:
        out.append("p:%d:%s" % (12288 + off, hx(bytes([len(payload) + 2, fid]) + payload)))
        off += len(payload) + 2
    return out
FLD = [(0x01, 17), (0x02, 17), (0x03, 17), (0x04, 17), (0x05, 13), (0x06, 8), (0x08, 13), (0x07, 4), (0x20, 16), (0x21, 16), (0x22, 16), (0x31, 16), (0x10, 1)]
for i in range(cnt(N)):
    fid, n = R.choice(FLD)
    pl = rbytes(n) if fid != 0x10 else bytes([R.randrange(0, 13)])
    def nul(fid, pl):   # PLT-Felder ohne NUL lesen im Original (strcat) hinter den Puffer: UB, nicht erzeugen
        return pl[:-1] + b"\0" if fid <= 4 else pl
    pl = nul(fid, pl)
    fields = [(fid, pl)]
    if fid == 0x10 or R.random() < 0.5:
        f2 = R.choice([f for f in FLD if f[0] in (0x31, 0x20, 0x21, 0x22, 0x05, 0x06, 0x07, 0x08)] if fid == 0x10 else FLD); fields.append((f2[0], nul(f2[0], rbytes(f2[1]) if f2[0] != 0x10 else bytes([R.randrange(0, 13)]))))
    emit("vdbb", ";".join(fdf_poke(fields) + ["dg"]))

# ================= Port-Prüfstütze: Skripte =================
SEC = 10 ** 9; MSN = 10 ** 6
def Rv(b): return "R" + b.hex()
def scr(evs): return ",".join(evs) or "-"
def pieces(data, mode):
    data = bytes(data)
    if mode == 0 or not data: return [data] if data else []
    if mode == 1: return [bytes([x]) for x in data]
    out = []; i = 0
    while i < len(data):
        k = R.randrange(1, 9); out.append(data[i:i + k]); i += k
    return out
def revs(data, tmax=0, mode=None):
    """Datenbytes als R-Ereignisse; vor jedem Stück 0..tmax T-Ereignisse (Zeitscheiben)."""
    mode = R.randrange(3) if mode is None else mode
    ev = []
    for pc in pieces(data, mode):
        for _ in range(R.randrange(0, tmax + 1)): ev.append("T")
        ev.append(Rv(pc))
    return ev
def ropt(force=None):
    o = []
    if R.random() < 0.25: o.append("chunk=%d" % R.randrange(1, 5))
    elif R.random() < 0.03: o.append("chunk=0")   # Read liefert 0 trotz WaitRead (Port read failed)
    if R.random() < 0.15: o.append("wpart=%d" % R.randrange(1, 4))
    if R.random() < 0.08: o.append("werr=%d" % R.randrange(1, 12))
    if R.random() < 0.05: o.append("can=%d" % R.randrange(1, 40))
    if R.random() < 0.3: o.append("baud=%d" % R.choice([9600, 19200, 38400, 57600, 115200, 4800, 1, 0]))
    return ",".join(o) or "-"
def ropt_bad():   # nur IMI-Download: Zieldatei nicht anlegbar
    o = ropt()
    if R.random() < 0.05: o = "bad=1" if o == "-" else o + ",bad=1"
    return o
def tmo(): return R.choice([0, 1, 499999999, 500000000, 500000001, 1200000000, 2 * SEC, 4 * SEC, 30 * SEC, 600 * SEC, -1, -500000000, R.randrange(0, 3 * SEC)])
def junk(): return rbytes(R.randrange(1, 6))
def flush_evs(pre=True):
    ev = []
    if pre and R.random() < 0.25: ev.append(Rv(junk()))
    ev.append("T")
    return ev
def ack_evs(ok=True):
    """Skript einer SendCommand-Antwort: Flush-Ende, ggf. Zeitscheiben, Antwortbyte."""
    ev = flush_evs()
    for _ in range(R.choice([0, 0, 0, 1, 2, 7, 8, 9])): ev.append("T")
    ev.append("R00" if ok else Rv(bytes([R.randrange(1, 256)])))
    return ev
def esc(d): return bytes(d).replace(b"\x10", b"\x10\x10")
def frame(data, crc_ok=True, dle_heavy=False):
    data = bytes(data)
    c = crc16(data, 0)
    if not crc_ok: c ^= R.choice([1, 0x100, 0xffff, 0x8000])
    return b"\x10\x02" + esc(data + bytes([c >> 8, c & 255])) + b"\x10\x03"
def fdata(n):
    pool = [0x10, 0x02, 0x03, 0x06, 0x00, 0xff]
    return bytes(R.choice(pool) if R.random() < 0.15 else R.randrange(256) for _ in range(n))
def frame_variant(data):
    v = R.random()
    if v < 0.6: return frame(data)
    if v < 0.7: return frame(data, crc_ok=False)
    if v < 0.78: return junk() + frame(data)               # Bytes vor STX
    if v < 0.84: return b"\x10\x03" + frame(data)           # ETX vor Start
    if v < 0.89: return frame(data)[:-R.randrange(1, 4)]    # abgeschnitten: Skript-Ende
    if v < 0.94: return frame(data) + junk()
    if v < 0.96: return b"\x10\x10" + frame(data)           # doppelter DLE vor Start
    if v < 0.975: return R.choice([b"\x10\x02\x10\x03", b"\x10\x02\x00\x10\x03"])   # Rahmen mit 0 / 1 Byte (CRC 0)
    return b"\x02\x03\x10" + frame(data)                    # STX/ETX ohne DLE vor Start
def frame_evs(data, tmax=2):
    return revs(frame_variant(data), tmax)
def blen(): return R.choice([0, 1, 2, 3, 5, 17, 64, 100, 255, 256, 400, 401, 1000, 4000])
def dlen(): return R.choice([0, 1, 2, 3, 7, 16, 63, 100, 254, 255, 399, 400, 401, 800, 2000])
def rt(): return R.choice([0, 0, 0, 600 * SEC, 5 * SEC, 1, 3 * SEC, -1])

for i in range(cnt(N)):   # Port-Helfer
    emit("pfw", scr([]), ropt(), h(rbytes(R.choice([0, 1, 2, 3, 5, 17, 100, 600]))), tmo())
for i in range(cnt(N)):
    emit("pfws", scr([]), ropt(), h(rbytes(R.choice([0, 1, 2, 3, 5, 17, 100, 600]))), tmo())
for i in range(cnt(N)):
    emit("pwb", scr([]), ropt(), h(rbytes(R.randrange(1, 9))))
for i in range(cnt(N)):
    ev = ["P" + rbytes(R.randrange(0, 4)).hex()] if R.random() < 0.85 else ["T"] * R.randrange(0, 3)
    if R.random() < 0.1: ev.append(Rv(junk()))
    emit("prb", scr(ev), ropt())
for i in range(cnt(N)):
    ev = []
    for _ in range(R.randrange(0, 4)): ev += revs(rbytes(R.randrange(0, 300)), 1)
    ev.append("T") if R.random() < 0.8 else None
    if R.random() < 0.1: ev.insert(R.randrange(len(ev) + 1), "A")
    emit("pff", scr(ev), ropt(), R.choice([0, 20 * MSN, 50 * MSN, 100 * MSN, -1, R.randrange(0, SEC)]), R.choice([0, 100 * MSN, 300 * MSN, -1, SEC, R.randrange(0, SEC)]))
for i in range(cnt(N)):
    n = R.randrange(0, 40); ev = (["P" + rbytes(R.randrange(0, 6)).hex()] if R.random() < 0.3 else []) + revs(rbytes(R.randrange(0, 50)), 3)
    if R.random() < 0.1: ev.insert(R.randrange(len(ev) + 1), "A")
    if R.random() < 0.7: emit("pfr", scr(ev), ropt(), n, tmo(), tmo(), tmo())
    else: emit("pfr", scr(ev), ropt(), n, tmo())
for i in range(cnt(N)):
    ev = ["T"] * R.randrange(0, 5) + revs(rbytes(R.randrange(0, 3)), 0)
    if R.random() < 0.1: ev.insert(R.randrange(len(ev) + 1), "A")
    emit("pwr", scr(ev), ropt(), tmo())
for i in range(cnt(N)):
    ev = (["P" + rbytes(R.randrange(0, 6)).hex()] if R.random() < 0.3 else []) + ["T"] * R.randrange(0, 3) + revs(rbytes(R.randrange(0, 20)), 1)
    if R.random() < 0.1: ev.insert(R.randrange(len(ev) + 1), "A")
    if R.random() < 0.5: emit("pwar", scr(ev), ropt(), R.randrange(0, 12), tmo(), "x")
    else: emit("pwar", scr(ev), ropt(), R.randrange(0, 12), tmo())
for i in range(cnt(N)):
    tok = bytes(R.choice(b"ABC") for _ in range(R.randrange(1, 6)))
    body = b"".join(R.choice([tok, tok[:R.randrange(1, len(tok) + 1)], bytes(R.choice(b"ABCD") for _ in range(R.randrange(0, 5)))]) for _ in range(R.randrange(0, 5)))
    ev = ["T"] * R.randrange(0, 3) + revs(body, 1)
    if R.random() < 0.1: ev.insert(R.randrange(len(ev) + 1), "A")
    if R.random() < 0.7: emit("pexp", scr(ev), ropt(), h(tok), R.choice([0, SEC, 2 * SEC, 5 * SEC, -1, R.randrange(0, 3 * SEC)]))
    else: emit("pexp", scr(ev), ropt(), h(tok))
for i in range(cnt(N)):
    tok = R.randrange(256)
    body = bytes(R.choice([tok, R.randrange(256), R.randrange(256)]) for _ in range(R.randrange(0, 8)))
    if R.random() < 0.6: body = bytes(b for b in body if b != tok) + bytes([tok]) + bytes([tok])
    ev = ["T"] * R.randrange(0, 3) + revs(body, 1)
    if R.random() < 0.1: ev.insert(R.randrange(len(ev) + 1), "A")
    emit("pwfb", scr(ev), ropt(), "%02x" % tok, tmo())

# ---- Volkslogger-Protokoll ----
for i in range(cnt(N)):
    emit("vreset", scr([]), ropt(), R.randrange(0, 14))
def lseq(n, tmax=2, junk_ok=True):
    ev = []
    for k in range(n):
        for _ in range(R.randrange(0, tmax + 1)): ev.append("T")
        if junk_ok and R.random() < 0.3: ev.append(Rv(bytes(R.choice(b"RLX\x00") for _ in range(R.randrange(1, 4)))))
        ev.append("R4c")
    return ev
def hand_evs():
    ev = ["T"] * R.randrange(0, 4)
    if R.random() < 0.3: ev.append(Rv(junk()))
    ev += lseq(R.choice([0, 1, 2, 3, 4, 4, 4, 5]), 2)
    if R.random() < 0.08: ev.insert(R.randrange(len(ev) + 1), "A")
    return ev
# Gesamt-Timeout läuft nach dem ersten L ab (Protocol.cpp:51-52): V<hex> = Bytes + virtuelle Uhr 1000 s vor
def hand_late():
    ev = ["T"] * R.randrange(0, 3) + ["R4c"] + ["V4c"] + ["R4c"] * R.randrange(0, 3)
    return ev
for i in range(max(20, cnt(N) // 20)):
    emit("vhand", scr(hand_late()), ropt(), R.choice([SEC, 20 * SEC, 5 * SEC, 700 * SEC]))
    emit("vconn", scr(hand_late()), ropt(), R.choice([SEC, 20 * SEC, 5 * SEC]))
for i in range(cnt(N)):
    emit("vhand", scr(hand_evs()), ropt(), R.choice([0, 1, SEC, 20 * SEC, 5 * SEC, -1, R.randrange(0, 30 * SEC)]))
for i in range(cnt(N)):
    emit("vconn", scr(hand_evs()), ropt(), R.choice([0, 1, SEC, 20 * SEC, -1, R.randrange(0, 30 * SEC)]))
for i in range(cnt(N)):
    ev = hand_evs() + ["T"] + (revs(rbytes(R.randrange(0, 40)), 1) + ["T"] if R.random() < 0.3 else [])
    emit("vcf", scr(ev), ropt(), R.choice([0, 1, SEC, 20 * SEC, -1, R.randrange(0, 30 * SEC)]))
CMDS = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 12]
def ack_case(ok_rate=0.8):
    r = R.random()
    if r < ok_rate: return ack_evs(True)
    if r < ok_rate + 0.08: return ack_evs(False)
    if r < ok_rate + 0.12: return flush_evs() + ["T"] * R.choice([4, 7, 8, 9])
    return flush_evs() + (["A"] if R.random() < 0.5 else [])
for i in range(cnt(N)):
    emit("vcmd", scr(ack_case()), ropt(), R.choice(CMDS), R.randrange(256), R.randrange(256))
for i in range(cnt(N)):
    emit("vrst", scr(ack_case()), ropt())
BAUDS = [9600, 19200, 38400, 57600, 115200, 4800, 0, 1, 300, 230400]
for i in range(cnt(N)):
    emit("vsw", scr(ack_case(0.7)), ropt(), R.choice(CMDS), R.randrange(256), R.choice(BAUDS))
for i in range(cnt(N)):
    emit("vsw2", scr(ack_case(0.7)), ropt(), R.choice(CMDS), R.choice(BAUDS))
for i in range(cnt(N)):
    body = bytes(R.choice([0x06, R.randrange(256), R.randrange(256)]) for _ in range(R.randrange(0, 6)))
    if R.random() < 0.6: body = bytes(b for b in body if b != 6) + b"\x06"
    ev = ["T"] * R.choice([0, 0, 1, 2, 59, 60, 61]) + revs(body, 1)
    if R.random() < 0.05: ev.insert(R.randrange(len(ev) + 1), "A")
    emit("vack", scr(ev), ropt())
for i in range(cnt(N)):
    data = fdata(dlen()); ev = frame_evs(data)
    if R.random() < 0.05: ev.insert(R.randrange(len(ev) + 1), "A")
    if R.random() < 0.5: emit("vrb", scr(ev), ropt(), blen(), rt())
    else: emit("vrb", scr(ev), ropt(), blen())
for i in range(cnt(N)):
    emit("vwb", scr([]), ropt(), h(fdata(R.choice([0, 1, 2, 3, 399, 400, 401, 800, 1000, 1300, R.randrange(0, 1500)]))))
def cmd_read_evs(ok=True, tmax=2):
    ev = ack_case(0.9 if ok else 0.0)
    return ev + frame_evs(fdata(dlen()), tmax)
for i in range(cnt(N)):
    ev = cmd_read_evs()
    if R.random() < 0.5: emit("vcrb", scr(ev), ropt(), R.choice(CMDS), blen(), rt())
    else: emit("vcrb", scr(ev), ropt(), R.choice(CMDS), blen())
for i in range(cnt(N)):
    ev = cmd_read_evs()
    if R.random() < 0.5: emit("vcrbb", scr(ev), ropt(), R.choice(BAUDS), R.choice(CMDS), R.randrange(256), blen(), rt())
    else: emit("vcrbb", scr(ev), ropt(), R.choice(BAUDS), R.choice(CMDS), R.randrange(256), blen())
for i in range(cnt(N)):
    emit("vcrbb2", scr(cmd_read_evs()), ropt(), R.choice(BAUDS), R.choice(CMDS), blen())
def write_evs():
    ev = ack_case(0.85)
    for _ in range(R.choice([0, 0, 1, 3])): ev.append("T")
    ev.append("R06" if R.random() < 0.9 else Rv(rbytes(1)))
    for _ in range(R.choice([0, 0, 1, 3, 60])): ev.append("T")
    ev.append("R06" if R.random() < 0.9 else "T")
    if R.random() < 0.05: ev.insert(R.randrange(len(ev) + 1), "A")
    return ev
for i in range(cnt(N)):
    emit("vcwb", scr(write_evs()), ropt(), R.choice(CMDS), h(fdata(R.choice([0, 1, 5, 399, 400, 401, 900]))))
for i in range(cnt(N)):
    emit("vinfo", scr(cmd_read_evs()), ropt(), blen())
for i in range(cnt(N)):
    emit("vrdb", scr(cmd_read_evs()), ropt(), R.choice(BAUDS), blen())
for i in range(cnt(N)):
    emit("vwdb", scr(write_evs()), ropt(), h(fdata(R.choice([0, 1, 5, 399, 400, 401, 900]))))
for i in range(cnt(N)):
    emit("vflist", scr(cmd_read_evs()), ropt(), blen())
for i in range(cnt(N)):
    emit("vall", scr(cmd_read_evs()), ropt(), R.choice(BAUDS), blen())
for i in range(cnt(N)):
    d1 = fdata(R.choice([0, 1, 2, 5, 64, 300, 700])); d2 = fdata(R.choice([0, 1, 2, 5, 40, 100]))
    e1 = frame_evs(d1)
    ev = ack_case(0.9) + e1 + (ack_case(0.9) + frame_evs(d2) if R.random() < 0.85 else [])
    if R.random() < 0.05: ev.insert(R.randrange(len(ev) + 1), "A")
    raw1 = sum((len(x) - 1) // 2 for x in ev if x[0] == "R")   # g <= alle Skript-Bytes (ein kaputter Rahmen frisst Folgeereignisse)
    emit("vrf", scr(ev), ropt(), R.choice(BAUDS), R.randrange(0, 300), R.choice([0, 1]), max(raw1, R.choice([0, 3, 100, 500, 1200, 3000])))   # g > buffersize wäre UB im Original (buffersize - g)

# ================= IMI über die Port-Prüfstütze =================
def u8(): return R.randrange(256)
def u16(): return R.choice([0, 1, 255, 256, 0x7fff, 0x8000, 0xffff, R.randrange(65536)])
def ifr(mid, payload=b"", p1=None, p2=None, p3=None, sn=None, bad=False):
    return imi_msg(sn=sn, mid=mid, p1=p1, p2=p2, p3=p3, payload=payload, crc_bad=bad)
def ievs(frames, tmax=1, mode=None):
    ev = []
    for f in frames:
        if f is None: ev.append("T"); continue
        ev += revs(f, tmax, mode)
    return ev
def rle(data):
    out = bytearray(); i = 0
    while i < len(data):
        b = data[i]
        if b in (0, 255):
            r = 1
            while i + r < len(data) and data[i + r] == b and r < 256: r += 1
            out += bytes([b, r - 1]); i += r
        else:
            out.append(b); i += 1
    return bytes(out)
FP_CLEAN = False
def flash_payload(data):
    """Antwortnutzlast: roh (Länge == Größe), RLE oder gelegentlich kaputt."""
    k = R.random()
    if FP_CLEAN:   # grosse Fluege: nie kaputt, sonst bricht der Download vor dem 32-KiB-Puffer ab
        c = rle(data)
        return c if len(c) <= 2048 else bytes(data)
    if k < 0.35 and len(data) <= 2048: return bytes(data)
    c = rle(data)
    if k < 0.9 and len(c) != len(data) and len(c) <= 2048: return c
    if k < 0.93 and len(c) < 2048: return c + bytes([R.randrange(1, 255)])   # Ziel voll bei weiterem Literal
    if k < 0.945 and len(c) <= 2048:   # Lauflänge vergrößern: Ziel läuft mitten im Lauf voll
        x = bytearray(c); i = 0; ms = []
        while i < len(x):
            if x[i] in (0, 255) and i + 1 < len(x): ms.append(i + 1); i += 2
            else: i += 1
        if ms: x[R.choice(ms)] = 255
        return bytes(x)
    if k < 0.947 and len(c) < 2048: return c + bytes([R.choice([0, 255])])   # Markerbyte als letztes Byte: Lauflänge fehlt
    if k < 0.95 and len(c) <= 2048: return c[:-1] if c else b""
    return rbytes(R.randrange(0, 40))
def zdata(n):
    b = bytearray(n); i = 0
    while i < n:
        k = R.random(); r = R.randrange(1, 300)
        if k < 0.4: i += r
        elif k < 0.6:
            for j in range(i, min(n, i + r)): b[j] = 255
            i += r
        else:
            for j in range(i, min(n, i + r)): b[j] = R.randrange(1, 255)
            i += r
    return bytes(b)
def sntxt(n, up=False):
    return bytes((x if x else 0x41) for x in text(n))
def pdecl(i0=None):
    n = R.choice([1, 2, 2, 3, 3, 4, 5, 8, 12, 13])
    tps = []
    for _ in range(n):
        lon = R.choice([0.0, 180.0, -180.0, 8.5, 10.123456, R.uniform(-180, 180), R.uniform(-180, 180)])
        lat = R.choice([0.0, 90.0, -90.0, 48.1, 50.7654321, R.uniform(-90, 90), R.uniform(-90, 90)])
        tps.append("%s,%.9f,%.9f,%d,%d" % (h(sntxt(R.choice([0, 3, 8, 12, 20]))), lon, lat, R.randrange(4), R.choice([0, 1, 500, 1500, 10000, 20000, 65535, 4294967295, R.randrange(1 << 20)])))
    return [h(sntxt(R.choice([0, 5, 30, 64, 70]))), h(sntxt(R.choice([0, 6, 20, 32, 40]))), h(sntxt(R.choice([0, 6, 12, 32, 40]))), h(sntxt(R.choice([0, 3, 8, 12]))), ";".join(tps)]
def hello_frames(sn):
    return [ifr(0x10, b"", sn=sn)]
def conn_phase(sn=None, good=True):
    """Skript von Connect: Hello-Versuche, dann DEVICEINFO-Schleife; Rückgabe (Ereignisse)."""
    sn = u16() if sn is None else sn
    fr = []
    for _ in range(R.choice([0, 0, 1, 2, 3, 4])):
        fr.append(R.choice([None, None, ifr(0x04), ifr(0x04), ifr(R.randrange(256), rbytes(R.randrange(0, 5))), ifr(0x10, bad=True)]))
    if good:
        fr.append(ifr(0x10, b"", sn=sn))
        for _ in range(R.choice([0, 0, 1, 2, 3])):
            fr.append(R.choice([ifr(R.choice([0x00, 0x20, 0x14]), rbytes(R.choice([0, 3, 64]))), ifr(0x14, rbytes(R.choice([5, 17, 63, 65, 100])))]))
        r = R.random()
        if r < 0.6: fr.append(ifr(0x14, rbytes(64)))
        elif r < 0.75: fr.append(ifr(0x14, rbytes(16)))
        elif r < 0.85: fr.append(ifr(0x03))
        elif r < 0.9: fr.append(ifr(0x14, rbytes(R.choice([0, 1, 15, 17, 63, 65, 200]))))
    else:
        for _ in range(R.randrange(0, 12)): fr.append(R.choice([None, ifr(0x04), ifr(0x10), ifr(R.randrange(256))]))
    ev = ievs(fr, 1)
    # vier T (je 500 ms) = ein Empfangs-Timeout von 2 s; mehrere Versuche hintereinander (Connect gibt bei i>=3 auf)
    if R.random() < 0.15: ev = ["T"] * (4 * R.choice([1, 2, 3, 4, 4, 5])) + ev
    return ev
def tmo2(): return R.choice([0, 1, 300000000, 2 * SEC, 3 * SEC, 10 * SEC, -1, R.randrange(0, 4 * SEC)])
# --- Send ---
for i in range(cnt(N)):
    pl = rbytes(R.choice([0, 0, 1, 2, 10, 100, 768, R.randrange(0, 2100)]))
    emit("isend", "-", ropt(), u16(), u8(), h(pl), u8(), u16(), u16())
# --- Receive ---
for i in range(cnt(N)):
    k = R.random(); fr = []
    for _ in range(R.choice([0, 1, 1, 1, 2, 3])):
        m = R.random()
        if m < 0.55: fr.append(imi_msg(payload=rbytes(R.choice([0, 1, 10, 64, 100, R.randrange(0, 600), 2048]))))
        elif m < 0.7: fr.append(imi_msg(crc_bad=True))
        elif m < 0.78: fr.append(imi_msg(size_off=R.choice([1, -1, 3])))
        elif m < 0.85: fr.append(rbytes(R.randrange(1, 70)))
        elif m < 0.9: fr.append(None)
        else: fr.append(imi_msg(payload=b"EX" * R.randrange(1, 20)))
    ev = ievs(fr, 1)
    if R.random() < 0.05: ev.insert(R.randrange(len(ev) + 1), "A")
    emit("ircv", scr(ev), ropt(), tmo2(), R.choice([0, 1, 16, 64, 768, 2048, 2049, 5000, 65535, R.randrange(0, 4000)]))
# --- SendRet ---
for i in range(cnt(N)):
    mid = u8(); remid = mid if R.random() < 0.7 else u8(); rsz = R.choice([0, 0, 65535, 65535, 16, 96, R.randrange(0, 300)])
    fr = []
    for _ in range(R.choice([0, 1, 1, 2, 3, 5, 6])):
        k = R.random()
        if k < 0.3: fr.append(None)
        elif k < 0.5: fr.append(ifr(R.randrange(256), rbytes(R.choice([0, 3, rsz % 300]))))
        else: fr.append(ifr(remid, rbytes(rsz if rsz != 65535 else R.choice([0, 1, 50]))))
    ev = ievs(fr, 1)
    if R.random() < 0.05: ev.insert(R.randrange(len(ev) + 1), "A")
    pl = rbytes(R.choice([0, 0, 1, 10, 200, 768]))
    emit("isr", scr(ev), ropt(), u16(), mid, h(pl), remid, rsz, u8(), u16(), u16(), tmo2(), R.choice([0, 1, 2, 4, 6, 5, 3]))  # 02.12.: kein -1 (App nutzt 2/4/6; -1 = Endlosschleife bzw. UB Ueberlauf in Communication.cpp:115)
# --- FlashRead ---
for i in range(cnt(N)):
    size = R.choice([0, 1, 5, 64, 100, 256, 1024, 2048, R.randrange(0, 5000)])
    data = zdata(size) if R.random() < 0.8 else rbytes(size)
    fr = []
    for _ in range(R.choice([0, 0, 1, 1, 1, 2, 3])): fr.append(None if R.random() < 0.5 else ifr(0x30, rbytes(R.randrange(0, 20)), p3=size & 0xffff))
    k = R.random()
    p3 = size & 0xffff if k < 0.85 else u16()
    fr.append(ifr(0x30, flash_payload(data), p1=u8(), p2=u16(), p3=p3))
    ev = ievs(fr, 1)
    if R.random() < 0.04: ev.insert(R.randrange(len(ev) + 1), "A")
    emit("iflash", scr(ev), ropt(), u16(), R.choice([0, 1, 0xffff, 0x10000, 0x12345678, R.randrange(1 << 32)]), size)
# --- Connect / Disconnect ---
for i in range(cnt(N)):
    ev = conn_phase(good=R.random() < 0.85)
    if R.random() < 0.04: ev.insert(R.randrange(len(ev) + 1), "A")
    emit("iconn", scr(ev), ropt(), u16())
for i in range(cnt(N)):
    emit("idis", "-", ropt(), u16())
for i in range(cnt(N)):
    emit("idevenable", "-", ropt(), u16())
# --- Deklaration ---
def decl_ack(retry_tmo=True):
    fr = []
    for _ in range(R.choice([0, 0, 1, 2, 4, 5])): fr.append(R.choice([None, ifr(R.randrange(1, 256), rbytes(R.choice([0, 3]))), ifr(0x00, rbytes(R.choice([1, 4])))]))
    r = R.random()
    if r < 0.85: fr.append(ifr(0x00, b""))
    return ievs(fr, 1)
for i in range(cnt(N)):
    ev = decl_ack()
    if R.random() < 0.04: ev.insert(R.randrange(len(ev) + 1), "A")
    emit("idecl", scr(ev), ropt(), u16(), *pdecl())
for i in range(cnt(N)):
    d = pdecl()
    if R.random() < 0.15:   # zu klein / zu groß
        tps = d[4].split(";"); base = tps[0]
        d[4] = base if R.random() < 0.5 else ";".join([base] * R.choice([14, 15, 16, 20]))
    good = R.random() < 0.85
    ev = conn_phase(good=good) + (decl_ack() if good else [])
    emit("idevdecl", scr(ev), ropt(), *d)
# --- Flugliste ---
def finfo(): 
    b = bytearray(rbytes(96)); b[8:12] = (R.choice([0, 1, 86399, 0x12345678, R.randrange(1 << 32)])).to_bytes(4, "little"); b[12:16] = (R.randrange(1 << 32)).to_bytes(4, "little"); return bytes(b)
def list_frames():
    fr = []
    big = R.random() < 0.12
    n = R.choice([6, 7, 8]) if big else R.choice([0, 1, 1, 2, 3, 4])
    total = R.randrange(256)
    for j in range(n):
        for _ in range(R.choice([0, 0, 0, 1, 2])): fr.append(None)
        if big: k = 20
        else: k = R.choice([0, 1, 2, 3, 5]) if j == n - 1 else R.choice([1, 2, 3, 5])
        last = j == n - 1
        addr = 0xffff if (last and R.random() < 0.5) else R.randrange(65535)
        p = b"".join(finfo() for _ in range(k)) + (rbytes(R.randrange(1, 96)) if R.random() < 0.1 else b"")
        fr.append(ifr(0x40, p, p1=total, p2=addr, p3=u16()))
        if R.random() < 0.1: fr.append(ifr(R.randrange(256), rbytes(3)))
    return fr
for i in range(cnt(N)):
    ev = ievs(list_frames(), 1)
    if R.random() < 0.04: ev.insert(R.randrange(len(ev) + 1), "A")
    emit("ilist", scr(ev), ropt(), u16())
for i in range(cnt(N)):
    good = R.random() < 0.85
    ev = conn_phase(good=good) + (ievs(list_frames(), 1) if good else [])
    emit("idevlist", scr(ev), ropt())
# --- Flug-Download ---
def mkflight(nfix_fix=None):
    d = bytearray(zdata(1024) if R.random() < 0.3 else rbytes(1024))
    d[11] = R.choice([0, 0x80, 0x7f, R.randrange(256)])   # Sensor (ENL-Maske)
    nfix = R.choice([0, 1, 2, 5, 127, 128, 129, 200, 256, 300])
    if nfix_fix is not None: nfix = nfix_fix
    d[768 + 8:768 + 12] = nfix.to_bytes(4, "little")
    while nfix_fix is not None and len(rle(d)) > 1024:   # Original: komprimierte Nutzlast groesser als das Ziel -> "RLE decompression error"
        d = bytearray(zdata(1024)); d[11] = R.choice([0, 0x80, 0x7f, R.randrange(256)]); d[768 + 8:768 + 12] = nfix.to_bytes(4, "little")
    return bytes(d), nfix
def dl_frames(nfix_fix=None):
    flight, nfix = mkflight(nfix_fix)
    fr = []
    for _ in range(R.choice([0, 0, 1]) if nfix_fix is None else 0): fr.append(None)
    fr.append(ifr(0x30, flash_payload(flight), p3=1024))
    fixes = b"".join(mkfix(R.choice([0, 1, 2, 2, 2, 3, 4, 4, 5, 6, 7] if nfix_fix is None else [2, 2, 2, 2, 2, 2, 4, 0])) for _ in range(nfix))
    if nfix_fix is not None:   # grosse Fluege: Markerbytes 0/255 (RLE) ersetzen, Satzart (untere 3 Bit) bleibt: Nutzlast <= 2048 Byte
        fixes = bytes(8 if b == 0 else 247 if b == 255 else b for b in fixes)
    off = 0
    while off < len(fixes):
        part = fixes[off:off + 2048]; off += 2048
        for _ in range(R.choice([0, 0, 0, 1]) if nfix_fix is None else 0): fr.append(None)
        fr.append(ifr(0x30, flash_payload(part), p3=len(part) & 0xffff))
    return fr
for i in range(cnt(N)):
    fr = dl_frames()
    if R.random() < 0.1: fr = fr[:R.randrange(0, len(fr) + 1)]
    ev = ievs(fr, 1)
    if R.random() < 0.04: ev.insert(R.randrange(len(ev) + 1), "A")
    emit("idl", scr(ev), ropt_bad(), u16(), R.choice([0, 1, 0x1000, 0xfffff0, R.randrange(1 << 32)]))
for i in range(cnt(N)):
    good = R.random() < 0.85
    fr = dl_frames()
    if R.random() < 0.1: fr = fr[:R.randrange(0, len(fr) + 1)]
    ev = conn_phase(good=good) + (ievs(fr, 1) if good else [])
    emit("idevdl", scr(ev), ropt_bad(), R.choice([0, 1, 0x1000, R.randrange(1 << 32)]))

# ================= VolksloggerDevice über die Port-Prüfstütze =================
def vl_conn(good=True):
    if not good: return hand_evs()
    ev = ["T"] * R.choice([0, 0, 1, 2])
    if R.random() < 0.2: ev.append(Rv(junk()))
    ev.append("R4c")
    for _ in range(3):
        if R.random() < 0.15: ev.append(Rv(junk()))
        ev.append("R4c")
    return ev + flush_evs()
def good_frame(data):
    return revs(frame(data), R.choice([1, 2]))
def vl_dir():
    bfv = R.choice([0, 1])
    d = b"".join(dir_flight(bfv) for _ in range(R.choice([0, 1, 1, 2, 3, 5, 8])))
    r = R.random()
    if r < 0.1 and d: d = d[:R.randrange(0, len(d))]
    elif r < 0.15: d += bytes([0x40 | R.choice([2, 3, 31])])
    elif r < 0.2: d = b""
    return d
for i in range(cnt(N)):
    ok = R.random() < 0.9
    ev = vl_conn(ok)
    if ok:
        _d = vl_dir()
        ev += ack_case(0.95) + (good_frame(_d) if R.random() < 0.9 else frame_evs(_d))
    if R.random() < 0.04: ev.insert(R.randrange(len(ev) + 1), "A")
    emit("vdevlist", scr(ev), ropt())
def vl_flight_pair():
    fl = gen_flight()[0]
    k = R.random()
    if k < 0.05: fl = bytes([0x42]) + fl[1:]         # bfv = 2: Umwandlung schlägt früh fehl
    elif k < 0.08: fl = bytes([0x20, 0, 1]) + fl      # VRB mit Länge 0
    sig = rbytes(R.choice([1, 2, 10, 64, 128, 200, 400]))
    return fl, sig
def dl_script(ok=True):
    ev = vl_conn(ok)
    if ok:
        fl, sig = vl_flight_pair()
        ev += ack_case(0.95) + good_frame(fl) + ack_case(0.95) + (good_frame(sig) if R.random() < 0.92 else frame_evs(sig))
    if R.random() < 0.04: ev.insert(R.randrange(len(ev) + 1), "A")
    return ev
for i in range(cnt(N)):
    emit("vdevdl", scr(dl_script(R.random() < 0.92)), ropt(), R.choice([9600, 19200, 38400, 115200, 0, 1, 4294967295]), R.randrange(256), R.choice([1, 1, 1, 0]))
for i in range(cnt(N)):
    emit("vregdl", scr(dl_script(R.random() < 0.92)), ropt(), R.choice([0, 1, 4800, 9600, 19200, 115200, 4294967295]), R.choice([0, 0, 1, 9599, 9600, 9601, 38400, 115200, 4294967295]), R.randrange(256))
def vdecl_args():
    n = R.choice([0, 1, 2, 2, 3, 4, 5, 8, 12, 13, 14, 15, 16])
    tps = []
    for _ in range(n):
        lon = R.choice([0.0, 180.0, -180.0, 8.5, 10.123456, R.uniform(-180, 180), R.uniform(-180, 180)])
        lat = R.choice([0.0, 90.0, -90.0, 48.1, 50.7654321, R.uniform(-90, 90), R.uniform(-90, 90)])
        tps.append("%s,%.9f,%.9f,%d,%d" % (h(nzname(R.choice([1, 3, 6, 7, 8, 12, 20]))), lon, lat, R.randrange(4), R.choice([0, 1, 500, 1500, 10000, 20000, 65535, 4294967295, R.randrange(1 << 20)])))
    home = "-" if R.random() < 0.4 else "%s,%.9f,%.9f" % (h(nzname(R.choice([1, 4, 7, 9, 15]))), R.uniform(-180, 180), R.uniform(-90, 90))
    return n, home, [h(nzname(R.choice([1, 5, 30, 64, 70]), True)), h(nzname(R.choice([1, 6, 20, 32, 40]))), h(nzname(R.choice([1, 6, 12, 32, 40]))), h(nzname(R.choice([1, 3, 8, 12]))), ";".join(tps) or "-"]
def vl_dbb_img():
    nw = R.randrange(1, 60); nr = R.randrange(1, 8); npl = R.randrange(1, 20)
    ops = image(nw, nr, npl)
    # "p:<off>:<hex>" -> Puffer der Länge 0x4000 (0xff) mit den Einträgen
    buf = bytearray([0xff] * 0x4000)
    for op in ops:
        f = op.split(":"); o = int(f[1]); d = bytes.fromhex(f[2]); buf[o:o + len(d)] = d
    if R.random() < 0.2:   # leere Tabellen (Kopfeintrag 0xffff): Wegpunkte/Piloten/Strecken fehlen
        for t in R.sample([0, 1, 3], R.choice([1, 1, 2, 3])): buf[6 * t:6 * t + 6] = bytes([0xff] * 6)
    return bytes(buf[:R.choice([48 + 300, 0x1000, 0x3000, 0x4000, 0x4000, 0x4000])] if R.random() < 0.3 else buf)
for i in range(cnt(N)):
    n, home, d = vdecl_args()
    ok = R.random() < 0.92
    ev = vl_conn(ok)
    if ok:
        ev += ack_case(0.95)
        img = vl_dbb_img() if R.random() < 0.92 else rbytes(R.choice([0, 1, 5]))
        ev += good_frame(img) if R.random() < 0.95 else frame_evs(img)
        ev += vl_conn(R.random() < 0.95)
        ev += write_evs()
    if R.random() < 0.04: ev.insert(R.randrange(len(ev) + 1), "A")
    if R.random() < 0.08: ev = ev[:R.randrange(len(ev) + 1)]   # Skript endet mitten im Ablauf
    emit("vdevdecl", scr(ev), ropt(), R.choice([9600, 19200, 38400, 115200, 0]), home, *d)

# ---- ParseNMEA: Volkslogger $PGCS, IMI $PGRMZ (Prüfsumme, Höhe, Einheit) ----
def nmea_line(body, mode):
    c = 0
    for ch in body[1:]: c ^= ch
    if mode < 0.8: return body + b"*%02X" % c
    if mode < 0.85: return body + b"*%02X" % ((c + 1) & 255)
    if mode < 0.9: return body                      # ohne Stern
    if mode < 0.93: return body + b"*" + b"%02X" % c + b"x"
    if mode < 0.96: return body + b"*"
    return body + b"*%x" % c
for i in range(cnt(N)):
    k = R.random()
    if k < 0.05: body = R.choice([b"$GPGGA,1,2", b"$PGCS", b"", b"$PGRMZ", b"PGCS,1,0100"])
    elif k < 0.12: body = b"$PGCS," + R.choice([b"0", b"2", b"x", b""]) + b",0100"
    else:
        hx = R.choice([b"0000", b"0001", b"EA60", b"EA61", b"FFFF", b"FFFE", b"00", b"zz", b"", b"1", b"03FF", b"ffff",
                       b"%04X" % R.randrange(65536), b"%04X" % R.randrange(65536), b"%04X" % R.randrange(65536)])
        body = b"$PGCS,1," + R.choice([b"0", b"", b"x"]) + b"," + hx + R.choice([b"", b",5", b",1,2"])
    emit("nmea", "v", h(nmea_line(body, R.random())))
for i in range(cnt(N)):
    k = R.random()
    if k < 0.05: body = R.choice([b"$GPGGA,1,2", b"$PGRMX", b"", b"PGRMZ,10,f,3"])
    else:
        val = R.choice([b"0", b"1", b"-12", b"1000", b"1234.5", b"-0.5", b"99999", b"abc", b"", b"1e3", b"%d" % R.randrange(-500, 20000), b"%.1f" % R.uniform(-500, 20000)])
        unit = R.choice([b"f", b"F", b"m", b"M", b"", b"x"])
        body = b"$PGRMZ," + val + b"," + unit + R.choice([b"", b",3", b",2,1"])
    emit("nmea", "i", h(nmea_line(body, R.random())))

# --- Fluege oberhalb der 32768-Byte-Grenze (w25 gemessen: 32455-47789 Byte vor den G-Saetzen, keiner wird erst in den G-Saetzen voll; Grenzfall: Block w25 darunter) ---
for i in range(80):
    FP_CLEAN = True
    fr = dl_frames(R.randrange(2000, 2700))
    emit("idl", scr(ievs(fr, 0, 0)), "-", u16(), R.choice([0, 1, 0x1000, R.randrange(1 << 32)]))
FP_CLEAN = False
# --- w25: Fluege, deren G-Saetze die 32768-Byte-Puffergrenze ueberschreiten (von den 80 Fluegen oben trifft das keiner).
# Gueltige Signatur (1024 Bit = 268 Byte), eigener Zufallsstrom je Flug (R bleibt fuer die folgenden Faelle unveraendert).
# W25_FLUEGE: (Startwert, Zahl der Fixe). VLIMI_W25=1: nur diese Zeilen ausgeben (extra_vlimi.sh).
def w25_flug(seed, nfix):
    global R, FP_CLEAN
    alt = R, FP_CLEAN
    R, FP_CLEAN = random.Random(seed), True
    while True:
        d = bytearray(zdata(1024))
        d[2:4] = (4711).to_bytes(2, "little")                      # Seriennummer != 0
        d[768 + 8:768 + 12] = nfix.to_bytes(4, "little")
        d[864 + 2:864 + 4] = (1024).to_bytes(2, "little")          # RSA-Bits
        d[864 + 157] = 0                                           # nicht manipuliert
        if len(rle(d)) <= 1024: break
    fr = [ifr(0x30, flash_payload(bytes(d)), p3=1024)]
    R = random.Random(seed + 1)   # Fixe unabhaengig vom Kopf: mehr Fixe verlaengern denselben Flug
    fixes = b"".join(mkfix(R.choice([2, 2, 2, 2, 2, 2, 4, 0])) for _ in range(nfix))
    fixes = bytes(8 if x == 0 else 247 if x == 255 else x for x in fixes)
    for off in range(0, len(fixes), 2048):
        part = fixes[off:off + 2048]
        fr.append(ifr(0x30, flash_payload(part), p3=len(part)))
    line = ("idl", scr(ievs(fr, 0, 0)), "-", 4711, 0x1000)
    R, FP_CLEAN = alt
    return line
W25_FLUEGE = [(25001, n) for n in (1928, 1934, 1940, 1900, 1980)]   # gemessen 32591/32675/32758 Byte vor den G-Saetzen (Treffer), darunter, darueber
w25_von = len(lines)
for seed, nfix in W25_FLUEGE:
    emit(*w25_flug(seed, nfix))
if os.environ.get("VLIMI_W25"):
    print("\n".join(lines[w25_von:]))
    sys.exit(0)
# --- grosse Fluege (IGC-Datei groesser als der 32768-Byte-Puffer des BufferedOutputStream) ---
for i in range(max(6, cnt(N) // 40)):
    nf = R.choice([700, 900, 1200, 2500, 4000])
    FP_CLEAN = True
    fr = dl_frames(nf)
    if i % 3 == 2: fr = fr[:R.randrange(len(fr) // 2, len(fr) + 1)]
    ev = ievs(fr, 0, 0)
    emit("idl", scr(ev), R.choice(["-", "-", "chunk=3", "baud=115200"]), u16(), R.choice([0, 1, 0x1000, R.randrange(1 << 32)]))
    good = R.random() < 0.9
    fr = dl_frames(nf)
    ev = conn_phase(good=good) + (ievs(fr, 0, 0) if good else [])
    emit("idevdl", scr(ev), R.choice(["-", "-", "chunk=3", "baud=115200"]), R.choice([0, 1, 0x1000, R.randrange(1 << 32)]))
FP_CLEAN = False

# --- cova15: Pufferkante direkt (ibos): Writes der Groesse n, F = Flush; Ende Flush+Commit (c) oder nur Zerstoerer (n) ---
def ibos_cases():
    B = 32768
    c = []
    for t in (B - 1, B, B + 1):
        c.append(str(t))                              # ein Write genau an der Kante
        c.append("%d,1" % t)
        c.append("%d,%d" % (t, B))
        c.append("%d,%d" % (t - 1, 1))                # Summe t in zwei Stuecken
        c.append("1,%d" % (t - 1))
        c.append("100,%d" % (t - 100))
        c.append("%d,%d,1" % (t - 100, 100))
        c.append("%d,%d,%d" % (t // 2, t - t // 2, 5))
        c.append("%d,F,%d" % (t, t))
        c.append("%d,%d,%d" % (t, t, t))
    c += ["0", "0,0", "1", "F", "F,F,5", "5,F,F", B * 2 + 3, "%d,%d" % (B + 2, B), "%d,%d" % (B * 2, 1), "%d,1,%d" % (B, B + 1),
          "10000,10000,10000,10000", "10000,10000,10000,10000,10000,10000,10000", "20000,20000,20000,20000", "%d,%d,%d,%d" % (B, B, B, B),
          "%d,F,%d,F,%d" % (B - 1, B, B + 1), "%d,%d,F" % (B - 3, 3), "%d,%d,F" % (B - 3, 4), "%d,%d,F,%d" % (B, 1, B)]
    rr = random.Random(150)
    for _ in range(60):
        k = rr.randrange(1, 7); parts = []
        for _ in range(k):
            parts.append(rr.choice([rr.randrange(0, 70), rr.randrange(0, 40000), B - rr.randrange(0, 4), B + rr.randrange(0, 4), rr.randrange(15000, 20000)]))
        # Summe gezielt auf Kante legen: letztes Stueck ergaenzt auf B-1..B+1
        if rr.random() < 0.6:
            tot = sum(parts[:-1]); tgt = B + rr.choice([-1, 0, 1])
            if tgt - tot > 0: parts[-1] = tgt - tot
        sq = []
        for x in parts:
            sq.append(str(x))
            if rr.random() < 0.15: sq.append("F")
        c.append(",".join(sq))
    return [str(x) for x in c]
for cs in ibos_cases():
    emit("ibos", cs, "c")
    if sum(cs.encode()) % 5 == 0 or cs.count(",") == 0: emit("ibos", cs, "n")

# Fuzz-Funde (cova15): Eingaben, die in der Referenz vc_len0_guard_pass2 (vlconv.cpp Laenge-0-Waechter Durchlauf 2) ausloesen
import os as _os
_fp = _os.path.join(_os.path.dirname(_os.path.abspath(__file__)), "fund_vlconv.txt")
if _os.path.exists(_fp):
    for _l in open(_fp).read().splitlines():
        if _l.strip(): lines.append(_l.strip())

print("\n".join(lines))
