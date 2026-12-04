#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-2.0-or-later
# Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)
# Generator für drv_nmea. Eine Zeile: <kategorie> <liste1> [<liste2>|-]; Liste = Sätze "x"+Hex, ',' getrennt.
# Prüfsummen: höchstens EIN '*' je Satz (Mac-Referenz bricht beim ersten '*' ab, Android/Rust beim letzten).
# Kein UB: PFLAA strukturiert mit sicheren Wertebereichen (RoughSpeed/-Angle), Müll ohne Buchstaben (kein nan/inf).
import random, sys, os
ANDROID = os.environ.get("NMEA_ANDROID") == "1"   # nur Android: mehrere '*' und '!'-Sätze (Mac-Referenz hat eigenen __APPLE__-Zweig in Checksum.cpp)
R = random.Random(20261130)
N = int(sys.argv[1]) if len(sys.argv) > 1 else 2000

def xor(s):
    c = 0
    for b in s:
        c ^= b
    return c

def hx(b):
    return "x" + b.hex()

def num(x, dec=None, weird=True):
    """Zahl als Text, mit gelegentlichen strtod-Eigenheiten."""
    if dec is None:
        dec = R.choice([0, 1, 2, 3])
    s = ("%.*f" % (dec, x))
    if not weird:
        return s
    r = R.random()
    if r < 0.05: return " " + s
    if r < 0.09: return "+" + s.lstrip("-")
    if r < 0.12: return s + "abc"
    if r < 0.14: return s + "e" + str(R.choice([0, 1, 2]))
    if r < 0.16: return ""
    if r < 0.17: return "-"
    if r < 0.18: return "0x" + format(abs(int(x)) % 256, "x")
    if r < 0.19: return "12abc"
    return s

def tfield(hh, mm, ss, frac):
    s = "%02d%02d%02d" % (hh, mm, ss)
    if frac: s += ".%02d" % R.randrange(100)
    return s

