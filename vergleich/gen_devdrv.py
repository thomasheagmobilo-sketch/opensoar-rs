#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-2.0-or-later
# Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
# Generator für drv_devdrv (w8a). Eine Zeile: <treiber> <liste1> [<liste2>|-]; Liste = Sätze "x"+Hex, ',' getrennt.
# Argument N = Fälle JE TREIBER. Fallarten: gültige Sätze mit Grenzwerten, kaputte Prüfsumme, fehlende/leere Felder,
# Zahlen mit Vorzeichen/Exponent/Müll, Folgen mehrerer Sätze (Zustand zwischen Sätzen), Complement mit zweiter Liste.
# Prüfsummen: höchstens EIN '*' je Satz (Mac-Referenz bricht beim ersten '*' ab, Android/Rust beim letzten).
import random, sys, os
R = random.Random(20261201)
N = int(sys.argv[1]) if len(sys.argv) > 1 else 2000

def xor(s):
    c = 0
    for b in s:
        c ^= b
    return c

def hx(b):
    return "x" + b.hex()

def fmt_num(x, dec):
    return "%.*f" % (dec, x)

def pick_num(lo, hi):
    """Wert mit Grenz-Bias."""
    r = R.random()
    if r < 0.35:
        return R.choice([lo, lo + 1, hi - 1, hi, hi + 1, lo - 1, 0, 1, -1])
    if r < 0.40:
        return R.choice([2**15 - 1, 2**15, -2**15, 2**16 - 1, 2**16, 2**31 - 1, -2**31, 2**31, 2**32 - 1, 2**32, 10**12])
    return R.randint(int(lo), int(hi))

def weird(s, kind='n'):
    """strtod/strtol-Eigenheiten und Müll auf einen Zahlentext."""
    r = R.random()
    if r < 0.04: return " " + s
    if r < 0.07: return "+" + s.lstrip("-")
    if r < 0.09: return s + "abc"
    if r < 0.11: return s + "e" + str(R.choice([0, 1, 2, -1]))
    if r < 0.14: return ""
    if r < 0.15: return "-"
    if r < 0.16: return "0x" + format(abs(int(float(s))) % 4096 if s.lstrip('-').replace('.', '').isdigit() else 5, "x")
    if r < 0.17: return "12abc"
    if r < 0.18: return R.choice(["nan", "inf", "-inf", "NAN", "1e400", "-1e400"]) if kind == 'f' else R.choice(["99999999999999999999", "-99999999999999999999", "4294967296", "2147483648", "-2147483649"])
    if r < 0.19: return s + "."
    if r < 0.20: return s.rstrip("0")
    return s

def field(k):
    """Feld nach Spezifikation k erzeugen (Text, evtl. mehrere Felder per ',')."""
    p = k.split(":")
    t = p[0]
    if t == "-":
        return R.choice(["", "x", "0", "abc", "1.5"])
    if t == "i" or t == "u":
        lo, hi = int(p[1]), int(p[2])
        v = pick_num(lo, hi)
        if t == "u" and v < 0 and R.random() < 0.8: v = -v
        return weird(str(v))
    if t == "f":
        lo, hi, d = float(p[1]), float(p[2]), int(p[3])
        r = R.random()
        if r < 0.3: v = R.choice([lo, hi, lo - 0.1, hi + 0.1, 0.0, -0.0, 0.05, -0.05, lo * 1.01, hi * 1.01])
        else: v = R.uniform(lo, hi)
        return weird(fmt_num(v, d), 'f')
    if t == "c":
        return R.choice(p[1].split("|"))
    if t == "ch":      # Auswahl, aber auch gelegentlich Müll
        r = R.random()
        if r < 0.1: return ""
        if r < 0.15: return "Z"
        return R.choice(p[1].split("|"))
    if t == "x":
        n = int(p[1])
        return "".join(R.choice("0123456789ABCDEFabcdef") for _ in range(R.randint(max(0, n - 1), n + 1))) if R.random() < 0.9 else R.choice(["", "G", "zz", "FFFFFFFFF"])
    if t == "t":
        r = R.random()
        if r < 0.1: return ""
        if r < 0.15: return R.choice(["250000", "126000", "120075", "abc", "1235", "-1000"])
        s = "%02d%02d%02d" % (R.randrange(24), R.randrange(60), R.randrange(60))
        if R.random() < 0.3: s += ".%02d" % R.randrange(100)
        return s
    if t == "d":
        r = R.random()
        if r < 0.1: return ""
        if r < 0.15: return R.choice(["000000", "320101", "011300", "abc", "1", "311299"])
        return "%02d%02d%02d" % (R.randint(1, 31), R.randint(1, 12), R.randint(0, 99))
    if t == "lat":
        r = R.random()
        if r < 0.1: return R.choice([",", ",N", "9100.000,N", "4807.038,X", "abc,N", "4860.000,S"])
        v = R.uniform(0, 90); d = int(v); m = (v - d) * 60
        return "%02d%06.3f,%s" % (d, m, R.choice("NS"))
    if t == "lon":
        r = R.random()
        if r < 0.1: return R.choice([",", ",E", "18100.000,E", "01131.000,X", "abc,E", "01160.000,W"])
        v = R.uniform(0, 180); d = int(v); m = (v - d) * 60
        return "%03d%06.3f,%s" % (d, m, R.choice("EW"))
    if t == "s":       # Text
        n = R.randint(0, int(p[1]))
        return "".join(R.choice("ABCDEFGHxyz 0123456789.-_") for _ in range(n))
    if t == "sh":      # Text mit Nicht-ASCII-Bytes, bis zu p[1] Zeichen (lange Texte: Kuerzung auf 255)
        n = R.choice([R.randint(0, 20), R.randint(250, 262), R.randint(380, int(p[1])), R.randint(0, int(p[1]))])
        return "".join(R.choice("ABCxyz 09.-_\x80\xe4\xf6\xff\xa0\x7f") for _ in range(n))
    if t == "m":       # beliebiger Zahlentyp
        return field(R.choice(["i:-2000:2000", "i:-40000:70000", "u:0:100", "f:-500:500:1", "f:-30:30:3", "f:0:100000:0", "f:-1:1:4", "f:0:360:1", "-", "i:0:1", "u:0:65535"]))
    if t == "e":
        return R.choice(["", "abc", "1", "0", "-1", "99", "1.5", "A", "N", "E", "S", "W", "T", "F"])
    raise ValueError(k)

