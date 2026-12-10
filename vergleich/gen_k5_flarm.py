#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-2.0-or-later
# Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
# Generator für drv_k5_flarm / drv_k5_flarmnet (FLARM-Verkehr, Listen, Berechnung, Datenbanken). Eine Zeile = ein Szenario,
# Operationen durch Leerzeichen getrennt, Argumente durch ':' (alles Hex). Sichere Wertebereiche (kein UB in Rough-Casts).
import random, sys, struct
R = random.Random(20261207)
N = int(sys.argv[1]) if len(sys.argv) > 1 else 2000

def hx(n): return "%x" % n
def hd(x): return struct.pack(">d", x).hex().lstrip("0") or "0"
def hs(b):
    if isinstance(b, str): b = b.encode("latin-1")
    return b.hex()
def rid():
    r = R.random()
    if r < 0.1: return 0
    if r < 0.2: return 0xFFFFFF
    if r < 0.3: return R.choice([1, 0xA, 0xDD8000, 0xFFFFFFFF, 0x80000000, 0x100])
    return R.randrange(1, 0x1000000)
NAMES = ["ABC", "D-1234", "Hans", "Müller", "x", "a b", "  lead", "trail  ", "ÄÖÜ", "N123AB", "ZZ", "abc", "ABd", "Long" * 4, "Ünï"]
def nm():
    s = R.choice(NAMES)
    if R.random() < 0.15: s = "".join(R.choice("abcXYZ019 -") for _ in range(R.randrange(1, 25)))
    return s.encode("utf-8")[:R.choice([20, 20, 21, 23])]
def idtxt():
    r = R.random()
    if r < 0.5: return ("%X" % rid()).encode()
    if r < 0.6: return ("%x" % rid()).encode()
    if r < 0.7: return ("0%X" % rid()).encode()
    if r < 0.8: return R.choice([b"", b"-1", b"+5", b" 7", b"0x1F", b"G", b"12 34", b"FFFFFFFFF", b"100000000", b"123456", b"zz"])
    return ("%06X" % rid()).encode() + R.choice([b"", b"x", b" ", b"\xc3"])
def tflags(): return R.randrange(256)
def tadd(op, i):
    ty = R.choice([0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 255])
    al = R.choice([0, 0, 0, 1, 2, 3, 4])
    v = R.choice([0, 1, 2, 63, 64, 640, 6400, 64000, 3200, 100000, 0xFFFFFFFF])
    rn = R.uniform(-30000, 30000) if R.random() < 0.85 else R.choice([0.0, 1.0, -1.0, 3999.0, 4000.0, 2800.0])
    re = R.uniform(-30000, 30000) if R.random() < 0.85 else R.choice([0.0, 1.0, -1.0, 3999.0, 0.0, 2800.0])
    return ":".join([op, hx(i), hd(rn), hd(re), hx(R.randrange(0x10000)) if R.random() < 0.3 else hx(R.randrange(-3000, 3000) & 0xFFFF),
        hx(al), hx(ty), hx(v), hs(nm()) if R.random() < 0.7 else "", hx(tflags()),
        hx(R.randrange(-32768, 32768) & 0xFFFF), hx(R.choice([0, 1, 3999, 4000, 4001, 40000, 100000])),
        hx(R.choice([0, 1, 3, 4, 5, 100, 65535])), hd(R.uniform(-20, 20)), hd(R.uniform(-3, 3)),
        hd(R.uniform(-3.1, 3.1)), hd(R.uniform(-1.5, 1.5)), hx(R.randrange(-2000, 9000) & 0xFFFF), hd(R.uniform(-10, 10))])

