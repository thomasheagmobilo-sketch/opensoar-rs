#!/usr/bin/env python3
# Erzeugt Eingaben fuer drv_k18_cloud (Cloud: Serialiser, Client, Thermal, Data, KML). Aufruf: gen_k18_cloud.py [anzahl]
# Eine Zeile = ein Szenario, Operationen durch " ", Argumente durch ":" (siehe drv_k18_cloud.cpp).
# Erzwungen: NaN/Inf/+-0/Max/Min, Nullpunkte der Skalen (Hoehe -1 = "ohne Hoehe"), genau 12 h Alter (KML-Grenze) und Expire-Grenze,
# Zeitspruenge (Uhren zurueck, Ueberlauf), abgeschnittene Strome (EOF mitten im Datensatz), falsche Magic/Version,
# ungueltige Adressen ("unkown"), Stringlaengen 0xff00/0xff01, mehr als 16 Eintraege (R*-Baum teilt).
import random, struct, sys
random.seed(18018); N = int(sys.argv[1]) if len(sys.argv) > 1 else 2000
R = random.random
def h(x): return struct.pack('>d', float(x)).hex()
def hb(b): return b.hex() if b else "-"
def bits(u): return "%016x" % u
SPECIAL = [0.0, -0.0, 1.0, -1.0, 0.5, -0.5, 1e-300, 5e-324, -5e-324, 1.7976931348623157e308, -1.7976931348623157e308, 2.2250738585072014e-308]
NANS = [0x7ff8000000000000, 0xfff8000000000000, 0x7ff0000000000001, 0xfff0000000000001, 0x7ff8000000000123]
def hexd_nan(): return bits(random.choice(NANS))
def hexd_inf(): return h(random.choice([float('inf'), float('-inf')]))
def tie():  # Halbfaelle fuer {:f} und lround
    k = random.randint(-100000, 100000); d = random.choice([2, 4, 8, 64, 128, 1024, 2**20])
    return (k + 0.5) / d if R() < 0.5 else k / d
def num():
    r = R()
    if r < 0.15: return h(random.choice(SPECIAL))
    if r < 0.3: return h(tie())
    if r < 0.5: return h(random.uniform(-1000, 1000))
    if r < 0.6: return h(random.uniform(-1, 1) * 10 ** random.randint(-12, 25))
    return h(round(random.uniform(-200, 200), random.randint(0, 9)))
def deg_ok():  # endlich, fuer R*-Baum (Client/Thermik-Oberseite)
    r = R()
    if r < 0.2: return h(random.choice([0.0, -0.0, 180.0, -180.0, 90.0, -90.0, 360.0, -360.0, 1e-6, -1e-6, 0.5e-6, 1.5e-6, 2.5e-6, 0.0000005, 179.9999995]))
    if r < 0.5: return h(random.choice([8.5, 9.0, 10.25, 47.5, 48.0, 11.5]) + random.choice([0, 0.000001, 0.0000005, -0.0000005, 0.1234565]))
    return h(random.uniform(-720, 720))
def deg_any():  # bottom_location: alles
    r = R()
    if r < 0.12: return hexd_nan()
    if r < 0.2: return hexd_inf()
    return deg_ok()
def alt_dbl():
    r = R()
    if r < 0.12: return hexd_nan()
    if r < 0.2: return hexd_inf()
    if r < 0.5: return h(random.choice([0.0, -0.0, -1.0, 1.0, 32767.0, 32768.0, 65535.0, 65536.0, -32768.0, -32769.0, 32767.5, 0.5, -0.5, 1.5, 2.5, 2147483647.0, -2147483648.0, 3e9, -3e9, 1e19, -1e19]))
    return h(random.uniform(-3000, 9000))
def lift():
    r = R()
    if r < 0.12: return hexd_nan()
    if r < 0.2: return hexd_inf()
    if r < 0.5: return h(random.choice([0.0, -0.0, 1/512, -1/512, 3/512, 0.001953125, 127.998046875, 128.0, 255.99609375, 256.0, -128.0, -0.00390625, 1e10, -1e10, 5.5, 2.5, 0.5, -0.5]))
    return h(random.uniform(-10, 10))
