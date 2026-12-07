#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-2.0-or-later
# Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
# Generator für drv_k14_nano (LXNAV Nano: Deklaration, Flugliste, Download). Zeilenformat: siehe drv_k14_nano.cpp.
import random, sys
R = random.Random(20261208)
N = int(sys.argv[1]) if len(sys.argv) > 1 else 2000
def cs(b):
    if b[:1] in (b"$", b"!"): b = b[1:]
    c = 0
    for x in b: c ^= x
    return c
def good(b): return b"$" + b + b"*%02X\r\n" % cs(b)
def bad(b): return b"$" + b + b"*%02X\r\n" % (cs(b) ^ R.randrange(1, 256))
def fr(b, p_bad=0.0):
    k = R.random()
    if k < p_bad: return bad(b)
    if k < p_bad + 0.03: return b[:R.randrange(0, len(b) + 1)]        # abgeschnitten, ohne '$'
    if k < p_bad + 0.05: return good(b)[:R.randrange(1, len(good(b)))]  # mitten abgeschnitten
    return good(b)
def seg_list(data):
    segs = []
    while data:
        n = R.choice([1, 2, 5, 17, 60, 255, 256, 300]) if R.random() < 0.25 else len(data)
        segs.append("b" + data[:n].hex()); data = data[n:]
    return segs
def noise(segs, rate=0.06):
    out = []
    for s in segs:
        r = R.random()
        if r < rate / 2: out.append("T")
        elif r < rate: out.append("A%d" % R.choice([100, 1900, 2100, 4000]))
        out.append(s)
    return out
def text(maxn, ascii_only=True):
    n = R.choice([0, 1, 3, 8, 12, 20, maxn - 1, maxn, maxn + 5, 100])
    al = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789 .-_,*$"
    return bytes(R.choice(al) for _ in range(n))
def junk(segs):
    """Zeile '$AAAA...' ohne '*', laenger als der 256-Byte-Puffer: ReadLine liefert nullptr"""
    if R.random() < 0.08:
        segs.insert(R.randrange(len(segs) + 1), "b" + (b"$" + b"A" * R.choice([255, 256, 300])).hex())
    return segs
def hx(b): return b.hex() if b else "-"
def port():
    r = R.random()
    if 0.8 <= r < 0.86: return "0:0:0:0:1:%d" % R.randrange(1, 40)   # Lesefehler beim n-ten Read
    return "0" if r < 0.8 else R.choice(["0:0:1", "0:0:2", "0:0:5", "7", "0:300", "0:1100", "3:0:0:2", "0:0:0:0:0"])
def cancel(): return R.choice(["0"] * 14 + [str(R.randrange(1, 40))])

def op_decl():
    n = R.choice([0, 1, 2, 3, 3, 4, 5, 8, 12])
    total = 9 + n
    wps = []
    for _ in range(n):
        lat = R.choice([R.uniform(-90, 90), 48.1234567, -33.8, 0.0, 89.99999, R.uniform(-1, 1)])
        lon = R.choice([R.uniform(-180, 180), 11.5, -122.4, 0.0, 179.99999, R.uniform(-1, 1)])
        name = R.choice([b"", b"ABC", b"Wendepunkt 1", b"a\xc3\xa4b", text(60), bytes(R.choice(b"abcXYZ019 -") for _ in range(R.choice([100, 112, 120, 127, 128, 130, 200])))])
        wps.append("%.9f:%.9f:%s" % (lat, lon, hx(name)))
    now = R.choice([0, 86399, 1700000000, 1000000000, 1234567890, R.randrange(0, 4000000000)])
    hdr = [hx(text(64)), hx(text(64)), hx(text(32)), hx(text(32)), hx(text(8))]
    if R.random() < 0.15: hdr[R.randrange(0, 5)] = hx(bytes(R.choice(b'abcXYZ019 -') for _ in range(R.choice([220, 225, 226, 227, 228, 236, 240, 250, 260]))))   # Zeile an der 255-Grenze
    # Antworten: Zeile r bestätigen; Fehlerarten
    segs = []
    upto = R.choice([total] * 6 + [R.randrange(0, total + 1)])
    for r in range(1, upto + 1):
        k = R.random()
        body = b"PLXVC,DECL,C,%d" % r
        if k < 0.06: body = b"PLXVC,DECL,C,%d" % (r + 1)           # falsche Zeile
        elif k < 0.10: body = b"PLXVC,DECL,C,%d,OK" % r            # mit Zusatz nach Komma
        elif k < 0.13: body = b"PLXVC,DECL,C,%dX" % r              # Zeichen direkt nach Zahl
        elif k < 0.15: body = b"PLXVC,DECL,C,%d0" % r              # anderer Zeilenindex mit gleichem Präfix
        elif k < 0.17: body = b"PLXVC,DECL,W,%d" % r               # Echo des Schreibens
        if R.random() < 0.05: segs.append("b" + good(b"GPGGA,1,2,3").hex())
        segs += seg_list(fr(body, 0.05))
    segs = noise(junk(segs), 0.05)
    return "nn %s %s 9600 %s decl %d %s %s" % (port(), cancel(), "/".join(segs) if segs else "-", now, " ".join(hdr), " ".join(wps)) if wps else \
           "nn %s %s 9600 %s decl %d %s" % (port(), cancel(), "/".join(segs) if segs else "-", now, " ".join(hdr))