def traffic_scenario():
    ops = []
    n = R.randrange(0, 7)
    ids = set(); uniq = R.random() < 0.8
    for i in range(n):
        o = tadd("tadd", 0)
        parts = o.split(":")
        while True:
            x = rid()
            if not uniq or x not in ids: break
        ids.add(x); parts[1] = hx(x)
        ops.append(":".join(parts))
    if R.random() < 0.7:
        for i in range(R.randrange(0, 5)):
            o = tadd("ladd", 0).split(":")
            if ids and R.random() < 0.7: o[1] = hx(R.choice(sorted(ids)))
            ops.append(":".join(o))
    for i in range(n): ops.append("tprop:%x" % i)
    for _ in range(R.randrange(1, 8)):
        c = R.randrange(20)
        k = hx(R.randrange(0, max(n, 1) + 1)) if R.random() < 0.8 else "n"
        if c == 0: ops.append("qcount")
        elif c == 1: ops.append("qmax")
        elif c == 2: ops.append("qclose")
        elif c == 3: ops.append("qprev:" + k)
        elif c == 4: ops.append("qnext:" + k)
        elif c == 5: ops.append("qfirst")
        elif c == 6: ops.append("qlast")
        elif c == 7 and uniq: ops.append("qidx:" + k)
        elif c == 8: ops.append("qid:" + hx(R.choice(sorted(ids) + [rid()]) if ids else rid()))
        elif c == 9: ops.append("qname:" + hs(R.choice(NAMES)))
        elif c == 10: ops.append("tprop:" + k)
        elif c == 11: ops.append("status:" + R.choice("01"))
        elif c == 12: ops.append("dump:" + R.choice("cl"))
        elif c == 13: ops.append("lcopy")
        elif c == 14: ops.append("tclr")
        elif c == 15: ops.append("tprop:" + k)
        else:
            now = R.choice([1.25, 1.25, 5.0, 10.0, 59.9, 60.0, 61.0, 300.0, 301.0, 1000.0])
            ops.append("exp:" + hd(now))
    return ops

def process_scenario():
    ops = []
    if R.random() < 0.5: ops.append("dbon:0")
    for i in range(R.randrange(0, 4)):
        c = R.randrange(4)
        if c == 0: ops.append("nset:%x:%s" % (rid(), hs(nm())))
        elif c == 1: ops.append("cset:%x:%x" % (rid(), R.randrange(1, 5)))
        elif c == 2: ops.append("team:%x" % rid())
        else: ops.append("nset:%x:%s" % (rid(), hs(nm())))
    ids = [rid() for _ in range(R.randrange(1, 4))]
    if R.random() < 0.6 and len(ops):
        for p in ops:
            q = p.split(":")
            if q[0] in ("nset", "cset", "team") and R.random() < 0.7: q[1] = hx(R.choice(ids)); ops[ops.index(p)] = ":".join(q)
    base = R.choice([100.0, 120.5, 1000.0, 5000.0])
    steps = R.randrange(1, 4)
    ops.append("net:" + flarmnet_hex(R.randrange(1, 4), ids))
    t0 = R.choice([0, 640, 64000, 0xFFFFFF00])
    blon, blat = R.uniform(-3, 3), R.uniform(-1.4, 1.4)
    near = lambda: (hd(blon + R.uniform(-1e-6, 1e-6)), hd(blat + R.uniform(-1e-6, 1e-6)))
    for s in range(steps):
        for j in range(R.randrange(0, 4)):
            o = tadd("tadd", 0).split(":")
            o[1] = hx(R.choice(ids)) if R.random() < 0.8 else o[1]
            o[7] = hx((t0 + s * R.choice([64, 640, 1280, 6400])) & 0xFFFFFFFF)
            o[6] = hx(R.choice([0, 1, 2, 6, 7, 9]))
            f = R.randrange(256) | (0x12 if R.random() < 0.7 else 0)
            o[9] = hx(f)
            o[15], o[16] = near()
            # Geschwindigkeit = Abstand/dt bleibt unter 128 m/s (RoughSpeed-Cast sonst UB: C++ kuerzt, Rust saettigt)
            o[2] = hd(R.uniform(-40, 40)); o[3] = hd(R.uniform(-40, 40))
            if R.random() < 0.7: o[11] = hx(0)
            ops.append(":".join(o))
        if R.random() < 0.5: ops.append("lcopy")
        # Pol-Faelle: Breite genau +-90 Grad, 90-0,01 .. 90 und +-0,01-Nachbarn (plat = lat + 0,01 Grad laeuft ueber 90 Grad hinaus)
        P = 1.5707963267948966; D = 0.01 * 3.141592653589793 / 180
        plat = R.choice([P, -P, P - D, P - D / 2, P - 1e-9, -P + D, -P + 1e-9, P - 2 * D]) if R.random() < 0.2 else blat + R.uniform(-1e-6, 1e-6)
        ops.append("basic:%s:%s:%s:%s:%s:%s:%s" % (R.choice("01"), hd(base + s * R.choice([0.5, 1.0, 2.0, 20.0])), R.choice("011"),
            hd(blon + R.uniform(-1e-6, 1e-6)), hd(plat), R.choice("011"), hd(R.uniform(-100, 5000))))
        ops.append("proc")
        if R.random() < 0.3: ops.append("clean:" + hd(R.choice([30.0, 100.0, 200.0, 1000.0])))
        if R.random() < 0.3: ops.append("fget:" + hx(R.choice(ids)))
    for i in ids[:2]:
        ops.append("calc:%x:%s:%s" % (i, hd(R.choice([1.0, 31.0, 70.0, 120.0])), hd(R.uniform(0, 3000))))
    ops.append("clean:" + hd(R.choice([60.0, 90.0, 200.0, 500.0])))
    return ops