def alt_int():
    return random.choice([-1, -1, 0, 1, 100, 32767, 32768, -32768, -32769, 65535, 65536, 2147483647, -2147483648, random.randint(-1000, 9000)])
def keyv():
    return "%x" % random.choice([1, 2, 0xdeadbeef, 0xffffffffffffffff, 0x8000000000000000, random.getrandbits(32), random.getrandbits(64), random.getrandbits(8)])
def addr():
    r = R()
    if r < 0.5:
        b = bytes(random.choice([[127, 0, 0, 1], [0, 0, 0, 0], [255, 255, 255, 255], [10, 0, 0, 1], [192, 168, 1, 2]]) if R() < 0.4 else [random.randint(0, 255) for _ in range(4)])
        return "a4-%s-%d" % (b.hex(), random.choice([0, 1, 80, 5000, 65535, random.randint(0, 65535)]))
    if r < 0.9:
        w = [random.choice([0, 0, 0, 1, 0xffff, 0xfe80, 0x2001, 0xdb8, random.getrandbits(16)]) for _ in range(8)]
        k = random.random()
        if k < 0.15: w = [0] * 8
        elif k < 0.25: w = [0] * 7 + [1]
        elif k < 0.35: w = [0] * 5 + [0xffff, random.getrandbits(16), random.getrandbits(16)]
        elif k < 0.45: w = [0] * 6 + [random.getrandbits(16), random.getrandbits(16)]
        elif k < 0.5: w = [0] * 7 + [random.choice([0, 2, 0x100])]
        elif k < 0.55: w = [0xfe80, 0, 0, 0, 1, 2, 3, 4]
        elif k < 0.6: w = [0x2001, 0xdb8, 0, 0, 1, 0, 0, 1]
        if (w[0] & 0xffc0) == 0xfe80 or (w[0] & 0xff0f) in (0xff01, 0xff02): w[0] = 0xfd00  # macOS-getnameinfo (KAME-Scope) nicht nachgebildet
        b = b"".join(struct.pack(">H", x) for x in w)
        return "a6-%s-%d" % (b.hex(), random.choice([0, 443, 65535, random.randint(0, 65535)]))
    return "a0"
def make_cl(): return "cl:%s:%s:%s:%s:%d" % (addr(), keyv(), deg_ok(), deg_ok(), alt_int())
def make_th(): return "th:%s:%s:%s:%s:%s:%s:%s:%s" % (keyv(), deg_any(), deg_any(), alt_dbl(), deg_ok(), deg_ok(), alt_dbl(), lift())
def clk(): return "clk:%d:%d" % (random.choice([0, 1, 10**9, 10**12, 3600 * 10**9, 7 * 10**17, -10**12, random.randint(0, 10**15)]),
                                   random.choice([0, 1, 1700000000 * 10**6, 10**6 - 1, 10**6, 1999999, random.randint(0, 2 * 10**15)]))
H12 = 12 * 3600 * 10**9
def stream_cl(i, key, host, port, stamp, fixaddr_extra=True):
    fix = bytearray(random.getrandbits(8) for _ in range(48))
    fix[8:16] = struct.pack(">Q", key)
    return b"\x01" + struct.pack(">I", i) + struct.pack(">Q", stamp & (2**64 - 1)) + bytes(fix) + struct.pack(">H", len(host)) + host + struct.pack(">H", port) + b"\x00"
def stream_th(key, stamp):
    t = bytearray(random.getrandbits(8) for _ in range(32))
    return b"\x01\x01" + struct.pack(">Q", key) + struct.pack(">Q", stamp & (2**64 - 1)) + bytes(t)
def good_host():
    return random.choice([b"127.0.0.1", b"10.1.2.3", b"::1", b"2001:db8::1", b"::", b"fe80::1", b"1:2:3:4:5:6:7:8", b"::ffff:1.2.3.4", b"::1.2.3.4", b"255.255.255.255", b"0.0.0.0", b"1::", b"1:0:0:2::3", b"2001:DB8:0:0:1:0:0:1", b"a:b:c:d:e:f:1.2.3.4"])