def date_s():
    k = R.random()
    if k < 0.6: return "%02d.%02d.%d" % (R.randrange(1, 29), R.randrange(1, 13), R.choice([2019, 2020, 2024, 2025, 1999]))
    if k < 0.7: return "%d.%d.%02d" % (R.randrange(1, 29), R.randrange(1, 13), R.randrange(0, 100))
    return R.choice(["00.00.0000", "31.13.2020", "1.1", "1.1.", "1.1.2020.", "a.b.c", "32.1.2020", "29.02.2019", "01.01.1850", "01.01.2200", "", "1,1,2020", "05.07.20xx", "300.1.2020", "1.1.70000"])
def time_s():
    k = R.random()
    if k < 0.6: return "%02d:%02d:%02d" % (R.randrange(0, 24), R.randrange(0, 60), R.randrange(0, 60))
    return R.choice(["24:00:00", "12:60:00", "12:00:60", "1:2", "1:2:", "a:b:c", "", "12:00:00:00", "99:99:99", "256:1:1", "12:00:5x"])
def fname():
    return R.choice([b"A1B2C3D4.IGC", b"x", b"2020-01-01.IGC", b"0123456789ABCDEF", b"0123456789ABCDE", b"", b"A B", b"VERYLONGFILENAME12345.IGC"])
def rec(i, good_only=False):
    f = fname() if not good_only or R.random() < 0.1 else b"F%d.IGC" % i
    if good_only:
        d, s, e = "%02d.%02d.%d" % (R.randrange(1, 29), R.randrange(1, 13), 2020), "%02d:%02d:%02d" % (R.randrange(0, 24), R.randrange(0, 60), R.randrange(0, 60)), "%02d:%02d:%02d" % (R.randrange(0, 24), R.randrange(0, 60), R.randrange(0, 60))
        if f == b"": f = b"F1.IGC"
    else:
        d, s, e = date_s(), time_s(), time_s()
    first = R.choice([b"1", b"0", b"", b"x"])
    return b"PLXVC,LOGBOOK,A,%s,%d,%s,%s,%s,%s" % (first, i, f, d.encode(), s.encode(), e.encode())

