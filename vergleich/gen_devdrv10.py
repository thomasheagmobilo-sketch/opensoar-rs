#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-2.0-or-later
# Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
# Generator für drv_devdrv10 (w8e: FreeVario). Zeilenformat: siehe drv_devdrv10.cpp.
# Hinweis: nie mehr als EIN '*' je Zeile (macOS-NMEAChecksum bricht am ersten '*' ab, Android rechnet bis zum letzten),
# und Zahlenwerte für %f unter 1e55 (Original überläuft sonst den 80-Byte-Puffer).
import random, sys
R = random.Random(20261210)
N = int(sys.argv[1]) if len(sys.argv) > 1 else 2000
out = ["reg 0 0 0"]

def g(x):
    x = float(x)
    return repr(float(x)) if x == x and abs(x) != float("inf") else ("nan" if x != x else ("inf" if x > 0 else "-inf"))

def port(mf=12):
    r = R.random()
    if r < 0.6: return "0"
    if r < 0.75: return "%d" % R.choice([1, 2, 3, 5, 7, 16])
    if r < 0.85: return "%d:%d" % (R.choice([1, 2, 5, 20]), R.choice([100, 250, 400, 600, 999, 1500]))   # Zeitgrenze 1 s
    return "%d:0:%d" % (R.choice([0, 1, 4]), R.randrange(1, mf))   # Schreibfehler beim n-ten Aufruf

def cancel(): return R.choice([0, 0, 0, 1, 2, 3, 4, 5, 8])

def xor(b):
    c = 0
    for ch in b: c ^= ch
    return c

# ---- Zahlen-Texte für Felder
def numtxt(pool=None):
    r = R.random()
    if pool and r < 0.5: return R.choice(pool)
    return R.choice([
        repr(round(R.uniform(-5, 25), R.choice([0, 1, 2, 3]))), repr(R.uniform(-100, 2000)), "0", "-0", "0.0", "1", "2.5", "5", "5.0", "20", "20.01", "-0.01", "0.5",
        "100", "50", "50.01", "1013.25", "999", "1500", "1500.01", "500", "499.99", "1e2", "1E-2", "+3", "3.", ".5", "-.5", "00012", "0x10", "0X1p3", "nan", "NAN", "inf", "-inf", "Infinity",
        "1e999", "-1e999", "1e-400", "abc", "", "3x", "3 ", " 3", "3,", "--3", "1.2.3", "\xb3", "12345678901234567890", "99999999999999999999999.5", "1e30", "-1e30"])

def inttxt():
    return R.choice(["0", "1", "2", "-1", "100", "255", "65535", "2147483647", "2147483648", "-2147483648", "-2147483649", "4294967295", "4294967296", "99999999999999999999",
                     "abc", "", "3.5", "0x1F", "017", " 5", "5 ", "+7", "1e3", str(R.randrange(-1000, 1000))])

def mcv(): return R.choice([0.0, 0.5, 1.0, 2.0, 4.9, 4.95, 4.96, 5.0, 5.1, 0.05, 0.1, 0.09, 0.0, 19.95, 20.0, 20.1, -1.0, float("nan"), float("inf"), R.uniform(0, 6)])
def bgv(): return R.choice([0.5, 0.75, 1.0, 0.9, 0.49, 1.01, 0.8, float("nan"), 0.0, R.uniform(0.4, 1.1)])
def qv(): return R.choice([1013.25, 1013.0, 1013.5, 1013.8, 500.0, 499.9, 1500.0, 1500.1, 0.0, float("nan"), 1000.0, 950.0, R.uniform(480, 1520)])

# ---- Sätze
def pfv_items():
    n = R.choice([0, 1, 1, 1, 2, 2, 3, 4, 6, 9])
    its = []
    for _ in range(n):
        k = R.random()
        if k < 0.17: its.append(("M", "S", numtxt(["0", "1", "2", "3.5", "5", "20", "21"])))
        elif k < 0.26: its.append(("M", "U", None))
        elif k < 0.35: its.append(("M", "D", None))
        elif k < 0.44: its.append(("B", "S", numtxt(["0", "10", "20", "50", "51", "100"])))
        elif k < 0.54: its.append(("Q", "S", numtxt(["1013.25", "1013.0", "500", "1500", "499", "1501"])))
        elif k < 0.62: its.append(("F", R.choice("SC"), None))
        elif k < 0.72: its.append(("S", "S", inttxt()))
        elif k < 0.82: its.append(("A", "S", inttxt()))
        elif k < 0.90: its.append((R.choice(["M", "B", "Q", "S", "A", "F"]), R.choice(["U", "D", "X", "s", "SS", "", "C", "S"]), numtxt()))   # falsche Unterbefehle
        else: its.append((R.choice(["X", "m", "MM", "", "Z", "0", "VAR", "\x01", "\xe4"]), R.choice(["S", "U", "", "XX"]), numtxt()))
    return its

