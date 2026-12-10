#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-2.0-or-later
# Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
# Generator für drv_k8_plane (Plane-Profildatei lesen/schreiben, FromProfile, Synchronize).
# Vermieden (undefiniertes Verhalten bzw. Plattform): NaN mit gesetztem Vorzeichen in "%f" (Apple "nan", bionic "-nan"),
# Dateien mit Zeilen länger als der Lesepuffer.
import random, sys, struct, math
R = random.Random(20261210)
N = int(sys.argv[1]) if len(sys.argv) > 1 else 2000
def hd(x): return struct.pack(">d", x).hex().lstrip("0") or "0"
def tx(b):
    if isinstance(b, str): b = b.encode("utf-8", "surrogateescape")
    return b.hex() if b else "-"
def num():
    r = R.random()
    if r < 0.5: return R.choice(["0", "1", "100", "250.5", "-3", "55.555", "0x10", "010", " 7", "1e3", "3.5e-2", "999999999999", "4294967296", "4294967295", "-1", "+5", "0.0", "12abc", "abc", "", ".5", "1.", "inf", "nan", "-inf", "1e400", "0x1p3", "٣"])
    if r < 0.8: return "%d" % R.randrange(0, 1000)
    return "%.3f" % R.uniform(-500, 1500)
def polar_str(valid=True):
    if R.random() < 0.7 and valid:
        v1 = R.uniform(60, 90); v2 = v1 + R.uniform(20, 50); v3 = v2 + R.uniform(20, 60)
        w1 = -R.uniform(0.5, 0.9); w2 = -R.uniform(0.6, 1.2); w3 = -R.uniform(1.0, 2.5)
        return "%.2f,%.2f,%.2f,%.2f,%.2f,%.2f" % (v1, w1, v2, w2, v3, w3)
    return R.choice(["80,-0.7,120,-0.8,160,-1.4", "1,2,3,4,5,6", "80,-0.7,120,-0.8,160", "80,-0.7,120,-0.8,160,-1.4,", "a,b,c,d,e,f", "", "80.0,-0.7,120.0,-0.8,160.0,-1.4 ", "0,0,0,0,0,0", "100,-1,100,-1,100,-1", "300,-1,400,-2,500,-3", "1e400,-1,2,-2,3,-3", "80 ,-0.7,120,-0.8,160,-1.4", "inf,-1,2,-2,3,-3"])
STRS = ["D-1234", "", "AB", "Müller", "ÄÖÜ-ß", "x" * 40, "ü" * 20, "é" * 16, "a\"b", "a b c", "ASG 29", "LS8-18", "12345", "123456", "1234567", "\xff\xfe", "ab\xc3", "日本語のテキスト", "a" * 31, "a" * 32, "ü" * 15 + "a", "€" * 11, "𝄞" * 9, "tab\there"]
def sval():
    s = R.choice(STRS)
    return s
def kv(k, v, quote=None):
    if quote is None: quote = R.random() < 0.6
    return k + "=" + ('"%s"' % v if quote else v)
def pol_line(): return kv("PolarInformation", polar_str(), R.random() < 0.3)
def file_lines(complete=None):
    L = []
    has_polar = R.random() < 0.88 if complete is None else complete
    has_ref = R.random() < 0.88 if complete is None else complete
    if has_polar: L.append(pol_line())
    if has_ref: L.append(kv("PolarReferenceMass", num() if R.random() < 0.3 else "%.1f" % R.uniform(250, 700)))
    cand = [("Registration", sval), ("CompetitionID", sval), ("Type", sval), ("PolarName", sval), ("WeGlideAircraftType", num), ("Handicap", num),
            ("PolarDryMass", num), ("PlaneEmptyMass", num), ("MaxBallast", num), ("DumpTime", num), ("MaxSpeed", num), ("WingArea", num)]
    for k, f in cand:
        if R.random() < 0.65:
            L.append(kv(k, f() if isinstance(f(), str) else f()))
            if R.random() < 0.15: L.append(kv(k, f()))   # Duplikat
    if R.random() < 0.25: L.append(R.choice(["# Kommentar", "", "kein gleichzeichen", "=ohne schluessel", "Foo=bar", "Registration", "Type=\"offen", "  Handicap  =  90  "]))
    R.shuffle(L)
    return L