def op_list():
    n = R.choice([0, 1, 2, 3, 7, 8, 9, 15, 16, 17, 40, 127, 128, 129, 135])
    if R.random() < 0.1: n = R.randrange(0, 20)
    segs = []
    k = R.random()
    if k < 0.45: first = b"PLXVC,LOGBOOKSIZE,A,%d" % n
    elif k < 0.7: first = b"PLXVC,LOGBOOK,A,%d" % n
    elif k < 0.75: first = b"PLXVC,LOGBOOKSIZE,A,%d," % n
    elif k < 0.78: first = b"PLXVC,LOGBOOKSIZE,A,%d,,," % n
    elif k < 0.81: first = b"PLXVC,LOGBOOKSIZE,A,"
    elif k < 0.84: first = b"PLXVC,LOGBOOKSIZE,A,%dx" % n
    elif k < 0.87: first = b"PLXVC,LOGBOOKSIZE,A,-1"
    elif k < 0.89: first = b"PLXVC,LOGBOOKSIZE,A,4294967297"
    elif k < 0.91: first = b"PLXVC,LOGBOOKSIZE,A,2147483648"
    elif k < 0.93: first = b"PLXVC,LOGBOOKSIZE,A,18446744073709551616"
    elif k < 0.95: first = b"PLXVC,LOGBOOKSIZE,A, %d" % n
    else: first = b"PLXVC,LOGBOOK,X,1"
    if R.random() < 0.15: segs += seg_list(good(b"PLXVC,LOGBOOKX,A,3"))   # fremde Zeile mit gleichem Präfix
    segs += seg_list(fr(first, 0.05))
    cnt = n if n < 500 else 0
    gonly = R.random() < 0.8
    i = 1
    while i <= cnt:
        batch = []
        m = min(8, cnt - i + 1)
        for _ in range(m):
            if R.random() < 0.05: batch.append(good(b"GPGGA,1,2,3"))
            batch.append(fr(rec(i, gonly), 0.03)); i += 1
        segs += seg_list(b"".join(batch))
        if R.random() < 0.02: break
    segs = noise(junk(segs), 0.03)
    return "nn %s %s 9600 %s list" % (port(), cancel(), "/".join(segs) if segs else "-")

def op_dl():
    rows = R.choice([1, 2, 3, 10, 31, 32, 33, 34, 40, 65, 100])
    segs = []
    i = 1
    cur_rows = rows
    flaw = R.random() < 0.6
    guard = 0
    if R.random() < 0.25:   # k Fehlantworten (je mit anschliessendem Timeout) vor der richtigen: Wiederholungsgrenze
        for _ in range(R.choice([3, 4, 5, 6, 7])):
            segs += ["b" + good(b"PLXVC,FLIGHT,A,,99,%d,x" % rows).hex(), "T"]
    while i <= rows and guard < 400:
        guard += 1
        nreq = 1 if i == 1 else min(32, rows - i + 1)
        lines = []
        for r in range(i, i + nreq):
            row, cnt = r, cur_rows
            data = bytes(R.choice(b"ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789,.") for _ in range(R.choice([0, 5, 30, 70, 150, 220])))
            if flaw:
                k = R.random()
                if k < 0.03: row = r + 1
                elif k < 0.05: row = max(0, r - 1)
                elif k < 0.07: cnt = cur_rows + 1
                elif k < 0.08: row = 0
                elif k < 0.09: cnt = 0
                elif k < 0.10: row = cnt + 5
            fl = R.choice([b"", b"", b"", b"NAME.IGC"])
            body = b"PLXVC,FLIGHT,A,%s,%d,%d,%s" % (fl, row, cnt, data)
            if flaw and R.random() < 0.04: lines.append(bad(body))
            elif flaw and R.random() < 0.02: lines.append(good(b"GPRMC,1,2"))
            else: lines.append(good(body))
            if flaw and R.random() < 0.02: break
        segs += seg_list(b"".join(lines))
        i += nreq
    segs = noise(junk(segs), 0.04 if flaw else 0.0)
    nm = R.choice([b"A1B2C3D4.IGC", b"x", b"", b"0123456789ABCDEFGH"])
    return "nn %s %s 9600 %s dl %s %s" % (port(), cancel(), "/".join(segs) if segs else "-", hx(nm), R.choice(["ok"] * 9 + ["bad"]))

out = []
while len(out) < N:
    k = R.random()
    line = (op_decl() if k < 0.38 else op_list() if k < 0.7 else op_dl())
    out.append(line)
    if R.random() < 0.05:   # Abbruch-Reihe: dieselbe Zeile mit Abbruch nach 1..25 Abfragen -> jede Stelle, an der Cancelled durchgereicht wird
        t = line.split(' ')
        for c in range(1, 26):
            t[2] = str(c); out.append(' '.join(t))
out = out[:N]
print("\n".join(out))
