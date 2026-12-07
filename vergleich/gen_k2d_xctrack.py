#!/usr/bin/env python3
# Testeingaben fuer drv_k2d_xctrack (XCTrack-JSON, .xctsk). Aufruf: gen_k2d_xctrack.py [anzahl]
import sys, json
from k2d_gen import *
from k2d_gegen import gegen
N = int(sys.argv[1]) if len(sys.argv) > 1 else 2000
def enc(v):
    v = (v << 1) ^ (v >> 63) if v >= 0 else ~(v << 1)
    out = bytearray()
    while v >= 0x20:
        out.append(((v & 0x1f) | 0x20) + 63); v >>= 5
    out.append(v + 63)
    return bytes(out)
def zstr(lon=None, lat=None, alt=None, rad=None, tail=b""):
    lon = ri(-18000000, 18000000) if lon is None else lon
    lat = ri(-9000000, 9000000) if lat is None else lat
    alt = ri(-1000, 9000) if alt is None else alt
    rad = ri(1, 500000) if rad is None else rad
    return enc(lon) + enc(lat) + enc(alt) + enc(rad) + tail
def zbad():
    k = ch([0, 1, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 1, 0, 13, 14, 13, 14])
    if k == 13: return enc(ri(-18000000, 18000000)) + enc(ri(-9000000, 9000000)) + ch([b"", b"", enc(ri(-1000, 9000))[:1]])
    if k == 14: return enc(ri(-18000000, 18000000)) + enc(ri(-9000000, 9000000)) + enc(ri(-1000, 9000)) + ch([b"", enc(ri(1, 500000))[:1] if False else b"\xff"[:0], b"~"])
    if k == 0: return zstr(alt=-1001)
    if k == 1: return zstr(alt=9001)
    if k == 2: return zstr(alt=ch([-1000, 9000]))
    if k == 3: return zstr(rad=0)
    if k == 4: return zstr(rad=500001)
    if k == 5: return zstr(rad=500000)
    if k == 6: return zstr(rad=-5)
    if k == 7: return zstr(tail=b"?")
    if k == 8: return zstr()[:ri(0, 8)]
    if k == 9: return zstr(lon=ch([18000001, -18000001, 18000000, 2**33]), lat=ch([9000001, -9000001, 9000000]))
    if k == 10: return b""
    return zstr()
def name():
    k = ri(0, 8)
    if k == 0: return ""
    if k == 1: return ch(["A\\u00fcB", "A\\u0000B", "\\u0000", "N\\u0000"])
    if k == 2: return ch(["\\u0041", "\\n\\t\\\\\\\"\\/", "\\ud83d\\ude00", "\\u00e4\\u00f6"])
    return "".join(ch("ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789 -_äöü".replace("ä","a").replace("ö","o").replace("ü","u")) for _ in range(ri(1, 15)))
def jstr(b):
    # Bytes der z-Zeichenkette (Polyline: 63..126, enthaelt '\\' = 92 und '"' nur wenn 34 -> nie): JSON-Escape fuer Backslash
    s = bytes(b)
    return b'"' + s.replace(b"\\", b"\\\\").replace(b'"', b'\\"') + b'"'
def turn(z=None, n=None):
    z = z if z is not None else (zstr() if rr() < 0.65 else zbad())
    n = n if n is not None else name()
    parts = []
    parts.append(b'"z":' + jstr(z))
    parts.append(b'"n":"' + n.encode() + b'"')
    if rr() < 0.4: parts.append(b'"d":"' + ch([b"desc", b"", b"\\u00e4"]) + b'"')
    if rr() < 0.3: parts.append(b'"t":' + ch([b"1", b"null", b"2", b"1.5e0"]))
    if rr() < 0.2: parts.append(b'"o":{"x":[1,2,{"y":null}],"a":1e-5}')
    if rr() < 0.15: del parts[ri(0, 1)]
    if rr() < 0.12: parts = [p if not p.startswith(ch([b'"z"', b'"n"'])) else p.split(b':')[0] + b':' + ch([b'1', b'null', b'[]', b'{}', b'true']) for p in parts]
    if rr() < 0.2: rng = list(range(len(parts))); random.shuffle(parts)
    return b"{" + b",".join(parts) + b"}"