def calc_scenario():
    ops = []
    t = R.choice([0.0, 10.0, 100.0, 1000.5])
    ids = [rid() for _ in range(3)]
    for i, d in zip(ids, [0.0, 5.0, 20.0]):
        ops.append("calc:%x:%s:%s" % (i, hd(t + d), hd(R.uniform(0, 3000))))
    ops.append("clean:" + hd(t + R.choice([59.0, 59.99, 60.0, 60.01, 60.5, 61.0, 64.99, 65.0, 65.01, 80.0, 85.0])))
    ops.append("calc:%x:%s:%s" % (ids[0], hd(t + R.choice([29.9, 30.0, 30.1, 31.0, 60.0])), hd(R.uniform(0, 3000))))
    ops.append("clean:" + hd(t + R.choice([100.0, 120.0, 121.0])))
    return ops

CODES = [0x00, 0x01, 0x02, 0x03, 0x11, 0x12, 0x21, 0x22, 0x23, 0x24, 0x25, 0x26, 0x27, 0x28, 0x29, 0x2a, 0x2b, 0x2c, 0x31, 0x32, 0x33, 0x41, 0x42, 0x43,
         0x51, 0x61, 0x71, 0x81, 0x82, 0x91, 0x92, 0x93, 0x94, 0xa1, 0xb1, 0xb2, 0xb3, 0xb4, 0xb5, 0xb6, 0xb7, 0xf1, 0xf0, 0xf2, 0x100, 0x101, 0x102, 0x110, 0x120, 0x121,
         0xFFFF, 0x1F1]
def static_scenario():
    if R.random() < 0.1: return ["ecode:" + hx(c) for c in CODES]
    ops = []
    for _ in range(R.randrange(1, 6)):
        c = R.randrange(6)
        if c == 0: ops.append("pid:" + hs(idtxt()))
        elif c == 1: ops.append("fmt:" + hx(rid()))
        elif c == 2: ops.append("tstr:" + hx(R.choice(list(range(20)) + [255])))
        elif c == 3: ops.append("esev:" + hx(R.choice([0, 1, 2, 3, 4, 100, 255])))
        else: ops.append("ecode:" + hx(R.choice(CODES)))
    return ops