def pfv_body():
    f = ["PFV"] if R.random() > 0.03 else R.choice([["PFX"], ["pfv"], ["PFVV"], ["PF"], [""], ["PFV "]])
    for t, s, v in pfv_items():
        f += [t, s]
        if v is not None and not (t in "MBQ" and s in "UDXsF" and R.random() < 0.5): f.append(v)
    r = R.random()
    if r < 0.04: f.append("")          # leeres Schlussfeld
    elif r < 0.07: f.insert(1, "")     # leeres Feld vorn
    elif r < 0.09: f.append("M")       # Befehl ohne Unterbefehl
    return ",".join(f)

def pov_body():
    f = ["POV"]
    n = R.choice([0, 1, 1, 1, 2, 2, 3])
    for _ in range(n):
        c = R.choice(["C", "C", "C", "c", "X", "", "CC", "E"])
        v = R.choice(["STF", "VAR", "stf", "S", "", "ABCD", "ABCDEF", "TO", "STFX", "\xe4\xf6\xfc", "A B", "%s%d", "ÿÿÿÿ"])
        f += [c, v]
    r = R.random()
    if r < 0.15: f.pop()               # Befehl ohne Wert
    if r > 0.93: f.append("")
    return ",".join(f)

def other_body():
    return R.choice(["GPGGA,123519,4807.038,N,01131.000,E,1,08,0.9,545.4,M,46.9,M,,", "PXYZ,1,2,3", "PFV", "POV", "", "P", "PFV,", "POV,", "PFVM,S,1", "POVC,C,STF", "$PFV,M,S,1", "PFV,M,S,1,",
                     "POV,C,STF,C,VAR,M,S,5"])

def hexline(b):
    if isinstance(b, str): b = b.encode("latin-1")
    return b.hex() if b else "-"

def sentence(body):
    bb = body.encode("latin-1") if isinstance(body, str) else body
    c = xor(bb)
    r = R.random()
    if r < 0.60: tail = b"*%02X" % c
    elif r < 0.68: tail = b"*%02x" % c
    elif r < 0.72: tail = b"*%X" % c                       # führende Null fehlt
    elif r < 0.78: tail = b"*%02X" % (c ^ R.choice([1, 2, 4, 0x80, 0xFF, R.randrange(1, 256)]))   # falsche Summe
    elif r < 0.81: tail = b""                              # kein '*'
    elif r < 0.84: tail = R.choice([b"*", b"*ZZ", b"*G1", b"*4", b"*+4B", b"* 4B", b"*0x4B", b"*-4B", b"*4B ", b"*4B\r", b"*4B\r\n", b"*4BZ", b"*100", b"*1FF", b"*0", b"*00", b"*-0", b"*\t0A", b"*0X%02X" % c, b"*+%02X" % c, b"* %02X" % c, b"*%02X\r\n" % c, b"*%02X " % c, b"*%03X" % c, b"*0%02x" % c])
    elif r < 0.90: tail = b"*%02X\r\n" % c if R.random() < 0.5 else b"*%02X\n" % c
    else: tail = b"*%02X" % c
    pre = b"$"
    if R.random() < 0.02: pre = R.choice([b"", b"!", b"$$", b" $"])
    s = pre + bb + tail
    if R.random() < 0.015:   # eingebettetes NUL (C-Zeichenkette endet dort)
        k = R.randrange(1, len(s) + 1); s = s[:k] + b"\x00" + s[k:]
    return s

def init():
    mcav = int(R.random() < 0.6); mc = R.choice([mcv(), mcv(), 2.0, 5.0, 0.0, 0.05, 4.95])
    bav = int(R.random() < 0.6); bg = bgv()
    qa = int(R.random() < 0.6); q = qv()
    fm = R.choice([0, 1, 2])
    return "%d %s %d %s %d %s %d" % (mcav, g(mc), bav, g(bg), qa, g(q), fm)

def parse_line():
    r = R.random()
    if r < 0.62: body = pfv_body()
    elif r < 0.82: body = pov_body()
    else: body = other_body().lstrip("$")
    return "parse %s %d %s %s %s" % (port(), cancel(), R.choice(["1000", "0", "5.5", "123456.5"]), hexline(sentence(body)), init())

def big():  # unter 1e55
    return R.choice([R.uniform(-100, 100), R.uniform(-1000, 20000), 0.0, -0.0, 1e-7, 5e-7, 1.5e-6, 2.5e-7, 0.0000005, 123456789.123456789, 1e15, 1e22, 1e50, 9.9e54, -9.9e54, 4.2e51,
                     float("nan"), float("inf"), float("-inf"), 0.005, 0.015, 0.025, 0.125, 2.675, 1e300 * 0 + 0.045, 12.345, 100.0, 0.07])