def hdr():
    p = []
    tt = ch([b'"CLASSIC"', b'"CLASSIC"', b'"CLASSIC"', b'"classic"', b'"AAT"', b'1', b'null', b'""'])
    ve = ch([b"2", b"2", b"2", b"2.0", b"1", b"3", b'"2"', b"null", b"2e0", b"-0", b"0", b"4294967298"])
    p.append(b'"taskType":' + tt); p.append(b'"version":' + ve)
    if rr() < 0.5: p.append(b'"e":' + ch([b"0", b"0", b"1", b"-0", b"0.0", b'"0"', b"null", b"2e0"]))
    if rr() < 0.3: p.append(b'"s":{"g":[],"d":1,"t":1}')
    if rr() < 0.3: p.append(b'"g":{"d":1,"t":0}')
    return p
def frag():
    # JSON-Rohfamilie: gueltige und kaputte Fragmente fuer den JSON-Leser (Literale, Zahlen, Escapes, UTF-8, Tiefe)
    k = ch([11, 11, 4, 4, 4, 5, 5, 6, 6, 12, 12, 0, 1, 1, 1, 2, 2, 2, 2, 2, 3, 3, 4, 5, 6, 7, 8, 9, 10])
    if k == 12: return ch([b'{"\\x":1}', b'{"a', b'{"\\ud800":1}', b'{"\xff":1}', b'{"a\\u12', b'{"a\\', b'{"a":1', b'{"a":[1', b'[1', b'[1,2', b'{"a":"\\u12', b'"\\u12', b'"\\', b'{"a":{"b":1}', b'[[1]'])
    if k == 11: return ch([b'"\\f"', b'"a\\fb"', b'"\\udc00"', b'"\\udfffx"', b'"\\ud7ff"', b'"\\ue000"'])
    if k == 0: return ch([b"nul", b"nulx", b"tru", b"trux", b"fals", b"falsy", b"true", b"false", b"null", b"n", b"t", b"f", b"x", b"+1", b".5"])
    if k == 1: return ch([b"-", b"-x", b"0", b"-0", b"01", b"1.", b"1.x", b"1.5", b"1e", b"1e+", b"1e-", b"1E5", b"1e+5", b"1e-5", b"1ex",
                          b"9223372036854775807", b"9223372036854775808", b"-9223372036854775808", b"-9223372036854775809",
                          b"18446744073709551615", b"18446744073709551616", b"99999999999999999999999", b"-99999999999999999999999", b"123456789012345678901234567890"])
    if k == 2: return b'"' + ch([b"\\b", b"\\f", b"\\r", b"\\n", b"\\t", b"\\/", b"\\\\", b'\\"', b"\\b\\f\\n\\r\\t\\/\\\\\\\"", b"\\x", b"\\", b"\\u", b"\\u12", b"\\u12g4", b"\\u00e9", b"\\uABCD", b"\\uabcd", b"\\uAbCd", b"\\uGGGG",
                                  b"\\ud800", b"\\udc00", b"\\ud800x", b"\\ud800\\", b"\\ud800\\x", b"\\ud800\\u12", b"\\ud800\\u12g4", b"\\u12", b"\\", b"\\ud800\\n", b"\\ud800\\u0041", b"\\ud800\\udc00", b"\\udbff\\udfff", b"\\ud800\\ud800",
                                  b"\\u0000", b"abc", b"\x01", b"\x1f", b"\x7f"]) + ch([b'"', b"", b'"'])
    if k == 3:
        c = ch([b"\xc2\xa9", b"\xc1\xa9", b"\xc2", b"\xc2x", b"\xdf\xbf", b"\xe0\xa0\x80", b"\xe0\x80\x80", b"\xe2\x82\xac", b"\xed\xa0\x80", b"\xef\xbf\xbf", b"\xe2\x82",
                b"\xf0\x90\x80\x80", b"\xf0\x80\x80\x80", b"\xf4\x8f\xbf\xbf", b"\xf4\x90\x80\x80", b"\xf5\x80\x80\x80", b"\xf0\x90\x80", b"\x80", b"\xbf", b"\xc0\x80", b"\xff", b"\xfe", b"\xf8"])
        return b'"a' + c + ch([b'"', b'"', b""])
    if k == 4:
        n = ch([1, 2, 30, 31, 32, 33, 34, 40])
        return ch([b"[", b'{"a":']) * n + b"1" + ch([b"]", b"}"]) * n if rr() < 0.7 else b"[" * n + b"]" * ri(0, n)
    if k == 5: return ch([b"[", b"[1", b"[1,", b"[1,]", b"[,1]", b"[1 2]", b"[1;", b"[]", b"[ ]", b"[1,2]", b"[[],[]]", b"[1,[2,[3]]]", b"[1\x00]", b"[1]]"])
    if k == 6: return ch([b"{", b'{"a"', b'{"a":', b'{"a":1', b'{"a":1,', b'{"a":1,}', b'{,}', b'{1:1}', b'{"a" 1}', b'{"a":1 "b":2}', b'{}', b'{ }', b'{"a":1,"a":2}', b'{"a":{"b":[]}}', b'{"a":1;', b'{"a"x1}'])
    if k == 7: return ch([b"//x", b"/*x*/1", b"'a'", b"NaN", b"Infinity", b"-Infinity", b"\xef\xbb\xbf1", b"\x00", b""])
    if k == 8: return b" \t\r\n" * ri(0, 2) + ch([b"1", b"[1]", b'"s"', b"null"]) + b" \t\r\n" * ri(0, 2)
    if k == 9: return b"[" + b",".join(frag1() for _ in range(ri(1, 4))) + b"]"
    return frag1()
