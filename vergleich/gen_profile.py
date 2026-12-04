#!/usr/bin/env python3
# Erzeugt Testeingaben (Zufall + Grenzfaelle + kaputte Zeilen) fuer drv_profile. Aufruf: gen_profile.py [anzahl] > eingaben.txt
# Textargumente = Hex der Bytes ("-" = leer), Doubles = Hex der Bits. Je Hauptfunktion max(250, N//8) Faelle.
import random, struct, sys, os
random.seed(int(os.environ.get("SEED", "7")))
N = int(sys.argv[1]) if len(sys.argv) > 1 else 2000
K = max(250, N // 8)
ri = random.randint
ch = random.choice
h = lambda x: struct.pack('>d', x).hex()
def tx(b):
    if isinstance(b, str):
        b = b.encode('utf-8')
    return bytes(b).hex() if b else "-"

WEIRD = b" 0123456789+-:.,=\"#\x00\x01\x7f\x80\xff\r\n$*!\\^~%"
ASCII = b"abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789_-.:/ "
KEYS = [b"k", b"Key", b"MapScale", b"a b", b"Vega1", b"AirspaceFile", b"x" * 40, b"\xc3\xa4\xc3\xb6", b"UiZ", b"", b"key.with.dots"]

def utf8_text(n, allow_ctrl=False):
    s = ""
    for _ in range(n):
        k = ri(0, 9)
        if k < 5: c = chr(ri(0x20, 0x7e))
        elif k < 7: c = chr(ri(0xa0, 0x7ff))
        elif k < 9:
            c = chr(ri(0x800, 0xffff))
            if 0xd800 <= ord(c) <= 0xdfff: c = "\u20ac"
        else: c = chr(ri(0x10000, 0x10ffff))
        s += c
    return s.encode('utf-8')

def junk(n):
    return bytes(ri(0, 255) for _ in range(n))

def mutate(s, keep_nl=False):
    s = bytearray(s)
    for _ in range(ri(0, 3)):
        k = ri(0, 5)
        if k == 0 and s: del s[ri(0, len(s) - 1)]
        elif k == 1: s.insert(ri(0, len(s)), ch(WEIRD))
        elif k == 2 and s: s[ri(0, len(s) - 1)] = ch(WEIRD)
        elif k == 3 and s: s = s[:ri(0, len(s))]
        elif k == 4: s += bytes(ch(WEIRD) for _ in range(ri(1, 3)))
        elif k == 5 and s: s[ri(0, len(s) - 1)] = ord(ch("0123456789"))
    if not keep_nl:
        s = bytearray(c for c in s if c not in (10, 13))
    return bytes(s)

WS = [b"", b"", b"", b" ", b"  ", b"\t", b"\n", b"\x0b", b"\x0c", b"\r", b" \t"]
BOUNDS_I = ["2147483647", "2147483648", "2147483649", "4294967295", "4294967296", "4294967297", "9223372036854775807",
            "9223372036854775808", "9223372036854775809", "18446744073709551615", "18446744073709551616",
            "65535", "65536", "255", "256", "32767", "32768", "65537", "0", "00", "007", "1", "99999999999999999999999",
            "-1", "-2147483648", "-2147483649", "-9223372036854775808", "-9223372036854775809", "-18446744073709551615",
            "-18446744073709551616", "-0", "+0", "+5", "-5"]
HEXB = ["7fffffff", "80000000", "ffffffff", "100000000", "ffffffffffffffff", "10000000000000000", "7fffffffffffffff",
        "8000000000000000", "ff", "100", "ffff", "10000", "0", "00", "deadbeef", "DEADBEEF", "1f"]
def numstr():
    k = ri(0, 14)
    w = ch(WS)
    if k <= 2:
        t = ch(BOUNDS_I)
    elif k <= 4:
        t = ch(["", "+", "-"]) + ch(["0x", "0X", "0x", "0"]) + ch(HEXB)
    elif k == 5:
        t = ch(["", "-", "+"]) + str(ri(0, 10 ** ri(1, 25)))
    elif k == 6:
        t = ch(["", "-", "+"]) + ch(["0x", "0X", "0", "0b", "0o", "00x", "0xg", "0x ", "0x-1", "0x+1", "0x.", "08", "09", "0789", "0_1"])
    elif k == 7:
        t = ch(["", "-", "+"]) + str(ri(0, 99999)) + ch([".", ".5", ".50", "e3", "E-2", ".5e1", "e", "e+", " 7", "abc", "\x00", "\x00 5", ",5", " ", "  x", "u", "L", "ull", "z"])
    elif k == 8:
        t = ch(["true", "false", "1", "0", "yes", "no", "True", "TRUE", "0 ", " 0", "00", "-0", "+1", "1abc", "off", "", "\"1\"", "\"0\""])
    elif k == 9:
        t = ch(["", "-", "+"]) + ch(["0x", "0X"]) + "".join(ch("0123456789abcdefABCDEFgG") for _ in range(ri(1, 20)))
    elif k == 10:
        t = ch(["", "-"]) + "".join(ch("0123456789") for _ in range(ri(15, 60)))
    elif k == 11:
        t = ch(["", "-", "+"]) + ch(["0", "1", "2", "3", "4", "5", "6", "7", "8", "9"]) + "".join(ch("0123456789 \t") for _ in range(ri(0, 6)))
    elif k == 12:
        t = ch(["", "-", "+"]) + str(ri(0, 3000000000))
    elif k == 13:
        t = ch(["", "-", "+"]) + "0" * ri(1, 30) + str(ri(0, 300))
    else:
        t = ""
    return w + t.encode('latin-1', 'replace')

FLT_SPECIAL = ["inf", "-inf", "+inf", "infinity", "INF", "Infinity", "infinit", "infx", "nan", "-nan", "NaN", "nan()", "nan(abc)", "nan(0x1)",
               "nan(", "1e400", "-1e400", "1e-400", "-1e-400", "4.9e-324", "2.2250738585072014e-308", "2.2250738585072011e-308",
               "1.7976931348623157e308", "1.7976931348623159e308", "5e-324", "2.4703282292062327e-324", "2.4703282292062328e-324",
               "0x1p3", "0x1P-3", "0x1.8p1", "-0x1.fffffffffffffp1023", "0x1p1024", "0x.8p1", "0x1p", "0x1p+", "0x", "0x.", "0xp1", "0x1.p0",
               "0x1.0000000000000800000p0", "0x1.00000000000008p0", "0x1.00000000000018p0", "0x1.00000000000008000001p0", "0x0.0000000000001p-1022",
               "0x1p-1074", "0x1p-1075", "0x1.8p-1075", "0x1.0000000000001p-1075", "0x123456789abcdef123p-4", "0X1P2",
               "1e", "1e+", "1e-", ".e1", "e1", ".", "-.", "+.5", "-.5e-3", "5.", "00.5", "1_000", "1,5", "123456789012345678901234567890",
               "0.1", "0.2", "0.3", "9007199254740993", "9007199254740992.5", "1.00000000000000011102230246251565404236316680908203125",
               "1.00000000000000011102230246251565404236316680908203126", "1.00000000000000011102230246251565404236316680908203124",
               "8.5", "0.5", "2.5", "1e23", "8.41e21", "1e22", "1e21", "123e-2", "-0", "-0.0", "0.0000001", "7.0", "1d3", "1f", "1.5f", " 1.5", "\t-1.5"]
def fltstr():
    k = ri(0, 9)
    w = ch(WS)
    if k <= 3:
        t = ch(FLT_SPECIAL)
    elif k <= 6:
        t = ch(["", "-", "+"]) + str(ri(0, 10 ** ri(1, 20))) + ch(["", ".", ".5"]) + (str(ri(0, 99999)) if ri(0, 1) else "") + ch(["", "e", "E", "e5", "e-5", "e+300", "e-300", "e400", "e-330", "x", " ", "abc"])
    elif k == 7:
        t = ch(["", "-"]) + "".join(ch("0123456789") for _ in range(ri(1, 25))) + "." + "".join(ch("0123456789") for _ in range(ri(1, 25))) + ch(["", "e3", "e-10"])
    elif k == 8:
        t = ch(["", "-"]) + ch(["0x", "0X"]) + "".join(ch("0123456789abcdef") for _ in range(ri(1, 20))) + ch(["", ".", ".8", ".fff"]) + ch(["", "p1", "p-3", "p10", "P-1080", "p+1100", "p"])
    else:
        t = "%.*f" % (ri(0, 12), random.uniform(-1e6, 1e6))
    return w + t.encode('latin-1', 'replace')

def lonlat():
    k = ri(0, 9)
    lo, la = random.uniform(-180, 180), random.uniform(-90, 90)
    if k == 0: return b"%f %f" % (lo, la)
    if k == 1: return ch([b"180 90", b"-180 -90", b"180.000001 0", b"0 90.0000001", b"-180.000001 0", b"0 -90.0000001", b"0 0", b"7.5 47.5", b"0x10 0x20", b"nan nan", b"inf 0", b"0 inf", b"nan 0", b"0 nan", b"-0 -0"])
    if k == 2: return b"%f %f " % (lo, la)
    if k == 3: return b"%f  %f" % (lo, la)
    if k == 4: return b"%f" % lo
    if k == 5: return b" %f %f" % (lo, la)
    if k == 6: return b"%f %f abc" % (lo, la)
    if k == 7: return b"%f,%f" % (lo, la)
    if k == 8: return b"%.10f %.10f" % (lo, la)
    return b"%g %g" % (lo, la)

PATHS = [b"%LOCAL_PATH%\\foo\\bar.txt", b"%LOCAL_PATH%\\", b"%LOCAL_PATH%\\\\\\", b"%LOCAL_PATH%/x", b"%LOCAL_PATH%\\/a\\b/c", b"%LOCAL_PATH%", b"%local_path%\\a",
         b"/pd/x/y", b"/pd", b"/pd/", b"/pdx/y", b"/pd/a\\b", b"a\\b/c", b"dir/", b"dir\\", b"\\", b"/", b"file", b"C:\\a\\b.txt", b"%LOCAL_PATH%\\a\\b\\", b"/other/p/q.xcsoar",
         b"%LOCAL_PATH%\\" + b"d" * 300, b"/pd/" + b"e" * 300, "%LOCAL_PATH%\\\u00e4\u00f6\u00fc\\x.txt".encode(), "/pd/\u00e4/\u20ac.txt".encode(), b"\\\\srv\\share\\f", b"/pd/./x", b"/pd//x", b".", b"..", b"a/.", b"a\\.b"]
def pathstr():
    if ri(0, 5) == 0: return mutate(ch(PATHS))
    return ch(PATHS)

def valuestr():
    k = ri(0, 8)
    if k == 0: return numstr()
    if k == 1: return fltstr()
    if k == 2: return lonlat()
    if k == 3: return pathstr()
    if k == 4: return utf8_text(ri(0, 12))
    if k == 5: return mutate(bytes(ch(ASCII) for _ in range(ri(0, 10))))
    if k == 6: return junk(ri(0, 8)).replace(b"\n", b"x").replace(b"\r", b"y")
    if k == 7: return utf8_text(ri(0, 200)).replace(b"\n", b"x")
    return ch([b"", b"0", b"1", b"-1", b"true", b"\"", b"a\"b"])

def kvline(key=None, value=None):
    if key is None: key = ch(KEYS) if ri(0, 2) else bytes(ch(ASCII) for _ in range(ri(1, 8))).replace(b"=", b"")
    if value is None: value = valuestr()
    v = value
    k = ri(0, 11)
    if k <= 5: return key + b"=" + v
    if k == 6: return key + b"=\"" + v.replace(b"\"", b"") + b"\""
    if k == 7: return key + b" = " + v
    if k == 8: return b"  " + key + b"  =  \"" + v.replace(b"\"", b"") + b"\"  "
    if k == 9: return key + b"=\"" + v.replace(b"\"", b"")   # Anfuehrungszeichen nicht geschlossen
    if k == 10: return key + b"=\"\""
    return key + b"=" + v + b"\""

EOLS = [b"\n", b"\n", b"\n", b"\r\n", b"\r\n", b"\n\n", b"\r\r\n", b"\n\r"]
def line_set(n=None):
    out = []
    n = n if n is not None else ri(0, 12)
    for _ in range(n):
        k = ri(0, 17)
        if k <= 8: ln = kvline()
        elif k == 9: ln = b"# " + utf8_text(ri(0, 10))
        elif k == 10: ln = b""
        elif k == 11: ln = bytes(ch(ASCII) for _ in range(ri(1, 12)))              # ohne '='
        elif k == 12: ln = b"=" + valuestr()                                        # leerer Schluessel
        elif k == 13: ln = b"Vega" + bytes(ch(ASCII) for _ in range(ri(0, 5))) + b"=" + valuestr()
        elif k == 14: ln = mutate(kvline(), keep_nl=False)
        elif k == 15: ln = kvline(value=utf8_text(ri(0, 30)))
        elif k == 16: ln = kvline(value=junk(ri(0, 12)).replace(b"\n", b"").replace(b"\r", b""))
        else: ln = ch([b"#", b"#=", b"  #x=1", b"a=#", b"Veg=1", b"vega=1", b"Vega=", b"k=\"\"x", b"k=\"a\"b\"c"])
        out.append(ln + ch(EOLS))
    data = b"".join(out)
    if data and ri(0, 4) == 0:       # letzte Zeile ohne Zeilenende
        data = data.rstrip(b"\r\n")
    return data

def bigfile():
    k = ri(0, 7)
    L = ch([524285, 524286, 524287, 524288, 524289, 524290])
    if k == 0:   # eine Zeile (kv) mit L Bytes ohne Zeilenende
        body = b"k=" + b"v" * (L - 2); return b"a=1\n" + body
    if k == 1:   # lange Zeile mit \n am Ende
        return b"k=" + b"w" * (L - 2) + b"\nz=2\n"
    if k == 2:   # sehr lange Zeile, dann normale Zeilen
        return b"x=" + b"y" * (L + ri(0, 5000)) + b"\nq=1\n"
    if k == 3:   # viele kurze Zeilen ueber die 16-KiB- und Verdopplungsgrenzen
        return b"".join(b"key%d=value%d\n" % (i, i) for i in range(ri(1200, 3000)))
    if k == 4:   # Zeilen knapp unter 16384 / ueber 16384
        return b"".join(b"p%d=" % i + b"u" * ri(16370, 16400) + b"\n" for i in range(3))
    if k == 5:   # Zeile genau an Verdopplungsgrenzen (32768, 65536, 131072, 262144)
        n = ch([16383, 16384, 16385, 32767, 32768, 32769, 65535, 65536, 65537, 131071, 131072, 262143, 262144, 262145])
        return b"m=" + b"a" * (n - 2) + ch([b"\n", b"", b"\r\n"]) + b"n=1\n"
    if k == 6:   # \r\n am Grenzfall
        return b"c=" + b"d" * (L - 3) + b"\r\ne=1\n"
    return b"a=1\n" + b"#" + b"c" * (L - 1) + b"\nb=2\n"

def filedata(allow_big=True):
    if allow_big and ri(0, 60) == 0: return bigfile()
    return line_set()

out = []
def emit(*a): out.append(" ".join(str(x) for x in a))

# --- load ---
for _ in range(K):
    emit("load", tx(filedata()))
for d in [b"", b"\n", b"\r\n", b"a", b"=", b"a=", b"=a", b"a=b", b"a=\"b\"", b"a=\"", b"a=\"\"", b"#\n", b"\x00=1\n", b"a\x00b=1\nc=2\n", b"a=1\x00zz\nb=2\n", b"\xff=1\n", b"k=\xff\xfe\n",
          b"a=1\na=2\n", b"b=1\na=2\n", b"B=1\na=2\nA=3\n", b"\xc3\xa4=1\nz=2\na=3\n", b"Vega=1\nVegax=2\nVeg=3\n", b"   a   =   b   \n", b"a=b   \n", b"a = \"b c\"  \n", b"\xef\xbb\xbfa=1\n"]:
    emit("load", tx(d))

# --- getall ---
BS = [1, 2, 3, 4, 5, 6, 8, 16, 33, 64, 100, 255, 300, 301, 600, 4096, 4100]
for i in range(K * 2):
    key = ch(KEYS[:7] + KEYS[7:8])
    v = valuestr()
    if ri(0, 15) == 0: v = utf8_text(ri(100, 5200))
    if ri(0, 9) == 0: v = v.replace(b"\x00", b"")
    d = b"x=1\n" + kvline(key=key if key and b"=" not in key else b"k", value=v) + ch(EOLS) + line_set(ri(0, 3))
    qk = key if ri(0, 6) else b"zz"
    pv = ch([b"N", b"N", b"", b"/pd/x/y", b"/pd/foo", b"/pd", b"a\\b"]) if ri(0, 1) else v
    pa = "N" if pv == b"N" else tx(pv)
    emit("getall", tx(d), tx(qk), ch(BS), pa)
# gezielt: ein Wert, Schluessel "k"
for v in BOUNDS_I + FLT_SPECIAL + [p.decode('latin-1') for p in PATHS] + ["12 34", "-180 -90", "180 90", "0 0", "1 2 3", "1e2 5", "nan nan"]:
    vb = v.encode('latin-1', 'replace') if isinstance(v, str) else v
    emit("getall", tx(b"k=" + vb + b"\n"), tx(b"k"), ch(BS), tx(vb))
# Wert mit fuehrenden Leerzeichen: Datei-Reader entfernt sie, deshalb ueber Anfuehrungszeichen: k="  7"
for v in [b" 7", b"  -7", b"\t8", b"\n9", b"7 ", b" 0x1F ", b"+7", b"-0x10", b" 1.5 ", b"  nan"]:
    emit("getall", tx(b"k=\"" + v + b"\"\n"), tx(b"k"), 16, "N")

# --- set ---
def settok():
    ty = ch("silubdegprm")
    key = ch(KEYS[:7] + [b"", b"Zz"] + [b"a\x00b"] * 1)
    kk = tx(key)
    if ty == 's': return "s:%s:%s" % (kk, tx(valuestr()))
    if ty == 'i': return "i:%s:%d" % (kk, ch([0, 1, -1, 2147483647, -2147483648, ri(-10**6, 10**6), ri(-10**9, 10**9)]))
    if ty == 'l': return "l:%s:%d" % (kk, ch([0, -1, 9223372036854775807, -9223372036854775808, ri(-10**12, 10**12), 2147483648, -2147483649]))
    if ty == 'u': return "u:%s:%d" % (kk, ch([0, 1, 4294967295, 65536, ri(0, 10**6), ri(0, 4294967295)]))
    if ty == 'b': return "b:%s:%d" % (kk, ri(0, 1))
    if ty == 'd': return "d:%s:%s" % (kk, h(dval()))
    if ty == 'e': return "e:%s:%d" % (kk, ri(-5, 100))
    if ty == 'g': return "g:%s:%s:%s" % (kk, h(random.uniform(-90, 90) if ri(0, 3) else ch([0.0, -0.0, 180.0, 90.0, 1e-7, 123456.789, 1e10])), h(random.uniform(-180, 180) if ri(0, 3) else ch([0.0, 359.9999999, 1e12, -1e12])))
    if ty == 'p': return "p:%s:%s" % (kk, ch(["N", tx(pathstr()), tx(pathstr()), "-"]))
    if ty == 'r': return "r:%s" % kk
    return "m:%s" % tx(ch([b"0", b"1"]))
def dval():
    k = ri(0, 14)
    if k == 0: return ch([0.0, -0.0, 1.0, -1.0, 0.5, 0.25, 0.125, 0.0078125, 0.0000005, 0.0000015, 0.0000025, 1.0000005, 2.5, 3.5, -2.5, 0.1, 0.2, 0.3, 1e-7, -1e-7, 1e-6, 5e-7, 4.9999999e-7, 1e15, 1e22, 1e29, 123456789.123456789, 1.5e-6, 2.5e-6, 0.0000075])
    if k == 1: return ch([float('inf'), float('-inf'), float('nan'), -float('nan'), -float('nan')])
    if k == 2: return struct.unpack('>d', struct.pack('>q', ri(0, (1 << 63) - 1)))[0] % 1e30 if False else random.uniform(-1e29, 1e29)
    if k == 3: return ri(-10**9, 10**9) / ch([2, 4, 8, 16, 128, 1024, 10, 100, 1000000, 3])
    if k == 4: return random.uniform(-1, 1) * 10 ** ri(-12, 28)
    if k == 5: return (ri(0, 10**7) + 0.5) / 10 ** ri(0, 7)
    return random.uniform(-1000, 1000)
for _ in range(K):
    init = ch([tx(filedata(False)), tx(filedata(False)), "-"])
    toks = [settok() for _ in range(ri(1, 8))]
    emit("set", init, *toks)

# --- round ---
for _ in range(K):
    emit("round", tx(filedata()))

# --- lines ---
for _ in range(K):
    emit("lines", tx(filedata()))
for d in [b"", b"\n", b"\n\n", b"\r", b"\r\n", b"a", b"a\n", b"a\r\n", b"a\rb\n", b"\r\r\n", b"a\x00b\nc\n", b"\x00\n", b"\n\x00", b"a\nb", b"a\r\n\r\nb"]:
    emit("lines", tx(d))

# --- kvread (mit Trennzeichen) ---
for i in range(K):
    sp = ch([61, 61, 61, 58, 59, 44, 32, 35, 34, 255, 1, 128])
    d = filedata()
    if sp != 61: d = d.replace(b"=", bytes([sp]))
    emit("kvread", tx(d), sp)

# --- kvw ---
for _ in range(K):
    v = valuestr() if ri(0, 3) else ch([b"a\nb", b"a\rb", b"a\"b", b"\"", b"\n", b"\r\n", b"", b"x\x00y"])
    k = ch(KEYS + [b"a\x00b", b"k\n", b"k=", b"k\"x"]) if ri(0, 2) else utf8_text(ri(0, 8))
    emit("kvw", tx(k), tx(v))

# --- glob ---
def globtok():
    ty = ch("simbvSxCgdlueAAA")
    key = ch(KEYS[:6] + [b"Zz"])
    if ty == 's': return "s:%s:%s" % (tx(key), tx(valuestr() if ri(0, 3) else ch([b"1", b"0", b"65535", b"256", b"-1", b"300", b"4294967296", b"3.5", b"true", b"\xff"])))
    if ty == 'i': return "i:%s:%d" % (tx(key), ri(-1000, 1000))
    if ty == 'b': return "b:%s:%d" % (tx(key), ri(0, 1))
    if ty == 'd': return "d:%s:%s" % (tx(key), h(random.uniform(-100, 100)))
    if ty == 'l': return "l:%s:%d" % (tx(key), ch([ri(-10**12, 10**12), -1, 0, 2**63 - 1, -2**63, 2**31, -2**31 - 1, 65536, 300, 255, 32768, -32769]))
    if ty == 'u': return "u:%s:%d" % (tx(key), ch([ri(0, 2**32 - 1), 0, 65535, 65536, 255, 256, 2**31, 2**32 - 1]))
    if ty == 'e': return "e:%s:%d" % (tx(key), ri(-5, 300))
    if ty == 'A': return "A:%s:%d" % (tx(key), ri(1, 40))
    if ty in "mvS": return "%s:%d" % (ty, ri(0, 1))
    if ty == 'C': return "C:-" if ri(0, 5) == 0 else "S:0"
    return "%s:%s" % (ty, tx(key))
for _ in range(K):
    emit("glob", *[globtok() for _ in range(ri(1, 8))])

def g2tok():
    key = tx(ch(KEYS[:6] + [b"Zz"]))
    ty = ch(["gi","gs","gb","gu","g16","g8","gd","gk","ge","sl","su","se","si","sd","ss","gi","gk","gu"])
    if ty == "gk": return "gk:%s:%d" % (key, ch([1, 2, 3, 5, 10, 40]))
    if ty in ("sl", "se", "si"): return "%s:%s:%d" % (ty, key, ch([0, 1, -1, 255, 256, 65535, 65536, 32767, -32768, 2147483647, -2147483648, ri(-1000, 1000)]))
    if ty == "su": return "su:%s:%d" % (key, ch([0, 1, 255, 256, 65535, 65536, 4294967295, ri(0, 100000)]))
    if ty == "sd": return "sd:%s:%s" % (key, h(ch([0.0, -1.5, 1e10, random.uniform(-100, 100)])))
    if ty == "ss": return "ss:%s:%s" % (key, tx(ch([b"1", b"0", b"12", b"-5", b"300", b"70000", b"abc", b"1.5", b"4294967295", b"99999999999", b"", b" 7", b"0x10", b"true"])))
    return "%s:%s" % (ty, key)
for _ in range(K):
    emit("glob2", *[g2tok() for _ in range(ri(1, 10))])

# --- lpath ---
PRIM = [b"/pd", b"/data/x", b"/pd/", b"/a/b/c", b"/pd2", b"/pd/sub", b"rel", b"/x y/z"]
def lp():
    k = ri(0, 9)
    if k == 0: return "lpath setp " + tx(ch(PRIM))
    if k == 1 and ri(0, 2) == 0: return "lpath sets " + tx(ch(PRIM))
    if k == 1: return "lpath deinit -"
    a = ch(PATHS + [b"/pd/x", b"/data/x/f.txt", b"/pd/sub/g", b"/a/b/c/d", b"/a/b/cd", b"%LOCAL_PATH%\\k\\l", b"/pd2/q", b"rel/f", b"/x y/z/w", b""])
    if ri(0, 5) == 0: a = mutate(a)
    op = ch(["expand", "contract", "local", "relative", "base", "expand", "contract"])
    if op == "plus": return "lpath plus %s %s" % (tx(a), tx(pathstr()))
    return "lpath %s %s" % (op, tx(a))
for _ in range(K):
    emit(lp())
for _ in range(K // 5 + 1):
    emit("lpath plus %s %s" % (tx(ch(PATHS)), tx(ch(PATHS + [b"", b".txt"]))))

# --- UTF-8 ---
def u8any():
    k = ri(0, 5)
    if k == 0: return utf8_text(ri(0, 10))
    if k == 1: return junk(ri(0, 6)).replace(b"\x00", b"a")
    if k == 2: return mutate(utf8_text(ri(1, 6)))
    if k == 3: return ch([b"\xc0\x80", b"\xe0\x80\x80", b"\xed\xa0\x80", b"\xf4\x90\x80\x80", b"\xf8\x88\x80\x80\x80", b"\xfc\x84\x80\x80\x80\x80", b"\xef\xbb\xbf", b"\xc2", b"\xe2\x82", b"\x80", b"\xbf", b"\xfe", b"\xff", b"\xc3\x28", b"\xe2\x28\xa1", b"\xf0\x28\x8c\xbc", b"a\xc3", b"\xc3\xa4\xe2"])
    if k == 4: return bytes([ri(0, 255)]) + utf8_text(ri(0, 2))
    return utf8_text(ri(0, 3))
for _ in range(K): emit("u8valid", tx(u8any()))
for b in range(256): emit("u8seq", "%02x" % b + ch(["", "80", "8080", "808080", "80808080", "8080808080", "41", "c0", "00"]))
for _ in range(K - 200): emit("u8seq", tx(u8any()))
for _ in range(K): emit("u8len", tx(utf8_text(ri(0, 12))))
for _ in range(K):
    s = utf8_text(ri(1, 8)); s = s[:ri(0, len(s))]; emit("u8crop", tx(s))
for s in ["", "a", "\u00e4", "\u20ac", "\U0001f600", "a\u00e4", "\u00e4\u20ac", "\U0001f600\U0001f600"]:
    b = s.encode()
    for cut in range(len(b) + 1): emit("u8crop", tx(b[:cut]))
for _ in range(K):
    s = utf8_text(ri(0, 12)); emit("u8trunc", tx(s), ri(0, 14), ri(0, 40))
for _ in range(K):
    s = utf8_text(ri(0, 12)); emit("u8copy", tx(s), ri(1, 45), ri(0, 14))
for _ in range(K):
    s = ch([utf8_text(ri(0, 3)), b"\xf8\x88\x80\x80\x80" + utf8_text(ri(0, 1)), b"\xfc\x84\x80\x80\x80\x80" + utf8_text(ri(0, 1)), b"\xf8\xbf\xbf\xbf\xbf", b"\xfd\xbf\xbf\xbf\xbf\xbf", b"\xf0\x90\x80\x80", b"\xf7\xbf\xbf\xbf"]); emit("u8next", tx(s))
for _ in range(K):
    s = ch([bytes(ch(b"abc\xe4\xf6\xff ") for _ in range(ri(0, 10))), junk(ri(0, 8)).replace(b"\x00", b"b"), utf8_text(ri(0, 6))])
    emit("l1u8", tx(s), ri(0, 24))
for b in range(256): emit("l1c", b)
for _ in range(K): emit("uni", ch([ri(0, 0x7f), ri(0x80, 0x7ff), ri(0x800, 0xffff), ri(0x10000, 0x10ffff), ri(0x110000, 0xffffffff), ri(0x200000, 0x3ffffff), ri(0x4000000, 0x7fffffff), 0x1fffff, 0x200000, 0x3ffffff, 0x4000000, 0x7fffffff, ri(0, 0xffffffff), 0x7ff, 0x800, 0xffff, 0x10000, 0x80000000]))
for _ in range(K):
    s = utf8_text(ri(0, 12)); emit("ctrunc", tx(s), ri(1, 45))
for _ in range(K):
    s = utf8_text(ri(0, 12)); emit("ctruncn", tx(s), ri(1, 45), ri(0, 14))

for u in (0x1fffff, 0x200000, 0x3ffffff, 0x4000000, 0x7fffffff, 0x10ffff, 0x110000): emit("uni", u)
for b in (b"\xe2\x82", b"a\xe2\x82", b"\xc3", b"ab\xf0\x9f\x98", b"\xf0\x9f", b"\xe2\x82\xac\xe2", b"\xf8\x88\x80\x80", b"\xfc\x84\x80\x80\x80"):
    for mx in (1, 2, 3, 5, 9):
        emit("u8crop", tx(b))
# --- Zahlenparser ---
for kind, gen in (("d", fltstr), ("i", numstr), ("u", numstr), ("L", numstr), ("U", numstr)):
    for _ in range(K):
        base = 0 if kind == "d" else ch([0, 0, 10, 10, 16, 8, 2, 36, 7])
        emit("num", kind, base, tx(gen()))
    if kind == "d":
        for t in ("0x1" + "f" * 30, "0x" + "1" * 40 + "p3", "0x" + "1" * 35 + ".8p0", "0x.0000000000000000000000000000000000001p0", "0x0p5", "0x0.0p-5", "0x0000p1", "0x1" + "0" * 29 + "1p-1", "0x1" + "0" * 40 + "1", "0x" + "f" * 29 + "0" * 10 + "1.5p1", "0X1P+4", "0x1p9999999", "0x1p-9999999", "-0x0", "0x.p1", "0x1.p1"):
            emit("num", kind, 0, tx(t.encode()))
    if kind != "d":
        for base in (0, 10, 16, 8, 2):
            for t in BOUNDS_I[:20]:
                emit("num", kind, base, tx(t.encode()))

# --- StringAPI ---
def sstr():
    k = ri(0, 4)
    if k == 0: return bytes(ch(b"abAB/\\.=x ") for _ in range(ri(0, 8)))
    if k == 1: return utf8_text(ri(0, 6))
    if k == 2: return mutate(bytes(ch(b"abAB/.") for _ in range(ri(0, 8))))
    if k == 3: return ch([b"", b"a", b"abc", b"ABC", b"a/b/c", b"a\\b", b"hello world", b"Hello"])
    return bytes(ch(b"abcAB \xe4\xc4\x00") for _ in range(ri(0, 8)))
for op in ["len", "empty", "find", "findc", "findcn", "findl", "findln", "findany", "cmp", "cmpn", "eq", "eqn", "eqi", "eqin", "eqiv", "collate", "starts", "after", "startsi", "dup", "cpy", "cpyp"]:
    for _ in range(K):
        a = sstr()
        b = sstr()
        if ri(0, 2) == 0 and a: b = a[:ri(0, len(a))] + (b if ri(0, 1) else b"")
        if ri(0, 6) == 0: b = a.swapcase() if hasattr(a, "swapcase") else a
        emit("sapi", op, tx(a), tx(b), ri(0, 12))


# --- Abdeckungs-Ergaenzungen (Auftrag covc) ---
# Hex-Gleitkommazahlen: Nullmantisse, sehr viele Stellen (Sticky), extreme Exponenten
HEXF = ["0x0", "-0x0", "0x0p5", "0x.0", "0x0.0p-5", "0x00000p1", "0x0.", "0X0P-3000", "0x0p+9999999999",
        "0x1p-3000", "0x1p-2100", "-0x1p-2500", "0x1p3000", "0x1p2100", "0x1p-1075", "0x1p-99999999999", "0x1p99999999999", "0x.1p-1070",
        "0x1234567890123456789012345678901234", "0x.1234567890123456789012345678901234", "0x12345678901234567890123456789.01234567890123456789",
        "0x10000000000000000000000000000001", "0x100000000000000000000000000000001", "0x1000000000000000000000000000000000001p-4",
        "0x0000000000000000000000000000000000000000000000001", "0x1.00000000000000000000000000000000000000000000001p0",
        "0x1.000000000000000000000000000000000000000000000000p0", "0x1fffffffffffffffffffffffffffffffffffff", "0x.fffffffffffffffffffffffffffffffffffff",
        "0x1000000000000000000000000000000000000000000p-200", "0x1000000000000000000000000000000000000000000p-4000", "0x1000000000000000000000000000000000000000000p4000",
        "0x.00000000000000000000000000000000000000000000000001p0", "0x.000000000000000000000000000000000000000000000000001p1100"]
for t in HEXF:
    for sg in ("", "-", "+"):
        for suf in ("", " ", "x", "p1"):
            emit("num", "d", 0, tx((sg + t + suf).encode()))
for _ in range(K):
    nd = ri(20, 50); digs = "".join(ch("0123456789abcdef") for _ in range(nd))
    if ri(0, 1): digs = "0" * ri(0, 10) + digs
    pos = ri(0, len(digs)); t = "0x" + digs[:pos] + ch(["", "."]) + digs[pos:] if ri(0, 1) else "0x" + digs
    if ri(0, 1): t += ch(["p0", "p-4", "p+4", "p-1100", "p1100", "p-3000", "p3000", "p99999999999", "p-99999999999", "P5"])
    emit("num", "d", 0, tx(ch(["", "-", "+"]).encode() + t.encode()))

# Gueltiges UTF-8 mit abgeschnittener letzter Sequenz fuer die string_view-Fassung (Release: ohne assert)
for s in ["", "a", "\u00e4", "\u20ac", "\U0001f600", "a\u00e4\u20ac"]:
    b = s.encode()
    for cut in range(len(b) + 1):
        for mc in (0, 1, 2, 3, 10):
            emit("u8truncv", tx(b[:cut]), mc)
for _ in range(K):
    s = utf8_text(ri(1, 8)); s = s[:ri(0, len(s))]; emit("u8truncv", tx(s), ri(0, 12))

# BufferedReader direkt (Zeilennummern), Zeilen nahe Puffergroessen, ohne Zeilenende am Ende
for n in (1, 16383, 16384, 16385, 32767, 32768, 32769, 65535, 65536, 100000, 262144, 524287, 524288, 524289):
    emit("brd", tx(b"x" * n))
    emit("brd", tx(b"x" * n + b"\n" + b"y"))
    emit("brd", tx(b"a\n" + b"x" * n))
    emit("brd", tx(b"x" * n + b"\n"))
for _ in range(K // 4):
    emit("brd", tx(filedata()))
for d in [b"", b"\n", b"a", b"a\nb", b"\r\n\r\n", b"a\x00b\nc"]:
    emit("brd", tx(d))

# Map::empty nach dem Laden
for _ in range(K // 4): emit("lempty", tx(filedata()))
for d in [b"", b"\n", b"a=b\n", b"# x\n", b"Vega1=1\n", b"\n\n", b"=\n"]:
    emit("lempty", tx(d))

# SaveFile: tmp-Datei nicht anlegbar (Verzeichnis), Ziel ist Verzeichnis
for mode in (0, 1, 2, 3):
    for _ in range(max(10, K // 40)):
        emit("savex", mode, tx(ch(KEYS)), tx(valuestr()))
    emit("savex", mode, tx(b"k"), tx(b"v"))

# LoadFile: Datei fehlt / ist ein Verzeichnis
for mode in (0, 1):
    for _ in range(3): emit("loadx", mode)

# Reihenfolge mischen, damit globale Zustaende (Datenpfad) nicht nur am Ende gesetzt werden: nur die lpath-Zeilen
# behalten ihre relative Reihenfolge; die Ausgabe ist deterministisch (SEED)
random.shuffle(out)
sys.stdout.write("\n".join(out) + "\nlpath deinit0\n")