def rand_time(prev=None):
    r = R.random()
    if r < 0.08: return ""
    if r < 0.12: return "250000"
    if r < 0.15: return "126000"
    if r < 0.18: return "120075"
    if r < 0.21: return "-1000"
    if r < 0.23: return "abc"
    if r < 0.26: return "1235"
    if r < 0.30: return "%d" % R.randrange(10**R.randrange(1, 9))
    if r < 0.34: return " 123519"
    if r < 0.37: return "12" + str(R.randrange(60, 99)) + "00"
    if prev is not None and R.random() < 0.6:
        t = prev + R.choice([0, 1, 1, 2, 5, 60, -1, -30, 3600])
        t %= 86400
        return tfield(t // 3600, t // 60 % 60, t % 60, R.random() < 0.3)
    t = R.randrange(86400)
    return tfield(t // 3600, t // 60 % 60, t % 60, R.random() < 0.3)

def t_secs(ts):
    try:
        v = float(ts)
        h = int(v // 10000); m = int(v // 100) - h * 100
        return h * 3600 + m * 60 + int(v - (h * 10000 + m * 100))
    except Exception:
        return None

def ddmm(deg, lon):
    r = R.random()
    d = R.randrange(0, 181 if lon else 91)
    mins = R.random() * 60
    wid = 3 if lon else 2
    if r < 0.05: return "%0*d%s" % (wid, d, "%.4f" % mins)[1:] if False else "%0*d%07.4f" % (wid, d, 60 + R.random() * 5)
    if r < 0.08: return "%0*d" % (wid + 2, R.randrange(10**4))
    if r < 0.10: return ""
    if r < 0.12: return "%0*d%07.4f" % (wid, R.randrange(181, 400), mins)
    if r < 0.14: return " %0*d%07.4f" % (wid, d, mins)
    if r < 0.16: return "-%0*d%07.4f" % (wid, d, mins)
    if r < 0.18: return "%d%07.4f" % (d, mins)[:6]
    if r < 0.20: return "%0*d%07.4f" % (wid, d, mins) + "".join(R.choice("0123456789") for _ in range(R.randrange(20, 40)))
    if r < 0.22: return "0x.8"
    if r < 0.24: return "%0*d%07.4fabc" % (wid, d, mins)
    return "%0*d%07.4f" % (wid, d, mins)

def hemi(lon):
    r = R.random()
    ok = ("E", "W") if lon else ("N", "S")
    if r < 0.06: return ""
    if r < 0.10: return "X"
    if r < 0.13: return ok[0].lower()
    if r < 0.16: return ok[0] + ok[0]
    return R.choice(ok)

def geopoint():
    return [ddmm(0, 0), hemi(0), ddmm(0, 1), hemi(1)]

def status():
    return R.choice(["A", "A", "A", "V", "", "AA", "a"])

def altfield():
    return [num(R.uniform(-100, 4000), R.choice([0, 1, 2])), R.choice(["M", "M", "M", "F", "f", "m", "", "X"])]

def bearing():
    r = R.random()
    if r < 0.1: return ""
    if r < 0.15: return R.choice(["361", "360.5", "-1", "-0.5", "360.99", "-0.99", "0"])
    return num(R.uniform(0, 360), 1)

def date6():
    r = R.random()
    if r < 0.1: return ""
    if r < 0.2: return R.choice(["000000", "320100", "311300", "31019", "3101200", "3a0120", "+10120", " 10120", "010100", "311299", "290200"])
    return "%02d%02d%02d" % (R.randrange(1, 32), R.randrange(1, 13), R.randrange(0, 100))

def s_gga(t):
    f = ["GPGGA", t, *geopoint(), R.choice(["1", "1", "2", "0", "", "9", "300", "4294967297", "-1"]),
         R.choice(["08", "8", "", "12", "99999999999", "x"]), num(R.uniform(0.5, 5), 1), *altfield()]
    if R.random() < 0.6: f += altfield()
    if R.random() < 0.3: f += ["", "", "0000"]
    return f

def s_rmc(t):
    return ["GPRMC", t, status(), *geopoint(), num(R.uniform(0, 80), 1), bearing(), date6(),
            num(R.uniform(0, 20), 1), R.choice(["E", "W", "", "X"])] + (["A"] if R.random() < 0.3 else [])

def s_gll(t):
    return ["GPGLL", *geopoint(), t, status()] + (["A"] if R.random() < 0.3 else [])

def s_gsa():
    f = ["GPGSA", R.choice(["A", "M", ""]), R.choice(["3", "1", "2", "", "x"])]
    for _ in range(12):
        f.append(R.choice(["", "%02d" % R.randrange(1, 33), "x", "99999999999"]))
    f += [num(R.uniform(0.5, 9), 1), num(R.uniform(0.5, 9), 1), num(R.uniform(0.5, 9), 1)]
    return f

def s_hdm():
    return ["HCHDM", bearing(), R.choice(["M", "", "T"])]

def s_mwv():
    return ["WIMWV", bearing(), R.choice(["R", "T", ""]), num(R.uniform(0, 40), 1),
            R.choice(["N", "K", "M", "N", "X", ""]), R.choice(["A", "V"])]

def s_ptas1():
    return ["PTAS1", num(R.uniform(150, 250), 0), num(R.uniform(150, 250), 0), num(R.uniform(1000, 6000), 0),
            num(R.uniform(0, 150), 0)]

def s_pgrmz():
    return ["PGRMZ", num(R.uniform(0, 4000), 0), R.choice(["f", "F", "M", "", "X"]), R.choice(["3", "2", ""])]

def s_pflau():
    return ["PFLAU", R.choice(["0", "1", "5", "", "x", "70000"]), R.choice(["0", "1", "", "2", "x"]),
            R.choice(["0", "1", "2", "", "300"]), R.choice(["0", "1"]), R.choice(["0", "1", "2", "3", "", "300"]),
            R.choice(["0", "-90", "90"]), R.choice(["0", "1", "2"]), R.choice(["", "50", "120"]),
            R.choice(["", "300"]), R.choice(["", "DDEEFF"])]

def s_pflae():
    return ["PFLAE", R.choice(["A", "A", "R", "", "AA"]), R.choice(["0", "1", "2", "3", "", "x", "300"]),
            R.choice(["0", "11", "21", "81", "ff", "", "FFFFF", "x"])]

def s_pflav():
    def v(n):
        return "".join(R.choice("0123456789.abcdefABCDEF-") for _ in range(R.randrange(0, n)))
    f = ["PFLAV", R.choice(["A", "A", "R", ""]), v(12), v(12), v(30)]
    if R.random() < 0.3:
        f[2] = "1.00é"   # Nicht-ASCII (UTF-8) -> CleanASCII
    return f

POOL_IDS = ["DDEEFF", "AABBCC", "123456", "FFFFFF", "0", "DD8F12", "-12", "dd8f12", "!x"]
WEIRD = ["", "-", "abc", " ", "x"]

def s_pflaa(ids=None):
    def maybe(v, p=0.08):
        return R.choice(WEIRD) if R.random() < p else v
    pid = R.choice(ids if ids else POOL_IDS)
    # alle Zahlen kurz und im sicheren Bereich (kein UB in RoughSpeed/RoughAngle)
    f = ["PFLAA", maybe(R.choice(["0", "1", "2", "3"]), 0.05),
         maybe(str(R.randrange(-20000, 20000))), maybe(str(R.randrange(-20000, 20000))),
         maybe(str(R.randrange(-3000, 3000))), maybe(R.choice(["1", "2", "3"])), maybe(pid, 0.03),
         maybe(str(R.randrange(0, 360))), maybe(R.choice(["0", "1.5", "-2.5", "", "10"]), 0.1),
         maybe(R.choice(["0", "25", "30.5", "99"])), maybe(R.choice(["0.0", "1.5", "-3.2", "0.5"])),
         maybe(R.choice(["1", "2", "3", "9", "A", "E", "F", "10", "1F"]), 0.05)]
    if R.random() < 0.15:
        f = f[:R.randrange(1, len(f))]
    return f

def build(fields, cs="ok", mutate=False):
    body = ",".join(fields).encode("latin-1", "replace") if not any(isinstance(x, bytes) for x in fields) else b""
    body = ",".join(fields).encode("utf-8")
    if mutate:
        body = mutate_bytes(body)
    return finish(body, cs)

ALPHA = b"0123456789,.-+ $ABCDEFNSWKMXabcdf\x00\xe9"
def mutate_bytes(b):
    b = bytearray(b)
    for _ in range(R.randrange(1, 4)):
        k = R.random()
        if not b: break
        i = R.randrange(len(b))
        if k < 0.35: b[i] = R.choice(ALPHA)
        elif k < 0.55: del b[i]
        elif k < 0.75: b.insert(i, R.choice(ALPHA))
        elif k < 0.85: del b[i:]
        elif k < 0.92: b[i:i] = bytes(R.choice(ALPHA) for _ in range(R.randrange(1, 40)))
        else: b[i:i] = b"," * R.randrange(1, 6)
    return bytes(b)

def finish(body, cs="ok"):
    if not ANDROID: body = body.replace(b"*", b"+")   # höchstens ein '*' je Satz
    elif R.random() < 0.3: body = body + b"*" + bytes(R.choice(b"0123456789ABCDEF,") for _ in range(R.randrange(0, 4)))
    b = (b"!" if ANDROID and R.random() < 0.2 else b"$") + body
    c = xor(body)
    if cs == "ok": return b + b"*%02X" % c
    if cs == "lower": return b + b"*%02x" % c
    if cs == "bad": return b + b"*%02X" % ((c + R.randrange(1, 256)) % 256)
    if cs == "none": return b
    if cs == "one": return b + b"*%X" % (c & 15)
    if cs == "three": return b + b"*%03X" % c
    if cs == "star": return b + b"*"
    if cs == "junk": return b + b"*%02XZ" % c
    if cs == "crlf": return b + b"*%02X\r\n" % c
    if cs == "space": return b + b"*%02X " % c
    if cs == "empty": return b"$*00"
    if cs == "plus": return b + b"*+%02X" % c
    if cs == "hexpre": return b + b"*0x%02X" % c
    if cs == "big": return b + b"*1%02X" % c
    return b + b"*%02X" % c

CSMODES = ["ok"] * 40 + ["lower", "bad", "bad", "none", "one", "three", "star", "junk", "crlf", "space", "empty", "plus", "hexpre", "big"]

def sentence(kind, t, cs=None, mut=None):
    cs = cs or R.choice(CSMODES)
    if mut is None: mut = R.random() < 0.25
    fn = {"GGA": lambda: s_gga(t), "RMC": lambda: s_rmc(t), "GLL": lambda: s_gll(t), "GSA": s_gsa,
          "HDM": s_hdm, "MWV": s_mwv, "PTAS1": s_ptas1, "PGRMZ": s_pgrmz, "PFLAU": s_pflau,
          "PFLAE": s_pflae, "PFLAV": s_pflav, "PFLAA": s_pflaa}[kind]
    f = fn()
    if kind in ("GGA", "RMC", "GLL", "GSA", "HDM", "MWV") and R.random() < 0.2:
        f[0] = R.choice(["GP", "GN", "II", "GL", "HC", "WI", "G", "1P", "P", "xx", "éé"]) + f[0][2:]
    if kind == "PFLAA": mut = False   # strukturiert (UB-Schutz)
    return finish_fields(f, cs, mut)

def finish_fields(f, cs, mut):
    body = ",".join(f).encode("utf-8")
    if mut:
        body = mutate_bytes(body)
    return finish(body, cs)

def garbage():
    r = R.random()
    n = R.choice([0, 1, 3, 10, 60, 300, 3000])
    chars = bytes(c for c in range(256) if not (chr(c).isalpha() and c < 128) and c not in (ord("*"), 0))
    body = bytes(R.choice(chars) for _ in range(n))
    if r < 0.4: return b"$" + body.replace(b"$", b"")
    if r < 0.6: return finish(b"GPGGA," + body, "ok")
    if r < 0.8: return finish(b"GPRMC," + body, R.choice(["ok", "bad"]))
    return body

def long_line():
    k = R.choice(["GPGGA", "GPRMC", "PFLAA", "GPGSA", "HCHDM"])
    n = R.choice([200, 1000, 5000, 20000])
    body = (k + "," + ",".join(R.choice(["", "1", "12.5", "A", "N", "E"]) for _ in range(n // 3))).encode()
    if k == "PFLAA": body = b"PFLAA,0,10,20,30,1,DDEEFF,90,0,30,0.5,1" + b"," * n
    return finish(body, R.choice(["ok", "bad"]))

def seq_times(n, wrap=False):
    if wrap:
        base = R.choice([86395, 86398, 86399])
        return [(base + 2 * i) % 86400 for i in range(n)]
    base = R.randrange(86400)
    return [(base + i * R.choice([0, 1, 5])) % 86400 for i in range(n)]

def tf(t):
    return tfield(t // 3600, t // 60 % 60, t % 60, R.random() < 0.2)

def scenario():
    cat = R.choice(["GGA", "GGA", "RMC", "RMC", "GLL", "GSA", "HDM", "MWV", "PTAS1", "PGRMZ", "PFLAU", "PFLAE",
                    "PFLAV", "PFLAA", "MIX", "MIX", "MIX", "WRAP", "BADCS", "GARBAGE", "LONG", "FLARM", "FULL", "NMEACOMP", "FULLC"])
    sents = []
    if cat in ("GGA", "RMC", "GLL", "GSA", "HDM", "MWV", "PTAS1", "PGRMZ", "PFLAU", "PFLAE", "PFLAV", "PFLAA"):
        k = R.randrange(1, 5)
        ts = seq_times(k)
        for i in range(k):
            sents.append(sentence(cat, tf(ts[i]) if R.random() < 0.9 else rand_time()))
    elif cat == "MIX":
        k = R.randrange(2, 8)
        ts = seq_times(k)
        for i in range(k):
            kind = R.choice(["RMC", "GGA", "GLL", "GSA", "HDM", "MWV", "PTAS1", "PGRMZ", "PFLAU", "PFLAA", "PFLAE", "PFLAV"])
            cs = R.choice(CSMODES[:50])
            sents.append(sentence(kind, tf(ts[i]), cs))
    elif cat == "WRAP":
        ts = seq_times(R.randrange(3, 7), wrap=True)
        for t in ts:
            kind = R.choice(["RMC", "GGA", "GLL"])
            sents.append(sentence(kind, tf(t), "ok", False))
    elif cat == "BADCS":
        for i in range(R.randrange(1, 5)):
            kind = R.choice(["RMC", "GGA", "GLL", "HDM", "PTAS1", "PGRMZ", "PFLAU"])
            sents.append(sentence(kind, tf(R.randrange(86400)), R.choice(CSMODES[40:]), False))
    elif cat == "GARBAGE":
        for i in range(R.randrange(1, 6)):
            sents.append(garbage())
    elif cat == "LONG":
        sents.append(long_line())
        sents.append(sentence("GGA", "120000", "ok", False))
    elif cat == "FLARM":
        ids = POOL_IDS[:R.randrange(2, 7)]
        for i in range(R.randrange(2, 10)):
            kind = R.choice(["PFLAA", "PFLAA", "PFLAA", "PFLAU", "PFLAE", "PFLAV"])
            if kind == "PFLAA":
                f = s_pflaa(ids)
                sents.append(finish_fields(f, R.choice(CSMODES[:45]), False))
            else:
                sents.append(sentence(kind, "120000", R.choice(CSMODES[:45])))
    elif cat == "FULL":
        n = R.randrange(75, 90)
        for i in range(n):
            f = s_pflaa(["%06X" % (0x100000 + i * 17 + R.randrange(3))])
            sents.append(finish_fields(f, "ok", False))
    elif cat == "FULLC":
        for i in range(R.randrange(52, 62)):
            f = s_pflaa(["%06X" % (0x100000 + i * 13)], ) if False else ["PFLAA", "0", "100", "200", "30", "1", "%06X" % (0x100000 + i * 13), "90", "0", "30", "0.5", "1"]
            sents.append(finish_fields(f, "ok", False))
    elif cat == "NMEACOMP":
        ts = seq_times(4)
        for i in range(4):
            kind = R.choice(["RMC", "GGA", "PGRMZ", "PTAS1", "MWV", "HDM", "PFLAU", "PFLAA"])
            sents.append(sentence(kind, tf(ts[i]), "ok", False))
    # Reihenfolge: gelegentlich ein gültiger RMC mit 'A' voran, damit GGA den Geoid-Zweig erreicht
    if cat in ("GGA", "MIX") and R.random() < 0.5:
        sents.insert(0, finish_fields(["GPRMC", "120000", "A", "4807.0380", "N", "01131.0000", "E", "10.5", "84.4", "230394", "3.1", "W"], "ok", False))
    l2 = None
    if cat == "FULLC":
        l2 = []
        for i in range(R.randrange(52, 62)):
            f = ["PFLAA", "0", "100", "200", "30", "1", "%06X" % (0x200000 + i * 13), "90", "0", "30", "0.5", "1"]
            l2.append(finish_fields(f, "ok", False))
        return cat, sents, l2
    if cat in ("NMEACOMP", "MIX", "FLARM", "GGA", "RMC") and R.random() < 0.6 or R.random() < 0.05:
        l2 = []
        ts = seq_times(R.randrange(1, 5))
        for i in range(len(ts)):
            kind = R.choice(["RMC", "GGA", "PGRMZ", "PTAS1", "MWV", "HDM", "PFLAU", "PFLAA", "GSA", "PFLAE", "PFLAV"])
            l2.append(sentence(kind, tf(ts[i]), "ok", False))
    return cat, sents, l2

def enc(lst):
    if not lst: return "-"
    return ",".join(hx(s) for s in lst)

for _ in range(N):
    cat, s1, s2 = scenario()
    line = "%s %s" % (cat, enc(s1))
    if s2: line += " " + enc(s2)
    print(line)

# ---------------- Einheitenmodus "U": Prüfsumme, CSVLine, NMEAInputLine, provide_*, Validity, Attitude ----------------
_U = random.Random(5150)
def uhx(b):
    return "x" + bytes(b).hex()

def u_ck():
    k = _U.choice(["gga", "rand", "none", "bad", "multi", "empty", "bang", "hexcase", "long"])
    body = bytes(_U.choice(b"ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789,.-+ ") for _ in range(_U.randrange(0, 40)))
    pre = _U.choice([b"", b"$", b"!", b"$$"])
    if k == "empty": return "U ck x"
    if k == "none": return "U ck " + uhx(pre + body)
    if k == "long": body = body * 40
    cs = xor((pre[1:] if pre[:1] in (b"$", b"!") else pre) + body)
    if k == "bad": cs = (cs + _U.randrange(1, 255)) % 256
    t = pre + body + b"*" + (("%02x" if k == "hexcase" else "%02X") % cs).encode()
    if k == "multi" and ANDROID: t = pre + body + b"*12" + t[len(pre) + len(body):]
    if k == "bang": t = t + _U.choice([b"", b"Z", b" ", b"0", b"1F", b"-1"])
    if _U.random() < 0.15: t = pre + body + b"*" + _U.choice([b"", b"ZZ", b"100", b"FFF", b"+5", b" 5", b"0x5", b"5G"])
    return "U ck " + uhx(t)

# "nan(a b)" bewusst nicht: Mac-libc nimmt beliebige Zeichen bis ")" an, C-Norm (Rust) nur Buchstaben/Ziffern/_
FR = ["12.5", "-3", "+7", "0x1F", "-0x5", "1e5", "inf", "-inf", "INFINITY", "nan", "NaN", "NAN(abc)", "abc", "", " ", "  5", "5 ",
      "9999999999999999999", "-9999999999999999999", "18446744073709551615", "18446744073709551616", "-9223372036854775808",
      "9223372036854775808", "4294967295", "4294967296", "-1", "1e400", "-1e400", "1e-400", "4.9e-324", "1.7976931348623157e308",
      "1e", "1e+", "1.e5", ".5", "5.", ".", "-.5e-3", "0.1e1000", "00012", "1_0", "0x", "0xg", "0x1.8p3", "0X.8", "0x1p-1074",
      "0x1p1024", "0x.0000000000001p0", "0x1p", "0x1p+", "0x1.fffffffffffffp1023", "0x1.fffffffffffff8p0", "0x0.0p0", "0x00000001",
      "0.000000000000000000000000000001", "123456789012345678901234567890", "2.2250738585072014e-308", "2.2250738585072011e-308",
      "9007199254740993", "0.30000000000000004", "1.00000000000000011102230246251565404236316680908203125",
      "1.00000000000000011102230246251565404236316680908203126", "7FFFFFFF", "ff", "FFFFFFFFF", "G1", "-A", "+", "-", "1e-5", "1E5",
      "AB", "XY", "A", "X", "ABC", "0x1p3000", "0x1p-3000", "0x1p-1100", "0x1p99999999999", "1e99999999999", "1e-99999999999",
      "nan(abc", "nan(", "NAN(a_1)", "-nan(x)", "infx", "in", "n", "na", "0x" + "f" * 40 + ".8p0", "0x1." + "0" * 40 + "1p0", "0x1" + "0" * 40,
      "0x1fffffffffffffffff", "0x1ffffffffffffffffffff.8p-3", "0x.00000000000000000000000001p9", "0x0p0", "0x0.0000000000000000000000000p5",
      "0x1.0000000000000000000000000000001p0", "0x10000000000000001p0", "90", "180.5", "360", "361", "-1", "-0.5", "-2", "0", "1999.9", "2000", "50", "1 2", "1,2"]
FRI = ["90", "180.5", "360", "361", "-1", "-0.5", "-2", "0", "1999.9", "2000", "50", "12", "abc", "", "-0", "1e2", "0x10", "5x"]
CSVOPS = "vsnfordlibdhDLWNHCeRc"

def u_line(inp):
    n = _U.randrange(0, 9)
    pool = FRI if (inp and _U.random() < 0.5) else FR
    if inp: pool = [x for x in pool if "nan" not in x.lower()]   # NaN als Kurs: Assert in Angle::AsBearing (Original-UB)
    parts = [_U.choice(pool) for _ in range(n)]
    s = ",".join(parts).encode()
    if _U.random() < 0.15: s += b"," * _U.randrange(1, 3)
    if _U.random() < 0.15: s = b"," + s
    if _U.random() < 0.12: s = s + b"*" + _U.choice([b"12", b"", b"7F,1.5"])
    if _U.random() < 0.08: s = s[:len(s) // 2] + b"\x00" + s[len(s) // 2:]
    return s

def u_ops(inp):
    ops = CSVOPS + ("BKS" * 3 if inp else "")
    return "".join(_U.choice(ops) for _ in range(_U.randrange(1, 14)))

def u_csv(inp):
    return "U %s %s %s" % ("inp" if inp else "csv", uhx(u_line(inp)), u_ops(inp))

def fl(a, b, dec=2):
    return ("%." + str(dec) + "f") % _U.uniform(a, b)

def u_info():
    ops = []
    for _ in range(_U.randrange(1, 9)):
        k = _U.choice(["T", "DA", "BT", "WB", "CB", "PT", "WP", "CP", "SP", "DP", "PI", "SC", "BA", "TW", "IW", "TA", "IA", "NV", "TE", "NT",
                       "EW", "EI", "FL", "GS", "LA", "GA", "BT", "PT", "GA", "WB", "WP", "TA", "IA", "GS"])
        if k == "T": ops.append("T:" + fl(0, 90000))
        elif k == "DA": ops.append("DA:%d:%d:%d" % (_U.choice([2020, 2026, 1999, 1800, 2500]), _U.randrange(1, 13), _U.randrange(1, 32)))
        elif k in ("BT", "WB", "PT", "WP", "GA"): ops.append("%s:%s" % (k, fl(-100, 9000)))
        elif k in ("CB", "CP"): ops.append(k)
        elif k in ("SP", "DP", "PI"): ops.append("%s:%s" % (k, fl(0, 1100)))
        elif k == "SC": ops.append("SC:%s:%s" % (fl(0.5, 1.5, 3), fl(-1, 1, 3)))
        elif k == "BA": ops.append("BA:%s:%s" % (fl(10, 80), fl(10, 80)))
        elif k in ("TW", "IW"): ops.append("%s:%s:%s" % (k, fl(10, 80), fl(-100, 9000)))
        elif k in ("TA", "IA"): ops.append("%s:%s" % (k, fl(10, 80)))
        elif k in ("NV", "TE", "NT"): ops.append("%s:%s" % (k, fl(-5, 5)))
        elif k in ("EW", "EI"): ops.append("%s:%s:%s" % (k, fl(0, 359), fl(0, 30)))
        elif k == "FL": ops.append("FL:%s:%s:%s" % (fl(-10, 20, 4), fl(40, 60, 4), fl(0, 2000)))
        elif k == "GS": ops.append("GS:%s" % _U.choice(["0", "1", "2", "2.5", "30"]))
        elif k == "LA": ops.append("LA:%s:%s" % (fl(-10, 20, 4), fl(40, 60, 4)))
    return "U info " + ",".join(ops)

def u_val():
    ops = []
    for _ in range(_U.randrange(2, 14)):
        k = _U.choice(["ua", "ub", "ua", "ub", "ca", "cb", "xa", "oa", "m", "p", "fa", "fd", "ia", "xa", "oa", "fa"])
        t = _U.choice([_U.randrange(1, 40), _U.randrange(1, 4000), _U.randrange(1, 400)])
        if k in ("ua", "ub"): ops.append("%s:%d.%d" % (k, t, _U.randrange(0, 100)))
        elif k in ("xa", "oa"): ops.append("%s:%d:%d" % (k, t, _U.choice([0, 500, 1000, 5000, 60000, 300000])))
        elif k == "fa": ops.append("fa:%d" % _U.choice([0, 1000, 5000, 60000, 300000]))
        else: ops.append(k)
    return "U val " + ",".join(ops)

def u_cmp():
    K = 31
    p = _U.choice([0.2, 0.5, 0.8])
    def side(al):
        return ("1" if al else "0") + "".join("1" if _U.random() < p else "0" for _ in range(K))
    return "U cmp " + side(_U.random() < 0.6) + side(_U.random() < 0.9)

def u_cmp2():
    p = _U.choice([0.3, 0.6, 0.9])
    return "U cmp2 " + "".join("1" if _U.random() < p else "0" for _ in range(12))

def u_tok():
    out = []
    for tk in FR:
        h = uhx(tk.encode())
        for op in "DLWNHdlhCbi":
            out.append("U csv %s %s" % (h, op))
        out.append("U csv %s %s" % (uhx((tk + ",XY," + tk + ",Z").encode()), "CCCC"))
        out.append("U csv %s %s" % (uhx((tk + ",AB").encode()), "Cc"))
    return out

def u_all():
    out = []
    out += u_tok()
    for _ in range(300): out.append(u_cmp())
    for _ in range(300): out.append(u_cmp2())
    for _ in range(80): out.append(u_ck())
    for _ in range(500): out.append(u_csv(False))
    for _ in range(500): out.append(u_csv(True))
    for _ in range(200): out.append(u_info())
    for _ in range(200): out.append(u_val())
    for i in range(64): out.append("U att " + format(i, "06b"))
    return out

for _l in u_all(): print(_l)

for _lat in ["99999999999999.0000", "4294967296%s" % "00.0000", "42949672950.0000", "A0807.0380", "-4807.0380", "4807", ".0380", "7.0380", "4807.", "48x07.0380"]:
    for _lon in ["01131.0000", "99999999999999.0000", "7.0000"]:
        print("RMC " + enc([finish_fields(["GPRMC", "120000", "A", _lat, "N", _lon, "E", "10.5", "84.4", "230394", "3.1", "W"], "ok", False),
                              finish_fields(["GPGGA", "120001", _lat, "N", _lon, "E", "1", "08", "0.9", "545.4", "M", "46.9", "M", "", ""], "ok", False)]))