def frag1():
    return ch([b"0", b"-1", b"1.5", b"1e2", b"true", b"false", b"null", b'"s"', b'"\\u00e9"', b"[]", b"{}", b"[1]", b'{"k":1}', b"18446744073709551615", b"-9223372036854775808", b"1e400"])
def rawdoc():
    f = frag()
    k = ch([0, 0, 0, 1, 2, 3, 4, 5])
    if k == 5: return b'{"taskType":"CLASSIC","version":2,"t":' + f + b"}"
    if k == 0: return f   # Fragment als ganzes Dokument
    if k == 1: return f + ch([b"", b" ", b"x", b"1", b"{}", b"\n"])
    if k == 2: return b'{"taskType":"CLASSIC","version":2,"t":[],"x":' + f + b"}"
    if k == 3: return b'{"x":' + f + b',"taskType":"CLASSIC","version":2,"t":[' + turn(zstr(), "T0") + b"]}"
    return b'{"taskType":"CLASSIC","version":2,"t":[' + turn(zstr(), "T0") + b'],"o":[' + f + b"]}"
PFZ = [0]
PFD = [b'"' + e + b'"' for e in [b"\\b", b"\\f", b"\\r", b"\\n", b"\\t", b"\\/", b"\\\\", b'\\"', b"\\u00e9", b"\\ud800\\udc00", b"\\ud800\\u0041", b"\\ud800\\ud800", b"\\udc00", b"\\ud800x", b"\\ud800\\x", b"\xc3\xa9", b"\xc3", b"\xff", b"\xe2\x82\xac", b"\xf0\x9f\x98\x80", b"\xe2\x82", b"\xed\xa0\x80"]] + [
    b"-9223372036854775809", b"-9223372036854775808", b"-18446744073709551616", b"-18446744073709551617", b"18446744073709551616", b"18446744073709551615", b"9223372036854775808", b"123456789012345678901234567890", b"-0", b"1e5", b"1.5", b"1.", b"1e", b"1e+", b"-", b"01", b"nul", b"tru", b"fals", b"[1", b'{"a":1', b'{"a"', b'{"a":', b'[1,', b'{"a":1,', b'"\\', b'"\\u', b'"\\u1', b'"\\ud800\\u12', b'"\\ud800\\u12g4"', b'"\\ud800\\', b'{"\\x":1}', b'{"a', b"[" * 33 + b"]" * 33, b'{"a":' * 33 + b"1" + b"}" * 33, b"[" * 32 + b"]" * 32, b"x", b"", b"1 x"]
