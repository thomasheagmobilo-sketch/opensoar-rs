#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-2.0-or-later
# Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
# Generator für drv_k8_team (TeamCode Base 36, Peilung/Abstand, TeamCodeSettings).
# Sichere Bereiche (kein undefiniertes Verhalten): Abstand/100+0.5 < 2^32 und >= 0 (uround-Rundung), GetRange/GetLocation nur bei Code >= 2 Zeichen
# (sonst liest das Original über die NUL-Marke hinaus), Referenzpunkt gültig, Code höchstens 9 Zeichen (sonst Abschneiden).
import random, sys, struct, math
R = random.Random(20261209)
N = int(sys.argv[1]) if len(sys.argv) > 1 else 2000
def hd(x): return struct.pack(">d", x).hex().lstrip("0") or "0"
def tx(b):
    if isinstance(b, str): b = b.encode("latin-1")
    return b.hex() if b else "-"
FULL = 2 * math.pi
BASE36 = "0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZ"
def b36(n, w):
    s = ""
    while n: s = BASE36[n % 36] + s; n //= 36
    return s.rjust(w, "0")
def bearing():
    r = R.random()
    if r < 0.3: return R.choice([0.0, -0.0, FULL, FULL / 1296 / 2, FULL / 1296 * 0.5 - 1e-12, FULL / 1296 * 1295.5, FULL / 1296 * 1295.4999, FULL - 1e-9, -1e-9, FULL / 2, 1e-300, math.pi, -math.pi, 3 * FULL, -3 * FULL, FULL / 1296 * 1.5, FULL / 1296 * 0.4999999])
    if r < 0.5: k = R.randrange(0, 1300); return FULL / 1296 * (k + R.choice([0.5, 0.4999999, 0.5000001, 0.0, 0.25, 0.75]))
    return R.uniform(-2 * FULL, 3 * FULL)
def rng():
    r = R.random()
    if r < 0.3: return R.choice([0.0, 49.999, 50.0, 50.0001, 100.0, 150.0, 99.99, 3600.0, 3650.0, 1e5, 1.2e6, 4.6655e6, 4.65e6, 100 * 36 ** 3, 100 * 36 ** 3 - 50.0, 100 * 36 ** 4, 100 * 36 ** 5, 100 * 36 ** 6 - 50, 1e8, 4.2e11, 4.29e11, 4.294967295e11 - 50.0001, -49.999, -0.0, 100 * 46655, 100 * 46656])
    if r < 0.6: return R.uniform(0, 1e6)
    if r < 0.85: return float(R.randrange(0, 5000)) * 100.0 + R.choice([0.0, 50.0, 49.9999, 50.0001, 25.0, 75.0])
    return R.uniform(0, 4.2e11)
def code_text():
    r = R.random()
    if r < 0.45: return b36(R.randrange(0, 1296), 2) + b36(R.randrange(0, 46656), 3)
    if r < 0.6: return b36(R.randrange(0, 1296), 2) + b36(R.randrange(0, 36 ** R.randrange(1, 8)), R.randrange(1, 8))
    if r < 0.7: return "".join(R.choice(BASE36) for _ in range(R.randrange(2, 10)))
    if r < 0.85: return "".join(R.choice(BASE36 + "abcz -_.!") for _ in range(R.randrange(2, 12)))
    return R.choice(["", "A", "9", "ZZ", "ZZZZZ", "00000", "0", "0A", "AB123", "ab123", "1234567890", "12345678901234", "A" * 9, "ZZ" + "Z" * 7, "  ", "00", "35", "Ü12", "é1234", "\x01\x7f9a"])
def lat_lon():
    return R.choice([(R.uniform(-math.pi, math.pi), R.uniform(-1.5, 1.5)), (0.0, 0.0), (0.1, 0.8), (-1.2, -0.5), (math.pi, 0.0), (0.2, 1.5707), (0.2, -1.5707), (R.uniform(-3, 3), R.uniform(-1.4, 1.4)), (0.17, 0.9)])
NAMES = ["ABC", "ABCDEF", "A", "", "AB", "ABCD", "Müller", "Zz9", "x", "123456789", "ÄÖ", "a b c"]
def scenario():
    ops = ["tn"]
    for _ in range(R.randrange(2, 12)):
        r = R.random()
        if r < 0.28: ops.append("tu:%s:%s" % (hd(bearing()), hd(rng())))
        elif r < 0.4: ops.append("tc:%s" % tx(code_text()))
        elif r < 0.5: ops.append("tk")
        elif r < 0.6: ops.append("ts")
        elif r < 0.72: ops.append("tf:%x:%s" % (R.choice([0, 1, 0xDD8000, 0xFFFFFF, 0xFFFFFFFF, 0x80000000, R.randrange(0, 1 << 32)]), R.choice(["."] + [tx(n) for n in NAMES])))
        elif r < 0.78: ops.append("tr:%x" % R.choice([0, 1, 0xFFFFFFFF, 5, 0x80000000]))
        else: ops.append("tn")
    # Auswertung am Ende (nur sichere Aufrufe)
    q = R.random()
    if q < 0.55: ops.append("tu:%s:%s" % (hd(bearing()), hd(rng())))
    elif q < 0.8: ops.append("tc:%s" % tx(b36(R.randrange(0, 1296), 2) + b36(R.randrange(0, 46656), 3)))
    else: ops.append("tc:%s" % tx("".join(R.choice(BASE36 + "abz -_.!") for _ in range(R.randrange(2, 10)))))   # Zeichen ausserhalb 0-9A-Z zaehlen als 0
    ops.append("tg")
    la, lo = lat_lon()
    ops.append("tl:%s:%s" % (hd(la), hd(lo)))
    return ops
fixed = [
    ["tn", "tu:%s:%s" % (hd(0.0), hd(0.0)), "tg", "tl:%s:%s" % (hd(0.17), hd(0.9))],
    ["tn", "tu:%s:%s" % (hd(FULL / 1296 * 1295.5), hd(100.0)), "tg"],
    ["tn", "tu:%s:%s" % (hd(FULL - 1e-9), hd(4.665e6)), "tg", "tl:%s:%s" % (hd(0.17), hd(0.9))],
    ["tn", "tc:%s" % tx("ZZZZZ"), "tg", "tl:%s:%s" % (hd(0.17), hd(0.9))],
    ["tn", "tc:%s" % tx("AB"), "tg", "tl:%s:%s" % (hd(0.17), hd(0.9))],
    ["tn", "tu:%s:%s" % (hd(1.0), hd(1e5)), "tc:%s" % tx("12"), "tg", "tu:%s:%s" % (hd(2.0), hd(4.2e11)), "tg"],
    ["tn", "tf:abc:%s" % tx("ABCDEF"), "tf:0:.", "ts", "tf:1:%s" % tx("")],
]
lines = [" ".join(f) for f in fixed]
while len(lines) < N:
    lines.append(" ".join(scenario()))
print("\n".join(lines[:N]))