def file_bytes():
    L = file_lines()
    sep = R.choice(["\n", "\n", "\n", "\r\n"])
    t = sep.join(L) + (sep if R.random() < 0.7 else "")
    b = t.encode("utf-8", "surrogateescape")
    return b
def dflt_double():
    r = R.random()
    if r < 0.5: return R.uniform(0, 800)
    return R.choice([0.0, -0.0, 1e300, -1e300, 1e-300, 1e22, 123456789.123456789, 0.5, 1.5, 2.5, 0.0000005, 0.0000015, float("inf"), -float("inf"), float("nan"), 4.9e-324, 1.7976931348623157e308, -1.0, 90.0, 55.555, 75.0, 0.1, 1e15, 1e16])
def set_fields(ops, full=False):
    for n in ["rm", "em", "dm", "mb", "ms", "wa"]:
        if full or R.random() < 0.7: ops.append("sd:%s:%s" % (n, hd(dflt_double())))
    for n in ["dt", "hc", "wg"]:
        if full or R.random() < 0.7: ops.append("su:%s:%x" % (n, R.choice([0, 1, 100, 120, 4294967295, R.randrange(0, 1 << 32), R.randrange(0, 300)])))
    for n in ["rg", "ci", "ty", "pn"]:
        if full or R.random() < 0.7:
            cap = {"rg": 32, "ci": 6, "ty": 32, "pn": 32}[n]
            t = sval().encode("utf-8", "surrogateescape")
            t = t[:cap - 1]   # immer NUL-terminiert (ein unterminierter StaticString ist im Original ein Überlesen)
            if R.random() < 0.3: t = t + b"\x00" + bytes(R.randrange(32, 127) for _ in range(R.randrange(0, 3)))
            t = t[:cap - 1]
            ops.append("st:%s:%s" % (n, tx(t)))
def set_polar_points(ops, valid=None):
    if valid is None: valid = R.random() < 0.8
    if valid:
        v1 = R.uniform(15, 30); v2 = v1 + R.uniform(5, 15); v3 = v2 + R.uniform(5, 20)
        w1 = -R.uniform(0.5, 0.9); w2 = -R.uniform(0.6, 1.2); w3 = -R.uniform(1.0, 2.5)
        vals = [v1, w1, v2, w2, v3, w3]
    else:
        vals = [R.choice([0.0, 20.0, 1.0, 50.0, 30.0, 10.0]) for _ in range(6)]
    if R.random() < 0.08: vals = [R.choice([60.0, 70.0, 80.0, 90.0]) + 0.5 * i for i in range(3) for _ in range(1)] * 2
    for n, v in zip(["p0v", "p0w", "p1v", "p1w", "p2v", "p2w"], vals):
        ops.append("sd:%s:%s" % (n, hd(v)))
def map_entries(ops):
    r = R.random()
    if r < 0.55:
        ops.append("mk:%s:%s" % (tx("PolarInformation"), tx(R.choice([polar_str(), "%d,%d,%s,%s,%s,%s,%s,%s" % (R.randrange(300, 600), R.randrange(0, 200), "80", "-0.7", "120", "-0.8", "160", "-1.4"), "400,100,80,-0.7,120,-0.8,160,-1.4,10.5,250", "400,100,80,-0.7,120,-0.8,160,-1.4,10.5,0", "400,100,80,-0.7,120,-0.8,160,-1.4,0,-5", "ungueltig", "", "1,2,3,4,5,6,7,8"]))))
    elif r < 0.7:
        ops.append("mk:%s:%s" % (tx("Polar"), tx("LS8")))
    for k in ["AircraftReg", "AircraftRego", "AircraftType", "PolarName"]:
        if R.random() < 0.5: ops.append("mk:%s:%s" % (tx(k), tx(sval())))
    for k in ["SafteySpeed", "CrewWeightTemplate", "BallastSecsToEmpty", "Handicap", "WeGlideAircraftType"]:
        if R.random() < 0.55: ops.append("mk:%s:%s" % (tx(k), tx(num())))