def db_scenario():
    ops = []
    pool = [rid() for _ in range(R.randrange(1, 5))]
    names = [nm() for _ in range(4)]
    off = False
    if R.random() < 0.35:   # gleicher Name auf zwei Ids: Suche nimmt den ersten Eintrag
        dn = hs(R.choice(names)); a, b = R.sample(range(1, 0x1000000), 2)
        ops += ["nset:%x:%s" % (a, dn), "nset:%x:%s" % (b, dn), "ngetn:" + dn, "tfind:" + dn, "ngeti:%s:%x" % (dn, R.randrange(0, 3))]
    for _ in range(R.randrange(2, 12)):
        c = R.randrange(16)
        i = R.choice(pool) if R.random() < 0.8 else rid()
        n = R.choice(names)
        if c in (0, 1): ops.append("nset:%x:%s" % (i, hs(n)))
        elif c == 2: ops.append("nset:%x:%s" % (i, hs(n) if R.random() < 0.5 else ""))   # leerer Name entfernt vorhandenen Eintrag
        elif c == 3: ops.append("nrm:%x" % i)
        elif c == 4: ops.append("nget:%x" % i)
        elif c == 5: ops.append("ngetn:" + hs(n)); ops.append("tfind:" + hs(n))
        elif c == 6: ops.append("ngeti:%s:%x" % (hs(n), R.randrange(0, 4)))
        elif c == 7: ops.append("cset:%x:%x" % (i, R.randrange(0, 5)))
        elif c == 8: ops.append("cget:%x" % i)
        elif c == 9: ops.append("team:%x" % i)
        elif c == 10: ops.append("fget:%x" % i)
        elif c == 11: ops.append("fset:%x:%x" % (i, R.randrange(0, 5)))
        elif c == 12: ops.append("tname:%x" % i)
        elif c == 13:
            v = R.choice("01"); off = v == "0"; ops.append("dbon:" + v)
        elif c == 14: ops.append("lcall:%x" % i)
        elif off: ops.append("lcall:%x" % i)   # LookupId/AddSecondaryItem/FindIds setzen die Datenbank voraus (Original: Nullzeiger-Zugriff)
        else: ops.append("lsec:%x:%s" % (i, hs(n)))
    if off: return ops
    if R.random() < 0.15:   # Kapazitaet 200
        for k in range(R.choice([199, 200, 201, 205])): ops.append("nset:%x:%s" % (k + 1, hs("n%d" % k)))
        ops.append("nset:%x:%s" % (R.randrange(1, 210), hs("neu")))
        ops.append("nrm:%x" % R.randrange(1, 205))
    return ops

def hexfield(txt, width):
    b = txt[:width].ljust(width, b" ")
    return b.hex().upper()
def flarmnet_line(i, junk=None):
    f = lambda s, w: hexfield(s if isinstance(s, bytes) else s.encode("latin-1"), w)
    cs = R.choice([b"ABC", b"A C", b"AB ", b"   ", b"A\tB", b"  X", b"\x01B ", b"ZZZ"])
    line = (f(("%06X" % i).encode(), 6)
        + f(R.choice([b"Hans Meier", b"M\xfcller", b"\xc4\xd6\xdc\xdf\xe9", b"", b"x" * 21, b"Trail   ", b"\xe4" * 21, b"\xe4" * 17 + b"abc"]), 21)
        + f(R.choice([b"EDxx", b"Wasserkuppe", b"\xe4", b"y" * 21, b"\xe4" * 21, b"\xfc" * 16 + b"x"]), 21)
        + f(R.choice([b"ASK 21", b"DG-800", b"", b"\xff\xfe", b"\xe4" * 21]), 21)
        + f(R.choice([b"D-1234", b"D-KABC", b"", b"abcdefg", b"\xe4" * 7, b"\xe4" * 5 + b"ab"]), 7) + f(cs, 3) + f(R.choice([b"123.456", b"130.0  ", b""]), 7))
    line += R.choice(["", "", "", "AB", "0D", "20"])
    if junk == "short": line = line[:R.choice([R.randrange(0, 172), 171, 171, 170])]
    elif junk == "garbage":
        l = list(line)
        for _ in range(R.randrange(1, 8)): l[R.randrange(len(l))] = R.choice("GZ+- .x#\x7f")
        line = "".join(l)
    elif junk == "ws": line = line[:R.randrange(24, 80)].ljust(172, "0")
    return line
def flarmnet_hex(n, ids=None):
    lines = [R.choice(["# FlarmNet header", "", "ID PILOT"])]
    for k in range(n):
        i = ids[k % len(ids)] if ids and R.random() < 0.8 else rid()
        lines.append(flarmnet_line(i, R.choice([None, None, None, "short", "garbage", "ws"])))
    sep = R.choice(["\n", "\n", "\r\n", "\n\n"])
    txt = sep.join(lines)
    if R.random() < 0.7: txt += sep
    return hs(txt.encode("latin-1"))

