#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-2.0-or-later
# Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
# Generator für drv_k14_nmear (PortNMEAReader). Zeilenformat: siehe drv_k14_nmear.cpp.
import random, sys
R = random.Random(20261207)
N = int(sys.argv[1]) if len(sys.argv) > 1 else 2000
def cs(b):
    if b[:1] in (b"$", b"!"): b = b[1:]
    c = 0
    for x in b: c ^= x
    return c
BODY = ["GPGGA,123519,4807.038,N,01131.000,E,1,08,0.9,545.4,M,46.9,M,,", "PLXVF,1.0,2.0", "LXWP0,Y,222.3,1665.5,1.71", "GPRMC,225446,A,4916.45,N,12311.12,W,000.5,054.7,191194,020.3,E",
        "PFLAU,1,1,1,1,0", "A", "", "X*Y", "$A", "!B", "PDVMC,1,2,3,4,5"]
def body():
    k = R.random()
    if k < 0.7: return R.choice(BODY).encode()
    n = R.choice([0, 1, 5, 20, 100, 200, 250, 254, 255, 256, 300])
    return bytes(R.choice(b"ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789,.-+ ") for _ in range(n))
def good(b):
    return b"$" + b + b"*%02X" % cs(b)
def frame():
    b = body()
    k = R.random()
    if k < 0.55: return good(b)
    if k < 0.65: return b"$" + b + b"*%02x" % cs(b)                   # kleine Hexziffern
    if k < 0.72: return b"$" + b + b"*%02X" % (cs(b) ^ R.randrange(1, 256))   # falsche Summe
    if k < 0.77: return b"$" + b + R.choice([b"*+", b"* ", b"*-", b"*0x", b"*g1", b"*\x00", b"*1", b"*", b"*\t5", b"*-1", b"*+F", b"* F"]) + R.choice([b"", b"5", b"F", b"\r\n"])
    if k < 0.82: return b + b"*" + (b"%02X" % cs(b))                  # ohne '$'
    if k < 0.86: return b"\r\n" + good(b) + b"\r\n"
    if k < 0.90: return b"$" + b + b"\x00" + b"zz*%02X" % cs(b + b"\x00" + b"zz")   # NUL in der Zeile
    if k < 0.94: return good(b) + good(R.choice(BODY).encode())       # zwei Zeilen
    return bytes(R.randrange(256) for _ in range(R.randrange(0, 40)))
def script():
    segs = []
    for _ in range(R.randrange(1, 8)):
        k = R.random()
        if k < 0.07: segs.append("T")
        elif k < 0.12: segs.append("A%d" % R.choice([50, 150, 1000, 4000, 6000]))
        else:
            data = b"".join(frame() for _ in range(R.choice([1, 1, 1, 2, 3])))
            while data:
                n = R.choice([1, 2, 3, 7, 40, 100, 256, 300, 1000]) if R.random() < 0.35 else len(data)
                segs.append("b" + data[:n].hex()); data = data[n:]
    return "/".join(segs) if segs else "-"
def cmds():
    out = []
    for _ in range(R.randrange(1, 6)):
        k = R.random()
        if k < 0.55: out.append("r%d" % R.choice([0, 10, 100, 1000, 5000]))
        elif k < 0.85:
            pre = R.choice([b"", b"GPGGA,", b"PLXVF", b"LX", b"A", b"X*", b"$", b"PFLAU,1", b"GPRMC"])
            out.append("e%s:%d" % (pre.hex(), R.choice([0, 10, 100, 1000, 5000])))
        else: out.append("f")
    return " ".join(out)
def port():
    r = R.random()
    return "0" if r < 0.85 else R.choice(["0:0:1", "2"])
out = []
for _ in range(N):
    out.append("nr %s %s 9600 %s %s" % (port(), R.choice(["0"] * 12 + [str(R.randrange(1, 12))]), script(), cmds()))
# gezielte Fälle: Puffer genau 256 Byte voll ohne Zeile; Zeile genau 256; Prüfsummen-Randfälle
for n in (250, 252, 253, 254, 255, 256, 257, 300):
    out.append("nr 0 0 0 %s r1000 r1000" % "/".join(["b" + (b"$" + b"A" * (n - 1)).hex(), "b" + b"*00".hex()]))
    out.append("nr 0 0 0 %s r1000 r1000" % "/".join(["b" + (b"A" * n).hex(), "b" + good(b"X").hex()]))
    out.append("nr 0 0 0 b%s r1000 r1000" % good(b"B" * (n - 4)).hex())
print("\n".join(out))