def scenario():
    r = R.random()
    ops = ["pn"]
    if r < 0.30:   # Datei lesen, ggf. in vorbelegten Plane
        if R.random() < 0.5: set_fields(ops)
        if R.random() < 0.3: ops.append("pr:%s" % tx(file_bytes()))
        ops.append("pr:%s" % tx(file_bytes()))
        if R.random() < 0.2: ops.append("px")
    elif r < 0.45:   # Schreiben
        set_polar_points(ops); set_fields(ops, True)
        ops.append("pw")
        ops.append("pt")
    elif r < 0.50:
        set_polar_points(ops); set_fields(ops)
        ops.append("pe")
        ops.append("pt")
    elif r < 0.75:   # FromProfile
        if R.random() < 0.4: set_fields(ops)
        q = R.random()
        if q < 0.35: ops.append("mp:%s" % tx(file_bytes()))
        elif q < 0.5: ops.append("mq")
        elif q < 0.6: ops.append("mp:%s" % tx(file_bytes())); map_entries(ops)
        if q >= 0.35 and q < 0.6 or q >= 0.6: map_entries(ops)
        ops.append("pg")
        if R.random() < 0.4: ops.append("pg")
    else:   # Synchronize (Vorbedingung des Originals: Massen > 0, endlich; sonst assert in GlidePolar::Update)
        set_polar_points(ops); set_fields(ops, True)
        ops.append("sd:rm:%s" % hd(R.uniform(200, 800)))
        ops.append("sd:em:%s" % hd(R.choice([0.0, R.uniform(100, 600)])))
        ops.append("sd:mb:%s" % hd(R.choice([0.0, R.uniform(0, 300), -R.uniform(0, 50)])))
        ops.append("sd:ms:%s" % hd(R.choice([0.0, -5.0, R.uniform(20, 90), 12.0, 200.0, 75.0, 75.5])))
        ops.append("sy:%s:%s:%s:%x" % (hd(R.choice([0.0, 0.5, 1.0, 2.0, 5.0])), hd(R.choice([1.0, 0.9, 0.8])), hd(R.choice([0.0, 0.3, 0.5])), R.randrange(0, 200)))
    return " ".join(ops)
fixed = [
    "pn",
    "pn pr:%s" % tx(b'PolarInformation="80,-0.7,120,-0.8,160,-1.4"\nPolarReferenceMass=345\n'),
    "pn pr:%s" % tx(b'PolarInformation="80,-0.7,120,-0.8,160,-1.4"\nPolarReferenceMass=345\nPolarDryMass=290\n'),
    "pn pr:%s" % tx(b'PolarInformation="80,-0.7,120,-0.8,160,-1.4"\n'),
    "pn pr:%s" % tx(b'PolarReferenceMass=345\n'),
    "pn px",
    "pn sd:p0v:%s sd:p0w:%s sd:p1v:%s sd:p1w:%s sd:p2v:%s sd:p2w:%s sd:rm:%s sd:em:%s sd:mb:%s sd:ms:%s sd:wa:%s su:hc:64 pw pt sy:%s:%s:%s:64" % tuple([hd(v) for v in (22.2, -0.7, 33.3, -0.8, 44.4, -1.4, 345.0, 250.0, 100.0, 55.555, 10.5)] + [hd(0.0), hd(1.0), hd(0.0)]),
    "pn sd:p0v:%s sd:p0w:%s sd:p1v:%s sd:p1w:%s sd:p2v:%s sd:p2w:%s sd:rm:%s sd:ms:%s sy:%s:%s:%s:5" % tuple([hd(v) for v in (80.0, -0.7, 85.0, -0.8, 90.0, -1.4, 345.0, 70.0)] + [hd(0.0), hd(1.0), hd(0.0)]),
]
lines = list(fixed)
while len(lines) < N:
    lines.append(scenario())
print("\n".join(lines[:N]))