def name_file_scenario():
    ops = []
    pool = [rid() for _ in range(5)]
    ids_ = lambda: ("%06X" % R.choice(pool)).encode() if R.random() < 0.7 else idtxt()
    lines = []
    for _ in range(R.randrange(0, 7)):
        k = R.random()
        if k < 0.7: lines.append(ids_() + b"=" + nm())
        elif k < 0.8: lines.append(ids_() + b"=")
        elif k < 0.85: lines.append(b"# comment")
        elif k < 0.9: lines.append(ids_() + b"=" + b"\xff\xfe")   # ungueltiges UTF-8
        elif k < 0.95: lines.append(ids_() + b" = x y")
        else: lines.append(b"=" + nm())
    if R.random() < 0.08:   # Kapazitaet 200: Set liefert false, Laden bricht ab
        lines += [("%06X" % (k + 1)).encode() + b"=n%d" % k for k in range(R.choice([199, 200, 201, 203]))]
    sep = R.choice([b"\n", b"\n", b"\r\n"])
    ops.append("nfload:" + hs(sep.join(lines) + R.choice([b"", sep])))
    if R.random() < 0.3: ops.append("nset:%x:%s" % (R.choice(pool), hs(nm())))
    ops.append("nfsave")
    ops.append("ngetn:" + hs(R.choice(NAMES)))
    return ops

def profile_scenario():
    ops = []
    for _ in range(R.randrange(0, 5)):
        k = R.choice(["FriendsGreen", "FriendsBlue", "FriendsYellow", "FriendsMagenta", "Other"])
        v = ",".join(R.choice(["%X" % rid(), "%x" % rid(), "", "zz", " 1F", "1F ", "-5"]) for _ in range(R.randrange(0, 5)))
        ops.append("pset:%s:%s" % (hs(k), hs(R.choice([v, v + ",", ";" + v, v.replace(",", " ")]))))
    ops.append("pload")
    if R.random() < 0.6:
        ops.append("cset:%x:%x" % (rid(), R.randrange(1, 5)))
        ops.append("cset:%x:%x" % (rid(), R.randrange(1, 5)))
    if R.random() < 0.5: ops.append("cset:%x:0" % rid())   # Farbe NONE wird beim Speichern uebersprungen
    ops.append("psave")
    return ops

def net_scenario():
    ops = []
    ids = [rid() for _ in range(3)]
    ops.append("net:" + flarmnet_hex(R.randrange(0, 8), ids))
    if R.random() < 0.3: ops.append("net:" + flarmnet_hex(R.randrange(0, 4), ids))
    for i in ids:
        ops.append("lrec:%x" % i); ops.append("lcall:%x" % i); ops.append("tname:%x" % i)
    for _ in range(R.randrange(1, 4)):
        c = R.choice(["ABC", "A", "", "ZZZ", "abc", "AB"])
        ops.append("lid:" + hs(c)); ops.append("lfind:%s:%x" % (hs(c), R.randrange(0, 5)))
    for _ in range(R.randrange(1, 3)):
        c = R.choice(["ABC", "A", "", "ZZZ", "abc", "A C"])
        ops.append("lfrec:%s:%x" % (hs(c), R.randrange(0, 5)))
        ops.append("tfind:" + hs(c))
    if R.random() < 0.15: ops.append("netno")
    if R.random() < 0.15: ops.append("nclr"); ops.append("lrec:%x" % ids[0])
    if R.random() < 0.3: ops.append("net:")
    if R.random() < 0.2: ops += ["dbon:0", "lrec:%x" % ids[0], "lcall:%x" % ids[0]]
    return ops

MODE = sys.argv[2] if len(sys.argv) > 2 else "flarm"
for i in range(N):
    if MODE == "flarmnet":
        ops = net_scenario()
    else:
        r = R.random()
        ops = (static_scenario() if r < 0.12 else traffic_scenario() if r < 0.38 else process_scenario() if r < 0.58
               else db_scenario() if r < 0.74 else name_file_scenario() if r < 0.84 else calc_scenario() if r < 0.92 else profile_scenario())
    print(" ".join(ops) if ops else "pid:")