def bad_host():
    return random.choice([b"unkown", b"abc", b"256.1.1.1", b"1.2.3.4.5", b"::g", b":::", b"1::2::3", b"1.2.3.4 ", b" 1.2.3.4", b"12345::", b"1.2.3.4\x00junk", b"::1\x00", b"1:2:3:4:5:6:7:8:9", b"[::1]", b"localhost", b"::ffff:256.1.1.1", b"-1.2.3.4", b"1..2.3", b"f" * 5 + b"::", b"::1.2.3", b"1.2.3.4:80", b":1", b"1:", b"1:2:3:4:5:6:7::8", b"1:2:3:4:5:6:7:8::", b"::1::", b"1:2:3:4:5:6:7:", b"1:2:3:4:5:6:1.2.3.4:5", b"1:::2", b":1:2:3:4:5:6:7", b"1:2:3:4:5:6:7:8:", b"1:2:3:4:5:6:7:8:9:a"])
def build_stream():
    now_s = random.choice([1700000000, 0, 1, 2**33])
    nc = random.choice([0, 1, 2, 3, 5, 17, 20])
    keys = list({random.choice([1, 2**64 - 1, 2**63, 0xdeadbeef]) if R() < 0.1 else random.getrandbits(64) | 1 for _ in range(nc + 8)})
    while len(keys) < nc + 8: keys.append(random.getrandbits(64) | 1)
    keys = list(dict.fromkeys(keys))
    while len(keys) < nc + 8: keys.append(random.getrandbits(64) | 1)
    s = struct.pack(">II", 0x5753f60f, random.choice([1] * 8 + [0, 2, 0xffffffff])) + struct.pack(">I", random.choice([1, 2, 7, 0xffffffff]))
    for i in range(nc):
        host = good_host() if R() < 0.9 else bad_host()
        s += stream_cl(random.choice([1, 2, 3, i + 1, 0xffffffff]), keys[i], host, random.choice([0, 80, 65535, random.randint(0, 65535)]),
                       random.choice([now_s, now_s - 1, now_s + 100, 0, 2**63, 2**64 - 1, now_s - 43200, now_s - 43201]))
    s += b"\x00\x00"
    if R() < 0.8:
        s += b"\x01\x01"  # Data::Load: "Thermik folgt"; ThermalContainer::Load liest ein Fuehrungsbyte
        for i in range(random.choice([0, 1, 2, 4, 18])):
            s += stream_th(keys[nc + i % 8], random.choice([now_s, now_s - 1, 0, 2**63, 2**64 - 1, now_s - 43200, now_s - 43201]))
        s += b"\x00\x00\x00"
    else:
        s += random.choice([b"", b"\x00", b"\x00\x00"])
    return s
import re
def hosts_ok(b):
    # libc-spezifische Parserformen (leerer Knoten, inet_aton-Kurz-/Oktal-/Hexformen) werden nicht nachgebildet -> solche Stroeme nicht erzeugen
    if len(b) < 12: return True
    p = 12
    while p < len(b) and b[p] == 1:
        p += 1 + 4 + 8 + 48
        if p + 2 > len(b): return True
        n = int.from_bytes(b[p:p + 2], "big"); h = b[p + 2:p + 2 + n]; p += 2 + n + 2 + 1
        node = h.split(b"\0")[0]
        if node == b"" or any(c < 0x20 or c > 0x7e for c in node): return False   # Meldungstext zeilenweise vergleichbar halten (druckbares ASCII)
        if re.fullmatch(rb"[0-9a-fA-FxX.]+", node) and not re.fullmatch(rb"(0|[1-9][0-9]{0,2})(\.(0|[1-9][0-9]{0,2})){3}", node): return False
    return True
def corrupt(s):
    c = corrupt0(s)
    return c if hosts_ok(c) else s
def corrupt0(s):
    r = R()
    if r < 0.45:   # abschneiden (EOF mitten im Datensatz oder an der Grenze)
        return s[:random.randint(0, len(s))]
    if r < 0.6:
        b = bytearray(s)
        if len(b) >= 4: b[random.randint(0, 3)] ^= 1 << random.randint(0, 7)
        return bytes(b)
    if r < 0.7:
        b = bytearray(s)
        if len(b) >= 8: b[random.randint(4, 7)] ^= 1 << random.randint(0, 7)
        return bytes(b)
    if r < 0.8:
        b = bytearray(s)
        if b: b[random.randrange(len(b))] = random.getrandbits(8)
        return bytes(b)
    return s