for _z in [dict(alt=-1001), dict(alt=-1000), dict(alt=9000), dict(alt=9001), dict(alt=-999), dict(alt=8999), dict(rad=0), dict(rad=1), dict(rad=500000), dict(rad=500001), dict(rad=499999), dict(rad=-1), dict(alt=0), dict(alt=4294967296 - 1000), dict(rad=4294967297), dict(alt=4294967296 + 5)]:
    for _k in range(4):
        _t = [turn(zstr(), "T0"), turn(zstr(**_z), "T1"), turn(zstr(), "T2")]
        if _k % 2: _t = [turn(zstr(**_z), "T0")] + _t[2:]
        PFD.append(b'{"taskType":"CLASSIC","version":2,"t":[' + b",".join(_t) + b"]}")
def doc():
    if PFZ[0] < len(PFD):
        PFZ[0] += 1
        return PFD[PFZ[0] - 1]
    k = ri(0, 41)
    if k >= 40: return ch([b'"\\', b'"\\u', b'"\\u1', b'"\\ud800\\u12', b'"\\ud800\\u0041"', b'"\\ud800\\ud800"', b'"\\ud800\\u12g4"', b'"\\udc00"', b'"\\ud800\\n"', b'["\\u12', b'{"a":"\\'])
    if k >= 32: return rawdoc()
    if k >= 26:   # Grenzfamilie: gueltiger Kopf und Namen, genau ein Wegpunkt mit Grenzwert (Hoehe, Radius, Lage)
        n = ri(1, 5); bad = ri(0, n - 1)
        g = ch([dict(alt=-1001), dict(alt=9001), dict(alt=-1000), dict(alt=9000), dict(alt=-1002), dict(alt=9002),
                dict(rad=0), dict(rad=1), dict(rad=500000), dict(rad=500001), dict(rad=-1),
                dict(lat=9000000), dict(lat=9000001), dict(lat=-9000000), dict(lat=-9000001),
                dict(lon=18000000), dict(lon=18000001), dict(lon=-18000000), dict(lon=-18000001)])
        ts = [turn(zstr(**g) if i == bad else zstr(), "T%d" % i) for i in range(n)]
        return b'{"taskType":"CLASSIC","version":2,"t":[' + b",".join(ts) + b"]}"
    n = ch([0, 1, 1, 2, 2, 3, 4, 5, 8, 12])
    h = hdr()
    if k < 20:   # gueltiger Kopf
        h = [b'"taskType":"CLASSIC"', b'"version":2'] + ([b'"e":' + ch([b"0", b"0", b"0", b'"0"', b"null", b"1"])] if rr() < 0.4 else [])
        if rr() < 0.3: h.append(b'"s":{"g":[],"d":1,"t":1}')
    t = b"[" + b",".join(turn(zstr() if k < 16 else (zbad() if k < 20 else None)) for _ in range(n)) + b"]"
    parts = h + ([b'"t":' + t] if rr() < 0.95 else [])
    if k == 20: parts = [b'"t":' + t]
    if k == 21: parts = [p for p in parts if not p.startswith(b'"version"')] + [b'"t":' + t]
    if k == 22: parts.append(b'"t":' + t)   # Duplikat-Schluessel
    random.shuffle(parts) if rr() < 0.3 else None
    d = b"{" + b",".join(parts) + b"}"
    sp = ch([b"", b" ", b"\n", b"\r\n", b"\t"])
    if sp: d = d.replace(b",", b"," + sp).replace(b":", b":" + sp)
    if k == 23: d = ch([b"", b"   ", b"[]", b"null", b"1", b'"x"', b"{", b"{}", d[: ri(0, len(d))], d + b" x", d + b"{}", b"\xef\xbb\xbf" + d])
    return d
def lines():
    d = doc()
    ext = ch([".xctsk", ".XCTSK", ".xcTsk"])
    r = [get(ext, d), lst(ext, d)]
    return r
for _l in gegen("xctrack"): print(_l)   # dauerhafte Gegeneingaben des Widerlegers (zusaetzlich zu N)
run(lines, N)