def build(prefix, spec, mode="ok"):
    parts = []
    for k in spec:
        parts.append(field(k))
    if mode == "short" and parts:
        parts = parts[:R.randrange(0, len(parts) + 1)]
    elif mode == "long":
        parts += [field("e") for _ in range(R.randint(1, 4))]
    elif mode == "empty":
        parts = [("" if R.random() < 0.6 else x) for x in parts]
    if prefix.endswith(" "):
        return prefix + " ".join(parts)
    body = prefix + ("," + ",".join(parts) if (parts or prefix.endswith(",")) else "")
    return body

def with_sum(body, mode):
    """Prüfsumme anhängen: mode ok|bad|none|lower"""
    first = body[:1]
    data = body[1:].encode("latin-1")
    c = xor(data)
    if mode == "none":
        return body.encode("latin-1")
    if mode == "bad":
        c ^= R.choice([1, 2, 0x10, 0x80, 0xFF])
        return (body + "*%02X" % c).encode("latin-1")
    if mode == "lower":
        return (body + "*%02x" % c).encode("latin-1")
    if mode == "short":
        return (body + "*%X" % c).encode("latin-1") if R.random() < 0.5 else (body + "*").encode("latin-1")
    return (body + "*%02X" % c).encode("latin-1")

# Treiber-Spezifikationen: Name -> dict(sum=Prüfsummen-Pflicht?, protos=[(prefix, [Felder], Gewicht)], raw=[Rohsätze])
SPEC = {}
exec(open(os.path.join(os.path.dirname(os.path.abspath(__file__)), "devdrv_spec.py")).read())

def sentence(drv):
    sp = SPEC[drv]
    r = R.random()
    if r < 0.03:   # Müll / fremder Satz
        body = R.choice(["$GPGGA,1,2,3", "$PXXXX,1,2", "$", "", "$,,,", "hello", "$PWES9,1", "!abc", "$" + "A" * 80])
        return with_sum(body, R.choice(["ok", "ok", "none", "bad"])) if body else b""
    if r < 0.06 and sp.get("raw"):
        return R.choice(sp["raw"])()
    weights = [w for (_, _, w) in sp["protos"]]
    prefix, spec, _ = R.choices(sp["protos"], weights)[0]
    mode = R.choices(["ok", "short", "long", "empty"], [70, 12, 8, 10])[0]
    body = build(prefix, spec, mode)
    sm = R.choices(["ok", "bad", "none", "lower", "short"], [80, 8, 6 if not sp.get("sum", True) else 4, 3, 3])[0]
    if not sp.get("sum", True) and sm == "ok" and R.random() < 0.3:
        sm = "none"
    return with_sum(body, sm)

def line(drv):
    n1 = R.choices([1, 2, 3, 4, 6, 9], [25, 25, 20, 15, 10, 5])[0]
    s1 = [sentence(drv) for _ in range(n1)]
    # Langfolge (z. B. Fenster-Filter mit 40 Werten durchlaufen)
    if SPEC[drv].get("burst") and R.random() < 0.1:
        pre, sp_ = SPEC[drv]["burst"]
        s1 = [build(pre, sp_).encode("latin-1") for _ in range(R.randint(38, 90))]
    # Folge: gelegentlich denselben Satz erneut (Zustand zwischen Sätzen)
    if R.random() < 0.2 and s1:
        s1.append(R.choice(s1))
    s2 = None
    if R.random() < 0.3:
        s2 = [sentence(drv) for _ in range(R.randint(1, 3))]
    return drv + " " + ",".join(hx(s) if s else "x" for s in s1) + " " + (",".join(hx(s) if s else "x" for s in s2) if s2 else "-")

for drv in SPEC:
    for _ in range(N):
        print(line(drv))
# covh: unbekannter / leerer Treibername (registry.rs:38 `_ => return None`, drv_devdrv.cpp:219 `if (!reg)`): beide Seiten melden "?"
print("nixda x -")
print("- x -")
# covh: Generic (Device/Driver/Generic.cpp, leeres AbstractDevice, ParseNMEA false): beliebige Saetze aus anderen Treibern, Zustand bleibt unveraendert
for _ in range(20):
    print("generic " + ",".join(hx(sentence(R.choice(["larus", "flytec", "vega", "eos"]))) for _ in range(R.randint(1, 3))) + " -")
