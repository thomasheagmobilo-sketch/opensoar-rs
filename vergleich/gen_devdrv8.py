#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-2.0-or-later
# Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
# Generator für drv_devdrv8 (w8d: EW). Zeilenformat: siehe drv_devdrv8.cpp.
# Namen der Wegpunkte nur gültiges UTF-8 (EW.cpp wird auf dem Mac mit -funsigned-char gebaut wie Android, siehe bau_ref_mac.sh).
import random, sys
R = random.Random(20261207)
N = int(sys.argv[1]) if len(sys.argv) > 1 else 2000
out = ["reg 0 0 0 -"]

def hx(b):
    return b.hex() if b else "-"
def g(x):
    x = float(x)
    return repr(x) if x == x and abs(x) != float("inf") else ("nan" if x != x else ("inf" if x > 0 else "-inf"))

ASCII = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789 -_.%*#$,;:!?/\\"
UNI = ["ä", "ö", "ü", "ß", "Ä", "é", "€", "日", "本", "語", "😀", "ñ", "Ж"]
def wname():
    k = R.random()
    if k < 0.04: return b""
    n = R.choice([1, 2, 3, 4, 5, 6, 6, 7, 8, 9, 12, 30])
    if k < 0.55:
        s = "".join(R.choice(ASCII) for _ in range(n))
    else:
        s = "".join(R.choice(UNI) if R.random() < 0.5 else R.choice(ASCII) for _ in range(n))
        if R.random() < 0.3: s = "".join(R.choice(ASCII) for _ in range(R.choice([4, 5]))) + R.choice(UNI)
        if R.random() < 0.15: s = R.choice(UNI) * R.choice([2, 3, 4])
    return s.encode("utf-8")
def pname(maxn):
    n = R.choice([0, 1, 5, 8, 11, 12, 13, 14, 20, maxn - 1, maxn, maxn + 5])
    s = "".join(R.choice(ASCII + "".join(UNI)) for _ in range(n)).encode("utf-8")
    if R.random() < 0.1 and s: s = s[:R.randrange(0, len(s))]   # evtl. mitten im Zeichen abgeschnitten (kein Einfluss auf Rahmen, nur Byteweise)
    return s
def deg(maxv):
    k = R.random()
    if k < 0.35: v = R.uniform(0, maxv)
    elif k < 0.55: v = R.randrange(0, int(maxv)) + R.randrange(0, 60000) / 60000.0 + R.choice([0, 0.5e-5, 1e-5, 0.9999e-5, 1.5e-6])
    elif k < 0.70: v = R.randrange(0, int(maxv)) + R.choice([0.0, 1/60.0, 59/60.0, 0.9999999, 0.5, 0.05, 0.000167, 0.00016667])
    elif k < 0.85: v = R.choice([0.0, maxv, 90.0, 180.0, 359.99, 1000.5, 12345.678, 3e9, 1e20, 1e300, float("inf"), float("nan"), 2147483647.0, 2147483648.5, 4294967296.7])
    else: v = R.uniform(0, 5)
    return v * R.choice([1, 1, -1, -1, 1])
def port():
    r = R.random()
    if r < 0.6: return "0"
    if r < 0.75: return "%d" % R.choice([1, 2, 3, 5, 7])
    if r < 0.85: return "%d:%d" % (R.choice([0, 1, 5]), R.choice([100, 400, 700, 999, 1500]))
    return "%d:0:%d" % (R.choice([0, 1, 4]), R.randrange(1, 14))
def baud(): return R.choice(["0", "9600", "9600", "4800", "38400", "115200", "1"])
def cancel(): return R.choice(["0"] * 8 + [str(R.randrange(1, 40))])

def chunk(b):
    # Antwort evtl. in Stücken
    if R.random() < 0.2 and len(b) > 1:
        k = R.randrange(1, len(b)); return "b%s/b%s" % (b[:k].hex(), b[k:].hex())
    return "b" + b.hex()
def reply(tok):
    k = R.random()
    if k < 0.05: return "T"
    if k < 0.08: return chunk(b"NO\r")
    if k < 0.10: return chunk(tok[:-1])         # unvollständig
    if k < 0.14: return "A%d/%s" % (R.choice([1500, 2500, 1999, 2001]), chunk(tok))  # Uhr läuft vor der Antwort ab
    if k < 0.17: return chunk(b"zz" + tok)
    if k < 0.20: return chunk(tok + tok)        # Rest bleibt im Puffer
    return chunk(tok)