def sc_container():
    ops = [clk()]
    n = random.choice([1, 2, 3, 5, 8, 17, 18, 40])
    keys = [keyv() for _ in range(max(3, n // 2))]
    for _ in range(n):
        r = R()
        if r < 0.35: ops.append(make_cl() if R() < 0.6 else "cl:%s:%s:%s:%s:%d" % (addr(), random.choice(keys), deg_ok(), deg_ok(), alt_int()))
        elif r < 0.65: ops.append(make_th() if R() < 0.7 else "th:%s:%s:%s:%s:%s:%s:%s:%s" % (random.choice(keys), deg_any(), deg_any(), alt_dbl(), deg_ok(), deg_ok(), alt_dbl(), lift()))
        elif r < 0.75: ops.append(clk())
        elif r < 0.8: ops.append("fnd:" + random.choice(keys))
        elif r < 0.85: ops.append(random.choice(["exc", "ext"]) + ":%d" % random.choice([0, 1, 10**9, 10**12, -10**12, random.randint(-10**12, 10**15)]))
        elif r < 0.9: ops.append(random.choice(["dmp", "kml", "sav", "savc", "savt"]))
        elif r < 0.95: ops.append("rt:%d:%d" % (random.choice([0, 10**12, 5 * 10**9, -10**12]), random.choice([0, 1700000000 * 10**6, 5 * 10**6])))
        else: ops.append("clr")
    ops += ["dmp", "sav", "kml", "rt:%d:%d" % (random.choice([0, 10**12, 3 * 10**9]), random.choice([0, 10**9 * 10**3, 1700000000 * 10**6])), "dmp", "kml", "sav"]
    return " ".join(ops)
def sc_age():   # genau 12 h
    t = random.choice([0, 10**9, 10**12, 5 * 10**17])
    d = random.choice([0, 1, -1])
    ops = ["clk:%d:%d" % (t, 10**12), make_cl().replace("cl:", "cl:", 1), make_th(), "clk:%d:%d" % (t + H12 + d, 10**12 + 5), "kml", "exc:%d" % (t + random.choice([0, 1, -1])), "ext:%d" % (t + random.choice([0, 1, -1])), "dmp", "kml"]
    return " ".join(ops)
def sc_stream():
    s = build_stream()
    c = corrupt(s)
    ops = [random.choice(["clk:1700000000000000000:1700000000000000", "clk:0:0", "clk:5000000000:1700000005000000", clk()]), "ld:" + hb(c), "dmp", "kml", "sav"]
    if R() < 0.5: ops.append("ld:" + hb(s)); ops += ["dmp", "sav", "kml"]
    return " ".join(ops)
def sc_prim():
    ops = [clk()]
    for _ in range(random.randint(1, 6)):
        r = R()
        if r < 0.5:
            kind = random.choice(["8", "16", "32", "64", "f", "d", "s", "sn", "sys", "ste"])
            if kind == "8": a = "%02x" % random.choice([0, 1, 255, random.getrandbits(8)])
            elif kind == "16": a = "%04x" % random.choice([0, 1, 0xff00, 0xffff, random.getrandbits(16)])
            elif kind == "32": a = "%08x" % random.choice([0, 1, 0x80000000, 0xffffffff, random.getrandbits(32)])
            elif kind == "64": a = "%016x" % random.choice([0, 1, 2**63, 2**64 - 1, random.getrandbits(64)])
            elif kind == "f": a = "%08x" % random.choice([0, 0x80000000, 0x7fc00000, 0xffc00000, 0x7f800000, 0xff800000, 1, 0x7f7fffff, random.getrandbits(32)])
            elif kind == "d": a = random.choice([num(), hexd_nan(), hexd_inf()])
            elif kind == "s": a = hb(bytes(random.getrandbits(8) for _ in range(random.choice([0, 1, 5, 300]))))
            elif kind == "sn": a = "%d:%02x" % (random.choice([0, 1, 0xfeff, 0xff00, 0xff01, 0xffff, 0x10000, 70000]), random.getrandbits(8))
            elif kind == "sys": a = str(random.choice([0, 1, 999999, 1000000, -1, -999999, -1000000, 1999999, 2**62, -2**62, 2**63 - 1, -2**63, random.randint(-10**15, 10**16)]))
            else: a = str(random.choice([0, 1, 999, 1000, -1, -999, -1000, 10**18, -10**18, 2**63 - 1, -2**63, random.randint(-10**18, 10**18)]))
            ops.append("w:%s:%s" % (kind, a))
        elif r < 0.75:
            kind = random.choice(["8", "16", "32", "64", "f", "d", "s", "sys", "ste"])
            n = {"8": 1, "16": 2, "32": 4, "64": 8, "f": 4, "d": 8, "s": 4, "sys": 8, "ste": 8}[kind]
            if kind == "s":
                L = random.choice([0, 1, 3, 0xff00, 0xff01, 0xffff, 0x7fff])
                b = struct.pack(">H", L) + bytes(random.getrandbits(8) for _ in range(random.choice([L, max(0, L - 1), 0, L + 3]) if L < 0x10000 else 0))
            else:
                b = bytes(random.getrandbits(8) for _ in range(random.choice([n, n, max(0, n - 1), 0, n + 2])))
                if kind in ("sys", "ste") and R() < 0.5:
                    b = struct.pack(">Q", random.choice([0, 1, 1700000000, 2**63 - 1, 2**63, 2**64 - 1, 2**40, 10**12]))
            ops.append("r:%s:%s" % (hb(b), kind))
        elif r < 0.9:
            ops.append("fmtf:" + random.choice([num(), hexd_nan(), hexd_inf(), h(random.choice(SPECIAL))]))
        else:
            host = random.choice([good_host(), bad_host()])
            ops.append("res:%s:%d" % (hb(host), random.choice([0, 80, 65535, random.randint(0, 65535)])))
    return " ".join(ops)
def sc_fmt():
    return " ".join("fmtf:" + random.choice([num(), num(), hexd_nan(), hexd_inf()]) for _ in range(random.randint(1, 8)))
def sc_res():
    return " ".join("res:%s:%d" % (hb(random.choice([good_host(), bad_host()])), random.choice([0, 80, 65535, random.randint(0, 65535)])) for _ in range(random.randint(1, 6)))
fixed = [
    "dmp", "sav", "kml", "ld:-", "ld:5753f60f", "ld:5753f60f00000001", "ld:5753f60e00000001", "ld:5753f60f00000002", "ld:5753f60f00000000", "ld:5753f60f0000000000000001010000000000", "ld:5753f60fffffffff", "rt:0:0",
    "w:s:- w:sn:65280:41 w:sn:65281:41 w:sn:70000:42 r:0000:s r:ff00:s r:ff01:s r:ffff:s",
    "fmtf:7ff8000000000000 fmtf:fff8000000000000 fmtf:7ff0000000000000 fmtf:fff0000000000000 fmtf:0000000000000000 fmtf:8000000000000000 fmtf:7fefffffffffffff fmtf:0000000000000001 fmtf:3f80000000000000 fmtf:3f60000000000000 fmtf:3f70000000000000",
    "res:%s:80 res:%s:0 res:%s:65535" % (hb(b"1.2.3.4"), hb(b"::1"), hb(b"abc")),
    # w29: fuehrende Null in pton4; Eingaben, die auch die libc ablehnt (gueltige Formen sind libc-abhaengig)
    "res:%s:80 res:%s:80" % (hb(b"01.2.3.999"), hb(b"::ffff:00.1.2.999")),
    "clk:0:0 cl:a0:1:0000000000000000:0000000000000000:-1 sav rt:0:0 dmp",
    "clk:0:0 cl:a4-7f000001-0:1:8000000000000000:8000000000000000:0 cl:a4-7f000001-0:1:0000000000000000:0000000000000000:0 dmp kml",
    "clk:0:0 cl:a4-7f000001-0:1:3ff0000000000000:3ff0000000000000:0 cl:a4-7f000001-0:1:7ff8000000000000:7ff8000000000000:0 dmp",
]
lines = list(fixed)
gens = [sc_container, sc_container, sc_age, sc_stream, sc_stream, sc_stream, sc_prim, sc_prim, sc_fmt, sc_res]
while len(lines) < N:
    lines.append(random.choice(gens)())
for l in lines[:N]: print(l)