def snsr_line():
    return "snsr %s %d 1000 %d %s %s" % (port(), cancel(), int(R.random() < 0.7), g(big()), g(big()))

def calc_line():
    a = [int(R.random() < 0.5), g(big()), int(R.random() < 0.5), g(big()), int(R.random() < 0.6), g(big()), int(R.random() < 0.6), g(R.choice([R.uniform(-80, 60), 0.0, -273.15, 15.0, float("nan"), float("inf"), 1e30])),
         g(R.choice([R.uniform(0, 80), big(), 0.0, 27.7777777])), int(R.random() < 0.6), g(R.choice([R.uniform(0, 80), big(), 0.0, 1e-3, 27.7777777])), g(R.choice([R.uniform(0, 80), big(), 0.0])),
         int(R.random() < 0.5), g(big()), int(R.random() < 0.6), g(R.choice([R.uniform(0, 6), 0.005, 0.015, 0.125, 2.675, 1.005, 2.5, big(), 0.0])), int(R.random() < 0.6), g(R.choice([qv(), big()]))]
    return "calc %s %d 1000 %s" % (port(R.choice([12, 30, 40])), cancel(), " ".join(str(x) for x in a))

def put_line():
    k = R.choice(["pmc", "pbug", "pqnh"])
    v = {"pmc": R.choice([mcv(), R.uniform(0, 5), 0.005, 0.015, 0.125, 2.675, 1.005, big()]),
         "pbug": R.choice([bgv(), R.uniform(0.5, 1.0), 1.0, 0.0, 0.995, 1e-9, big()]),
         "pqnh": R.choice([qv(), big(), 1013.25])}[k]
    return "%s %s %d 1000 %s" % (k, port(), cancel(), g(v))

for _ in range(N):
    r = R.random()
    out.append(parse_line() if r < 0.5 else snsr_line() if r < 0.62 else calc_line() if r < 0.82 else put_line())

# gezielte Fälle: jeder Satztyp und Unterbefehl mit gültiger Prüfsumme und typischem Zustand
def fixed(body, st="1 2.0 1 0.9 1 1013.25 0"):
    b = body.encode("latin-1"); return "parse 0 0 1000 %s %s" % (hexline(b"$" + b + b"*%02X" % xor(b)), st)
for body in ["PFV,M,S,3.5", "PFV,M,S,2.0", "PFV,M,U", "PFV,M,D", "PFV,F,C", "PFV,F,S", "PFV,F,X", "PFV,Q,S,1010.5", "PFV,Q,S,1013.25", "PFV,B,S,20", "PFV,B,S,10", "PFV,S,S,1", "PFV,S,S,x", "PFV,A,S,3", "PFV,A,S,",
             "PFV,M,S,2.0,M,U,M,D,F,C,Q,S,1000,B,S,30,S,S,1,A,S,2", "POV,C,STF", "POV,C,VAR", "POV,C,STF,C,VAR", "POV,C,ABCDEF", "POV,X,STF", "PFV", "PFV,M", "PFV,M,S", "PFV,,", "PFV,M,S,1,"]:
    out.append(fixed(body))
    for st in ("0 0.0 0 0.0 0 0.0 0", "1 4.95 1 0.5 1 500.0 1", "1 0.05 1 1.0 1 1500.0 2", "1 nan 1 nan 1 nan 0", "1 5.0 1 0.75 1 1013.0 0"):
        out.append(fixed(body, st))
# Grenzen von min/max, Vergleichsschwellen
for mc in ("4.9", "4.95", "4.99", "5.0", "0.05", "0.1", "0.0", "nan", "20.0", "inf", "-inf"):
    for cmd in ("PFV,M,U", "PFV,M,D"):
        out.append(fixed(cmd, "1 %s 0 0.0 0 0.0 0" % mc))
for v in ("0", "0.005", "0.01", "0.011", "20", "20.0000001", "-0.0000001", "2.0", "2.01", "2.0099", "2.0101"):
    out.append(fixed("PFV,M,S," + v)); 
for v in ("0", "50", "50.0001", "10", "10.5", "10.99", "-0.001", "49.9999", "100"):
    out.append(fixed("PFV,B,S," + v, "1 2.0 1 0.9 1 1013.25 0"))
for v in ("500", "499.999", "1500", "1500.0001", "1013.25", "1013.7", "1013.75", "1012.75", "1013.76"):
    out.append(fixed("PFV,Q,S," + v))
# Schreibfehler an jeder Stelle der calc-Folge (alle Zweige gueltig / ungueltig)
for wf in range(1, 40):
    for ci, v in ((0, "1"), (1, "0")):
        for circ in (0, 1):
            out.append("calc 0:0:%d 0 1000 %s 2.5 %s 3.5 %s 4.5 %s 15.0 20.0 %s 10.0 12.0 %d 1.0 1 2.0 1 1013.25" % (wf, v, v, v, v, v, circ))
print("\n".join(out))
