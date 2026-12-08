#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-2.0-or-later
# Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
# Generator für drv_k14_eos (LX Eos/Era: Deklaration, Flugliste, Download). Zeilenformat: siehe drv_k14_eos.cpp.
import random, struct, sys
R = random.Random(20261209)
N = int(sys.argv[1]) if len(sys.argv) > 1 else 2000
def crc8(data, crc=0xFF):
    for d in data:
        for _ in range(8):
            tmp = crc ^ d
            crc = (crc << 1) & 0xFF
            d = (d << 1) & 0xFF
            if tmp & 0x80: crc ^= 0x69
    return crc
def seg(b): return "b" + b.hex()
def split(b):
    """Antwort in einen oder mehrere Segmente zerlegen (Teilantworten)"""
    if len(b) > 1 and R.random() < 0.25:
        out = []
        while b:
            n = R.choice([1, 2, 5, 17, 60, 255]); out.append(seg(b[:n])); b = b[n:]
        return out
    return [seg(b)]
def hx(b): return b.hex() if b else "-"
def text(maxn):
    n = R.choice([0, 1, 3, 8, 12, 18, 19, maxn, maxn + 5, 40])
    return bytes(R.choice(b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghij0123456789 .-_") for _ in range(n))
def port():
    r = R.random()
    if 0.8 <= r < 0.86: return "0:0:0:0:1:%d" % R.randrange(1, 40)   # Lesefehler beim n-ten Read
    return "0" if r < 0.8 else R.choice(["0:0:1", "0:0:2", "0:0:5", "7", "0:300", "0:1100", "3:0:0:2", "0:0:0:0:0", "5", "40"])
def cancel(): return R.choice(["0"] * 14 + [str(R.randrange(1, 60))])
def ack_segs():
    """Antwort auf einen Schreibvorgang: Flush-Timeout, dann Quittung (mit Fehlerfällen)"""
    k = R.random()
    if k < 0.04: return ["T", "T"]                       # keine Quittung
    if k < 0.07: return ["T", seg(b"\x15"), "T"]          # NAK
    if k < 0.09: return ["T", seg(b"\x15\x06")]           # NAK dann ACK im selben Segment
    if k < 0.12: return ["T", seg(bytes(R.randrange(0, 256) for _ in range(R.randrange(1, 6))) + b"\x06")]  # Rauschen davor
    if k < 0.13: return ["A4000", "T", seg(b"\x06")]
    return ["T", seg(b"\x06")]
def mutate(b, p):
    """Antwort verfälschen: CRC/Bytes/abschneiden"""
    b = bytearray(b)
    k = R.random()
    if k < p and b: b[-1] ^= R.randrange(1, 256)           # CRC falsch
    elif k < p * 1.4 and b: b[R.randrange(len(b))] ^= 1 << R.randrange(8)
    elif k < p * 1.8: b = b[:R.randrange(0, len(b) + 1)]      # abgeschnitten
    return bytes(b)

def op_decl():
    n = R.choice([0, 1, 2, 2, 3, 3, 4, 5, 8, 9, 10, 10, 11, 12])
    wps = []
    for _ in range(n):
        lat = R.choice([R.uniform(-90, 90), 48.1234567, -33.8, 0.0, 89.99999, R.uniform(-1, 1), 52.5])
        lon = R.choice([R.uniform(-180, 180), 11.5, -122.4, 0.0, 179.99999, R.uniform(-1, 1), 13.4])
        name = R.choice([b"", b"ABC", b"Wende", b"12345678", b"123456789", b"a\xc3\xa4b", text(20)])
        shape = R.randrange(0, 4)
        radius = R.choice([0, 500, 1500, 3000, 10000, 50000, R.randrange(0, 5000000), 4294967295])
        elev = R.choice(["-", "-", "0", "123.4", "1500.5", "-30.25", "99999.9", "1e10"])
        wps.append("%.9f:%.9f:%s:%d:%d:%s" % (lat, lon, hx(name), shape, radius, elev))
    hdr = [hx(text(19)), hx(text(12)), hx(text(8)), hx(text(4))]
    segs = []
    for _ in range(n + 2 if 2 <= n <= 10 else 1):
        a = ack_segs(); segs += a
        if a[-1] == "T": break
        if R.random() < 0.03: break
    return "ee %s %s 9600 %s edecl %s %s" % (port(), cancel(), "/".join(segs) if segs else "-", " ".join(hdr), " ".join(wps)) if wps else \
           "ee %s %s 9600 %s edecl %s" % (port(), cancel(), "/".join(segs) if segs else "-", " ".join(hdr))

def info(idx, good_only):
    jul = R.choice([2440588, 2458850, 2459000, 2500000, 0, 1721426, R.randrange(0, 500000000), 2461000 + idx])
    if good_only: jul = 2458850 + idx
    to = R.choice([0, 3600, 43200, 86399, R.randrange(0, 86400)])
    la = R.choice([0, 7200, 86399, R.randrange(0, 86400)])
    if good_only: to, la = R.randrange(0, 86400), R.randrange(0, 86400)
    size = R.choice([0, 1, 512, 1000, 123456, R.randrange(0, 2 ** 32)])
    body = bytes([6]) + struct.pack("<H", R.randrange(0, 65536)) + bytes(R.randrange(0, 256) for _ in range(10)) \
        + struct.pack("<III", jul, to, la) + bytes(R.randrange(0, 256) for _ in range(12 + 12 + 8 + 8 + 2 + 2 + 2 + 16 + 2)) + struct.pack("<I", size)
    return body + bytes([crc8(body)])

def reply_segs(msg, p_bad):
    """Ein Versuch: Flush-Timeout + Antwort (evtl. verfälscht); bis zu 5 Versuche mit Fehlern, dann gut"""
    out = []
    bad_runs = 0
    while R.random() < p_bad * 3 and bad_runs < 5:
        if R.random() < 0.15 and len(msg) > 1:   # abgeschnitten + dauerhaftes Timeout (6 x 500 ms): full_read_single scheitert
            out += ["T"] + split(msg[:R.choice([R.randrange(1, len(msg)), len(msg) - 1])]) + ["T"] * 7
        else:
            out += ["T"] + split(mutate(msg, 1.0)) if R.random() < 0.8 else ["T", "T"]
        bad_runs += 1
    if bad_runs < 5: out += ["T"] + split(msg)
    return out

def op_list():
    n = R.choice([0, 1, 2, 3, 5, 8, 20, 127, 128, 129, 200, 255])
    if R.random() < 0.7: n = R.choice([0, 1, 2, 3, 5, 8, 20])
    good_only = R.random() < 0.7
    segs = []
    cnt = bytes([6, n]); cnt += bytes([crc8(cnt)])
    if R.random() < 0.06: segs += ["T"] + split(cnt[:R.randrange(1, 3)]) + ["T"] * 7   # abgeschnittene Anzahl
    else: segs += ["T"] + split(mutate(cnt, 0.12))
    for i in range(1, min(n, 128) + 1):
        msg = info(i, good_only)
        segs += reply_segs(msg, 0.0 if good_only else 0.1)
    return "ee %s %s 9600 %s elist" % (port(), cancel(), "/".join(segs) if segs else "-")

def op_dl():
    fid = R.choice([1, 2, 5, 65535, R.randrange(0, 65536)])
    size = R.choice([0, 1, 100, 512, 1000, 1500, 3000, 5000, 20000, R.randrange(0, 4000)])
    flaw = R.random() < 0.5
    blocks, rem, bid = [], size, 0
    segs = []
    guard = 0
    while rem > 0 and guard < 200:
        guard += 1
        bs = min(rem, R.choice([100, 250, 512, 700]))
        data = bytes(R.choice(b"ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789,.\r\n") for _ in range(bs))
        bid_sent = bid
        sz = bs
        if flaw:
            k = R.random()
            if k < 0.04: bid_sent = (bid + 1) & 0xFFFF
            elif k < 0.06: sz = bs + R.choice([1, 10, 700])       # Länge im Kopf größer als gelieferte Daten
            elif k < 0.07: data = data + b"X" * (rem + 5); sz = len(data); bs = sz  # Oversize
            elif k < 0.08: bs = 0; data = b""; sz = 0             # leerer Block
        head = bytes([6]) + struct.pack("<HH", sz, bid_sent)
        body = head + data
        msg = body + bytes([crc8(body)])
        segs += ["T"] + ack_segs()[1:] if False else []
        segs += reply_segs(msg, 0.1 if flaw else 0.0)
        rem -= bs; bid += 1
        if bs == 0: break
    ok = R.choice(["ok"] * 9 + ["bad"])
    return "ee %s %s 9600 %s edl %d %d %s" % (port(), cancel(), "/".join(segs) if segs else "-", fid, size, ok)

out = []
while len(out) < N:
    k = R.random()
    line = (op_decl() if k < 0.38 else op_list() if k < 0.68 else op_dl())
    out.append(line)
    if R.random() < 0.05:   # Abbruch-Reihe: dieselbe Zeile mit Abbruch nach 1..25 Abfragen -> jede Stelle, an der Cancelled durchgereicht wird
        t = line.split(' ')
        for c in range(1, 26):
            t[2] = str(c); out.append(' '.join(t))
out = out[:N]
print("\n".join(out))