def failing():
    k = R.random()
    if k < 0.75: return "T/T"
    if k < 0.85: return "b" + b"junk".hex() + "/T"
    # Flush-Phase: Daten treffen weiter ein, die Uhr läuft (Gesamtzeit 500 ms, Einzelwartezeit 100 ms)
    d = R.choice([60, 100, 120, 150, 200, 250])
    return "T/" + "/".join("b6a/A%d" % d for _ in range(R.randrange(2, 9))) + "/T"
def decl_line():
    nf = R.choice([0, 0, 0, 1, 2, 3, 4, 5, 6])
    parts = []
    for _ in range(nf): parts.append(failing())
    if nf >= 9: parts = ["T/T"] * 9
    elif R.random() < 0.97: parts.append(reply(b"IO Mode.\r"))
    ntp = R.choice([0, 1, 2, 3, 4, 5, 6, 7, 8, 9])
    for _ in range(1 + 6 + ntp): parts.append(reply(b"OK\r"))
    if R.random() < 0.1 and len(parts) > 3: parts = parts[:R.randrange(2, len(parts))]
    tps = []
    for _ in range(ntp):
        tps.append("%s:%s:%s" % (g(deg(90)), g(deg(180)), hx(wname())))
    a = [hx(pname(64)), hx(pname(32)), hx(pname(32))] + tps
    return "decl %s %s %s %s %s" % (port(), cancel(), baud(), "/".join(parts) if parts else "-", " ".join(a))

for _ in range(N):
    if R.random() < 0.04:
        out.append("link %s %s %s -" % (port(), cancel(), baud()))
    else:
        out.append(decl_line())
for d in (60, 100, 124, 125, 126, 150, 166, 167, 200, 250):
    for n in (2, 3, 4, 5, 6, 8, 9):
        out.append("decl 0 0 0 %s - - - 47.5:8.5:%s" % ("/".join(["T/" + "/".join(["b6a/A%d" % d] * n) + "/T", "b" + b"IO Mode.\r".hex()] + ["b" + b"OK\r".hex()] * 8), hx(b"ab")))
# gezielte Fälle: genau 8, 9 Fehlversuche; Namen an der UTF-8-Grenze; ASCII-Namen gleich/länger 6; Index 6/7
ok = "b" + b"OK\r".hex()
io = "b" + b"IO Mode.\r".hex()
for k in (0, 1, 7, 8, 9, 10):
    out.append("decl 0 0 9600 %s %s %s %s 47.5:8.5:%s" % ("/".join(["T/T"] * k + [io] + [ok] * 7) if k else "/".join([io] + [ok] * 7), hx(b"Pilot"), hx(b"ASW 28"), hx(b"D-1234"), hx(b"ab")))
for k in (8, 9):
    out.append("decl 0 0 0 %s - - - 47.5:8.5:%s" % ("/".join(["T/T"] * k + [io] + [ok] * 8), hx(b"ab")))
for nm in (b"abcdef", b"abcdefg", b"abcde", "abcdä".encode(), "abcdeä".encode(), "abää".encode(), "abc日".encode(), "\U0001F600\U0001F600".encode(), b"a"):
    out.append("decl 0 0 0 %s - - - 1.5:2.5:%s" % ("/".join([io] + [ok] * 8), hx(nm)))
for n in (6, 7, 8):
    out.append("decl 0 0 0 %s - - - %s" % ("/".join([io] + [ok] * (7 + n)), " ".join("%s:%s:%s" % (g(10.5 + i), g(-20.25 - i), hx(b"WP%d" % i)) for i in range(n))))
# Minutenrundung: (tmp-Grad)*60000 und (int)/10 an den Kanten
for lat in (47.0 + 0.0000999, 47.0 + 0.0001, 47.0 + 0.0001001, 47.0 + 59.9999/60, 47.0 + 5/60.0, -47.0 - 0.0001, 0.0, -0.0):
    out.append("decl 0 0 0 %s - - - %s:%s:%s" % ("/".join([io] + [ok] * 8), g(lat), g(-8.0 - 0.0001), hx(b"X")))
print("\n".join(out))
