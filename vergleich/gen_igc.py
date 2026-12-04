#!/usr/bin/env python3
# Erzeugt Testeingaben (Zufall + Grenzfaelle + kaputte Zeilen) fuer drv_igc. Aufruf: gen_igc.py [anzahl] > eingaben.txt
# Textargumente = Hex der Bytes ("-" = leer), Doubles = Hex der Bits.
import random, struct, sys
import os
random.seed(int(os.environ.get("SEED", "7")))
N = int(sys.argv[1]) if len(sys.argv) > 1 else 2000
h = lambda x: struct.pack('>d', x).hex()
def tx(b):
    if isinstance(b, str):
        b = b.encode('utf-8')
    return b.hex() if b else "-"
ri = random.randint
r = random.uniform
ch = random.choice

ALNUM = "ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789"
WEIRD = b" 0123456789+-:.,ABNSEWVa\x00\x01\x7f\x80\xff\r\n$*!\\^~"

def mutate(s: bytes, keep_ascii=False) -> bytes:
    s = bytearray(s)
    for _ in range(ri(0, 3)):
        k = ri(0, 5)
        if k == 0 and s:
            del s[ri(0, len(s) - 1)]
        elif k == 1:
            s.insert(ri(0, len(s)), ch(WEIRD))
        elif k == 2 and s:
            s[ri(0, len(s) - 1)] = ch(WEIRD)
        elif k == 3 and s:
            s = s[:ri(0, len(s))]
        elif k == 4:
            s += bytes(ch(WEIRD) for _ in range(ri(1, 3)))
        elif k == 5 and s:
            i = ri(0, len(s) - 1); s[i] = ord(ch("0123456789"))
    return bytes(s)

def d(n, w):
    return str(n).zfill(w)

def hdr_line():
    k = ri(0, 4)
    man = "".join(ch(ALNUM) for _ in range(3))
    if k == 0:
        return "A" + man + "".join(ch(ALNUM) for _ in range(3))
    if k == 1:
        return "A" + man + d(ri(0, 99999), 5) + ch(["", "FLIGHT:", "FLIGHT:", " FLIGHT:"]) + (str(ri(0, 99)) if ri(0,1) else "")
    if k == 2:
        return "A" + man + "".join(ch(ALNUM) for _ in range(3)) + "FLIGHT:" + str(ri(0, 4294967295))
    if k == 3:
        return "A" + man + ch(["  12345", "+1234", "-1234", " 1234", "123456", "99999", "00000"]) + ch(["", ":7", "x:18446744073709551616"])
    return "A" + man

def date_line():
    k = ri(0, 3)
    v = ri(0, 999999)
    if k == 0:
        return "HFDTE" + d(ri(1, 31), 2) + d(ri(1, 12), 2) + d(ri(0, 99), 2)
    if k == 1:
        return "HFDTEDATE:" + d(ri(1, 31), 2) + d(ri(1, 12), 2) + d(ri(0, 99), 2) + ch(["", ",01", "x"])
    if k == 2:
        return "HFDTE" + ch(["", "DATE", "DATE:", ":"]) + d(v, ri(4, 8))
    return "HFDTE" + ch(["", "DATE:", ":"]) + ch([" ", "+", "-", ""]) + d(v, 6)

def loc_str():
    k = ri(0, 4)
    la = ri(0, 91); lam = ri(0, 60005); lo = ri(0, 181); lom = ri(0, 60005)
    if k <= 2:
        la = ri(0, 89); lam = ri(0, 59999); lo = ri(0, 179); lom = ri(0, 59999)
    return d(la, 2) + d(lam, 5) + ch("NSNSXn") + d(lo, 3) + d(lom, 5) + ch("EWEWXe") + ch(["", "A", "A00123", "x"])

def time_str():
    return d(ri(0, 25), 2) + d(ri(0, 61), 2) + d(ri(0, 61), 2) + ch(["", "x", "0"])

EXT_CODES = ["ENL", "RPM", "HDM", "HDT", "TRM", "TRT", "GSP", "IAS", "TAS", "SIU", "FXA", "VAT", "OAT", "A1B", "xyz"]

def ext_groups(n):
    groups = []
    pos = ri(36, 40)
    for _ in range(n):
        ln = ri(1, 4)
        groups.append((pos, pos + ln - 1, ch(EXT_CODES)))
        pos += ln
    return groups

def ext_line(groups=None, bad=False):
    if groups is None:
        groups = ext_groups(ri(0, 6))
    s = "I" + d(len(groups) if not bad else ri(0, 20), 2)
    for a, b, c in groups:
        s += d(a, 2) + d(b, 2) + c
    return s.encode()

def b_line(groups):
    s = "B" + d(ri(0, 24), 2) + d(ri(0, 59), 2) + d(ri(0, 59), 2)
    la = ri(0, 89); lam = ri(0, 59999); lo = ri(0, 179); lom = ri(0, 59999)
    s += d(la, 2) + d(lam, 5) + ch("NS") + d(lo, 3) + d(lom, 5) + ch("EW")
    s += ch("AAAV") + ch(["", "-"]) + d(ri(0, 9999), ri(4, 5)) + d(ri(0, 99999), 5)
    maxend = max([b for a, b, c in groups] + [35])
    body = [ch("0123456789") for _ in range(maxend - len(s) + ri(-3, 3))]
    s += "".join(body)
    return s.encode()

def ext_fix_pair():
    groups = ext_groups(ri(0, 6))
    iline = ext_line(groups)
    bline = b_line(groups)
    if ri(0, 2) == 0:
        iline = mutate(iline)
    if ri(0, 2) == 0:
        bline = mutate(bline)
    # NUL in zu kurzer B-Zeile: C++ liest hinter dem Zeilenende (UB, Treiberartefakt) -> ausschliessen
    return iline.replace(b'\x00', b'0'), bline.replace(b'\x00', b'0')

def utf8name(maxlen):
    n = ri(0, maxlen)
    out = ""
    pool = ["A", "b", " ", "-", "ä", "ö", "ß", "€", "𝄞", "ü", "é"]
    while len(out.encode('utf-8')) < n:
        out += ch(pool)
    return out

def dec_header():
    s = "C" + d(ri(1, 31), 2) + d(ri(1, 12), 2) + d(ri(0, 99), 2) + d(ri(0, 23), 2) + d(ri(0, 59), 2) + d(ri(0, 59), 2)
    s += d(ri(1, 31), 2) + d(ri(1, 12), 2) + d(ri(0, 99), 2) + d(ri(0, 9999), 4) + d(ri(0, 99), 2)
    nm = utf8name(ri(0, 2) * 150)
    return (s + nm).encode('utf-8')

def dec_tp():
    s = "C" + loc_str()[:17]
    return (s + utf8name(ri(0, 2) * 150)).encode('utf-8')

def pl(): return ch(["", "J. Doe", "A B", "$*!x^~", "Müller"])

def rand_text(maxlen, allow_nonascii=True):
    n = ri(0, maxlen)
    pool = [chr(c) for c in range(32, 127)] + ["$", "*", "!", "\\", "^", "~"]
    s = "".join(ch(pool) for _ in range(n))
    b = s.encode()
    if allow_nonascii and ri(0, 3) == 0:
        b += bytes([ri(128, 255), ri(1, 31)]) if False else bytes([ri(128, 255)])
        b += s.encode()[:ri(0, 5)]
    return b

def lat_val():
    return ch([r(-89.99999, 89.99999), r(-89.99999, 89.99999), 0.0, -0.0, 89.99999999, -89.99999999, 12.99999999, -1e-9, 1e-9, 59.999991/60, r(-90, 90)])

def lon_val():
    return ch([r(-179.99999, 179.99999), r(-179.99999, 179.99999), 0.0, -0.0, 179.99999999, -179.99999999, 12.999999999, -1e-9, 1e-9, r(-180, 180)])

def nmea_fields():
    f = []
    f.append(str(ch([0, 1, 1, 1, 2, 2, 3, 4, 5, 6, 7, 8])))                 # fixq
    f.append(str(ri(0, 30))); f.append(str(ri(0, 1)))                       # sat used, avail
    f.append(h(ch([r(0, 20), r(0, 5), -1.0, 0.0, 99.9])))                  # hdop
    f.append(str(ch([1, 1, 1, 0])))                                         # loc avail
    f.append(h(lat_val())); f.append(h(lon_val()))
    f.append(str(ri(0, 1))); f.append(h(r(0, 359.99)))                      # track
    f.append(str(ri(0, 1))); f.append(h(r(0, 80)))                          # gs
    f.append(str(ri(0, 1))); f.append(h(r(0, 80))); f.append(h(r(0, 80)))   # airspeed: tas, ias
    f.append(str(ch([1, 1, 0]))); f.append(h(r(-500, 9000)))                # gps alt
    f.append(str(ri(0, 1))); f.append(h(r(-500, 9000)))                     # baro
    f.append(str(ri(0, 1))); f.append(h(ch([r(-2000, 12000), r(-30000, 150000)]))) # pressure alt
    f.append(str(ch([1, 1, 1, 0])))                                         # time avail
    f += [str(ch([2024, 1999, 2500, 0])), str(ri(1, 12)), str(ri(1, 28)), str(ri(0, 23)), str(ri(0, 59)), str(ri(0, 59))]
    f.append(str(ri(0, 1))); f.append(str(ch([ri(0, 999), ri(0, 70000)])))  # enl
    f.append(",".join(str(ch([ri(1, 99), ri(1, 99), 0, 100, 193, -5])) for _ in range(12)))
    return f

def fix_fields():
    t = [ri(0, 23), ri(0, 59), ri(0, 59)]
    return [str(x) for x in t] + [h(lat_val()), h(lon_val()), str(ri(0, 1)),
            str(ch([ri(-20000, 120000), ri(0, 3000), -9999, -10000, 99998, 99999, 100000])),
            str(ch([ri(-20000, 120000), ri(0, 3000), -9999, -10000, 99998, 99999, 100000])),
            str(ch([ri(0, 600), 0, -1, 99, 100])), str(ri(0, 99))]

def writer_line():
    ops = []
    if ri(0, 5) != 0:
        dt = [ch([2024, 2000, 1800, 2500, 0, 1799]), ri(1, 12), ri(1, 31), ri(0, 23), ri(0, 59), ri(0, 59)]
        if ri(0, 6) == 0: dt[1] = ch([0, 13])
        logger = "".join(ch(ALNUM) for _ in range(3))
        ops.append("hdr:" + ":".join(str(x) for x in dt) + ":" + ":".join(
            tx(rand_text(ch([20, 20, 260]))) for _ in range(3)) + ":" + tx(rand_text(10)) + ":" + tx(rand_text(10))
            + ":" + tx(logger) + ":" + tx(rand_text(ch([10, 300]))) + ":" + str(ri(0, 1)))
    if ri(0, 2) == 0:
        dt = [ch([2024, 2000, 1800, 2500, 0, 1799]), ri(1, 12), ri(1, 31), ri(0, 23), ri(0, 59), ri(0, 59)]
        ops.append("sdecl:" + ":".join(str(x) for x in dt) + ":" + str(ch([0, 1, 2, 3, 5, 12])))
        for _ in range(ri(0, 3)):
            ops.append("adecl:%s:%s:%s" % (h(lat_val()), h(lon_val()), tx(rand_text(ch([8, 30, 80])))))
        if ri(0, 1): ops.append("edecl")
    for _ in range(ri(0, 6)):
        k = ri(0, 8)
        if k == 0: ops.append("note:" + tx(rand_text(ch([10, 270]))))
        elif k == 1: ops.append("ptfix:" + ":".join(fix_fields()))
        elif k == 2: ops.append("evfix:" + ":".join(fix_fields()) + ":" + tx(rand_text(22, False)))
        elif k in (3, 4, 5): ops.append("pt:" + ":".join(nmea_fields()))
        elif k == 6: ops.append("ev:" + ":".join(nmea_fields()) + ":" + tx(rand_text(22, False)))
        elif k == 7: ops.append("empf:%d:%d:%d" % (ri(0, 23), ri(0, 59), ri(0, 59)))
        else: ops.append("fr:%d:%d:%d:%s" % (ri(0, 23), ri(0, 59), ri(0, 59), ",".join(str(ch([ri(1, 99), 0, 100, 193, -5])) for _ in range(12))))
    if ri(0, 1): ops.append("sign")
    if not ops: ops.append("edecl")
    return "writer " + " ".join(ops)

def grec_line():
    lines = []
    for _ in range(ri(1, 8)):
        k = ri(0, 8)
        if k == 0: s = b"HFFTYFRTYPE:XCSOAR,XCSOAR " + ch([b"6.5 ", b"7.0 6.5 x", b"Linux 7.44", b"6.5"]) + b" foo,bar"
        elif k == 1: s = b"LXCS" + rand_text(20)
        elif k == 2: s = b"G" + rand_text(20)
        elif k == 3: s = b"HOP" + rand_text(10)
        elif k == 4: s = b"B1101355206343N00006198WA0058700558"
        elif k == 5: s = b"LPLT" + rand_text(20)
        else: s = rand_text(40)
        if ri(0, 7) == 0: s = b""
        lines.append(tx(s))
    return "grec " + ",".join(lines)

def gfile_line():
    # Datei mit G-Zeilen: gueltig (nach Append), zu lang (>=129 Zeichen), CRLF, NUL, ohne Endzeilenumbruch, leere Zeilen
    parts = []
    for _ in range(ri(0, 6)):
        k = ri(0, 7)
        if k == 0: s = b"G" + rand_text(ch([5, 16, 40, 128, 129, 140]))
        elif k == 1: s = b"G" + bytes(ri(48, 70) for _ in range(ch([16, 64, 127, 128])))
        elif k == 2: s = b"G" + b"A" * 20 + b"\x00" + b"B" * 5
        elif k == 3: s = b""
        elif k == 4: s = b"HFDTE010203"
        else: s = rand_text(ri(1, 30))
        parts.append(s)
    nl = ch([b"\n", b"\r\n", b"\n"])
    data = nl.join(parts)
    if ri(0, 1): data += nl
    if not data: data = b"\n"
    return "gfilev " + tx(data)

def igcstr_line():
    s = bytes(ri(1, 255) for _ in range(ri(0, 40)))
    if ri(0, 1): s = rand_text(40)
    return "igcstr %s %d" % (tx(s), ch([1, 2, 5, 10, 40, 300]))

def gts_line():
    return "gts %d %d %d %d %d %d %d" % (ch([2024, 1800, 2500, 2099]), ri(1, 12), ri(1, 31), ri(0, 23), ri(0, 59), ri(0, 59), ch([0, 1, 2, 3, 5, 99, 100, 4294967295]))

def line():
    k = ri(0, 100)
    if k < 8:  return "header " + tx(hdr_line() if ri(0, 2) else mutate(hdr_line().encode()))
    if k < 16: return "date " + tx(date_line() if ri(0, 2) else mutate(date_line().encode()))
    if k < 26:
        g = None
        s = ext_line(None, bad=ri(0, 4) == 0)
        if ri(0, 2) == 0: s = mutate(s)
        return "ext %d %s" % (ri(0, 1), tx(s))
    if k < 34: return "loc " + tx(loc_str() if ri(0, 2) else mutate(loc_str().encode()))
    if k < 40: return "time " + tx(time_str() if ri(0, 2) else mutate(time_str().encode()))
    if k < 58:
        i, b = ext_fix_pair(); return "fix %s %s" % (tx(i), tx(b))
    if k < 64:
        if ri(0, 3) == 0:
            hb = bytearray(dec_header()); pos = ch([1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 23, 24])
            hb[pos] = ord(ch("xX- +"))
            return "dechdr " + tx(bytes(hb))
        return "dechdr " + tx(dec_header() if ri(0, 3) else mutate(dec_header()[:ri(0, 40)]))
    if k < 68: return "dectp " + tx(dec_tp() if ri(0, 3) else mutate(dec_tp()))
    if k < 71: return gts_line()
    if k < 74: return "gloc %s %s" % (h(lat_val()), h(lon_val()))
    if k < 77: return "gtp %s %s %s" % (h(lat_val()), h(lon_val()), tx(rand_text(ch([5, 30, 80]))))
    if k < 80: return igcstr_line()
    if k < 83: return grec_line()
    if k < 86: return gfile_line()
    return writer_line()

fixed = [
    "header " + tx("ACAM3OV"), "header " + tx("ALXN13103FLIGHT:1"), "header " + tx("A"), "header " + tx("AXCS"), "header -",
    "date " + tx("HFDTE141203"), "date " + tx("HFDTEDATE:141203,01"), "date " + tx("HFDTE000000"), "date " + tx("HFDTE311299"), "date " + tx("HFDTE320100"),
    "ext 0 " + tx("I023638FXA3940SIU"), "ext 1 " + tx("I02"), "ext 0 " + tx("I17" + "0910ENL" * 17), "ext 0 " + tx("I010708ENL"), "ext 0 -",
    "loc " + tx("5206343N00006198W"), "loc " + tx("0000000N00000000E"), "loc " + tx("8959999S17959999W"), "loc " + tx("9000000N00000000E"), "loc " + tx("5206343X00006198W"), "loc -",
    "time " + tx("235959"), "time " + tx("240000"), "time " + tx("000060"), "time " + tx("12"), "time -",
    "fix " + tx("I023638FXA3940SIU") + " " + tx("B1101355206343N00006198WA005870055800120"),
    "fix " + tx("I033638FXA3940SIU4143ENL") + " " + tx("B1101355206343N00006198WV00587005580012005"),
    "fix " + tx("I013638GSP") + " " + tx("B1101355206343N00006198WA0058700558001"),
    "gfilev " + tx(b"G" + b"A"*127 + b"\n"), "gfilev " + tx(b"G" + b"A"*128 + b"\n"), "gfilev " + tx(b"G" + b"A"*129 + b"\n"), "gfilev " + tx(b"G" + b"A"*64 + b"\nG" + b"B"*64 + b"\n"), "gfilev " + tx(b"G" + b"A"*64 + b"\nG" + b"B"*65 + b"\n"),
    "igcstr " + tx(b"ABC") + " 1", "igcstr " + tx(b"ABC") + " 2", "igcstr " + tx(b"A\x01B") + " 2", "dechdr " + tx("C15x124123456150124000101" + "Task Name"), "dechdr " + tx("C1501x4123456150124000101" + "Task Name"), "dechdr " + tx("C15x124123456150124000101" + "Task Name"), "dechdr " + tx("C1501x4123456150124000101" + "Task Name"), "dechdr " + tx("C150124123456150124000101" + "Task Name"), "dechdr " + tx("C1501241234561501240001"), "dechdr " + tx("C150124123456000000000199" ),
    "dectp " + tx("C5206343N00006198WStart"), "dectp " + tx("C5206343N0000619"), "dectp -",
    "gts 2024 1 5 3 4 5 4", "gts 2024 12 31 23 59 59 0", "gloc " + h(0.0) + " " + h(-0.0), "gloc " + h(-1e-9) + " " + h(-1e-9),
]

out = list(fixed)
while len(out) < N:
    out.append(line())
out = out[:max(N, len(fixed))]

# ---- Zusatz (covd): systematische Stellen-Mutation, IO-Fehlerpfade, Dateigrenzen ----
extra = []

def posfuzz(fmt, base, chars=(b"x", b" ", b"+", b"-", b"\x00"), cut=True, lo=0):
    # an jeder Stelle ein Zeichen ersetzen + an jeder Stelle abschneiden
    for i in range(lo, len(base)):
        for c in chars:
            b = bytearray(base); b[i:i + 1] = c
            extra.append(fmt % tx(bytes(b)))
        if cut:
            extra.append(fmt % tx(bytes(base[:i])))

BASE_HDR = b"ACAM3OV"
BASE_DATE = b"HFDTEDATE:141203,01"
BASE_LOC = b"5206343N00006198W"
BASE_TIME = b"235959"
BASE_B = b"B1101355206343N00006198WA005870055800120"
BASE_I = b"I033638FXA3940SIU4143ENL"
BASE_C = b"C150124123456150124000101Task Name"
BASE_TP = b"C5206343N00006198WStart"
posfuzz("header %s", b"ALXN13103FLIGHT:12")
posfuzz("date %s", b"HFDTE141203")
posfuzz("date %s", BASE_DATE)
posfuzz("loc %s", BASE_LOC)
posfuzz("time %s", BASE_TIME)
posfuzz("ext 0 %s", BASE_I)
posfuzz("ext 1 %s", b"I02")
posfuzz("fix " + tx(BASE_I) + " %s", BASE_B.replace(b"\x00", b"0"), chars=(b"x", b" ", b"+", b"-"))
posfuzz("fix " + tx(b"I063638FXA3940SIU4143ENL4446GSP4749IAS5052TAS") + " %s", BASE_B + b"123456789012345678901234567890", chars=(b"x", b" ", b"-"), cut=False)
posfuzz("dechdr %s", BASE_C)
posfuzz("dectp %s", BASE_TP)
# num_turnpoints: Eof-Zweig (Zeile genau 25 Zeichen, Stellen 23..24 Leerraum) mit/ohne Startwert
for init in (5, 7777, 99, 100):
    extra.append("dechdr %s %d" % (tx(b"C1501241234561501240001  "), init))
    extra.append("dechdr %s %d" % (tx(b"C1501241234561501240001 7"), init))
    extra.append("dechdr %s %d" % (tx(b"C1501241234561501240001\t\t"), init))
extra.append("dechdr %s" % tx(b"C1501241234561501240001xx"))
extra.append("dechdr %s" % tx(b"C1501241234561501240001-1"))
extra.append("dechdr %s" % tx(b"C1501241234561501240001+5Name"))
extra.append("dechdr %s" % tx(b"C1501241234561501240001100"))
# Erweiterungen: jede Wertart, Zeilenende, Wertelaenge
for code in EXT_CODES[:10]:
    for blen in (1, 2, 3, 4):
        iline = b"I01" + b"%02d%02d" % (36, 35 + blen) + code.encode()
        for bl in (b"B1101355206343N00006198WA005870055800120" + b"1234567890"[:blen + 2], b"B1101355206343N00006198WA00587005580012", b"B1101355206343N00006198WA00587005580012012"):
            extra.append("fix %s %s" % (tx(iline), tx(bl)))
# igcstr mit NUL
for cap in (1, 3, 40):
    extra.append("igcstr %s %d" % (tx(b"AB\x00CD"), cap))
    extra.append("igcstr %s %d" % (tx(b"\x00AB"), cap))
# GRecord: Kopf genau gleich dem Praefix, nur Praefix + " 6.5 "
for ln in (b"HFFTYFRTYPE:XCSOAR,XCSOAR ", b"HFFTYFRTYPE:XCSOAR,XCSOAR 6.5 ", b"HFFTYFRTYPE:XCSOAR,XCSOAR  6.5 x", b"HFFTYFRTYPE:XCSOAR,XCSOAR 6.5"):
    extra.append("grec %s,%s" % (tx(ln), tx(b"Bfoo,bar")))
# MD5 direkt
for n in list(range(0, 130, 7)) + [63, 64, 65, 119, 120, 121, 127, 128, 129, 1000]:
    data = bytes(ri(0, 255) for _ in range(n))
    for bl in (1, 3, 63, 64, 65, 1000):
        extra.append("md5 %s %d" % (tx(data), bl))
# G-Datei: Inhalte
def gline(x): return x + b"\n"
G16 = b"G0123456789ABCDEF"
gcases = [
    b"", b"\n", b"abc", b"abc\n", b"abc\r\n", b"abc\r", b"\r\n", b"\r", b"a\r\nb\r\nc",
    b"LXCSabc\nHFDTE141203\n" + G16 + b"\n",
    b"x\n" + b"G" + b"A" * 127 + b"\n",
    b"x\n" + b"G" + b"A" * 128 + b"\n",
    b"x\n" + b"G" + b"A" * 129 + b"\n",
    b"x\nGAAAA\nGBBBB\n" + b"G" + b"A" * 125 + b"\n",
    b"x\nGAAAA\nGBBBB\n" + b"G" + b"A" * 126 + b"\n",
    b"x\nG12\x0034\nHOPxx\nHFDTE\x00xx\r\nLXCSa\x00b\n",
    b"\x00\n\x00", b"G\n", b"G", b"GA\r\n" + G16,
    b"HFFTYFRTYPE:XCSOAR,XCSOAR 6.5 foo,bar\nB,abc\n",
]
for _ in range(60):
    parts = []
    for _ in range(ri(0, 6)):
        k = ri(0, 7)
        if k == 0: parts.append(b"G" + bytes(ch(b"0123456789ABCDEF") for _ in range(ri(0, 140))))
        elif k == 1: parts.append(b"LXCS" + rand_text(8))
        elif k == 2: parts.append(b"HOP" + rand_text(8))
        elif k == 3: parts.append(rand_text(30).replace(b"\n", b" ").replace(b"\r", b" "))
        elif k == 4: parts.append(b"")
        elif k == 5: parts.append(b"G" + bytes(ch(b"0123456789ABCDEF") for _ in range(ri(0, 20))) + b"\x00zz")
        else: parts.append(b"HFFTYFRTYPE:XCSOAR,XCSOAR 6.5 " + rand_text(5))
    sep = ch([b"\n", b"\r\n", b"\n"])
    c = sep.join(parts) + ch([b"", b"\n", b"\r\n"])
    gcases.append(c.replace(b"\r", b"") if ri(0, 3) == 0 else c)
for g in gcases:
    extra.append("gfile %s %d" % (tx(g), ri(0, 1)))
    extra.append("gfile %s 1" % tx(g))
# Dateigroessen an der Lesegrenze (512 KiB) und der Anfangskapazitaet (16 KiB)
for n in (524285, 524286, 524287, 524288, 524289, 524290, 16383, 16384, 16385, 32767, 32768, 0):
    for lf in (0, 1):
        for pre in (0, 1):
            extra.append("gbig %d %d %d" % (n, lf, pre))
extra += ["gmiss", "gdir", "gpipe", "wopen"]
# erfolgreicher Flush mitten im Schreiben (Datei > 32768 Byte), danach weiter schreiben
for padn in (32700, 32768, 32769, 33000, 40000, 66000, 70000):
    extra.append("writer pad:%d note:%s sign" % (padn, tx("Ende")))
    extra.append("writer pad:%d pad:%d note:%s" % (padn, padn, tx("Ende")))
    extra.append("writer note:%s pad:%d" % (tx("Anfang"), padn))

# Schreibfehler: Pipe ohne Leser; vorher den Puffer (32768) bis auf j Byte fuellen
def mkscript():
    dt = [2024, 5, 17, 10, 11, 12]
    ops = ["hdr:" + ":".join(str(x) for x in dt) + ":" + ":".join(tx(x) for x in ("Pilot Eins", "Co Pilot", "ASK 21", "D-1234", "AB", "XCS", "Driver")) + ":0"]
    ops.append("sdecl:" + ":".join(str(x) for x in dt) + ":2")
    ops.append("adecl:%s:%s:%s" % (h(52.1), h(0.1), tx("Start")))
    ops.append("adecl:%s:%s:%s" % (h(52.2), h(0.2), tx("Ziel")))
    ops.append("edecl")
    ops.append("note:" + tx("Hallo Welt"))
    ops.append("ptfix:" + ":".join(["10", "11", "12", h(52.1), h(0.1), "1", "1000", "1010", "5", "6"]))
    ops.append("evfix:" + ":".join(["10", "11", "13", h(52.1), h(0.1), "1", "1000", "1010", "5", "6", tx("ABC")]))
    ops.append("pt:" + ":".join(nmea_fields()))
    ops.append("ev:" + ":".join(nmea_fields()) + ":" + tx("XYZ"))
    ops.append("empf:10:11:14")
    ops.append("fr:10:11:15:1,2,3")
    ops.append("sign")
    return ops
SC = mkscript()
for j in range(0, 1300):
    extra.append("wbroken pad:%d %s" % (32768 - j, " ".join(SC)))
extra.append("wbroken " + " ".join(SC))
extra.append("wbroken pad:40000 " + " ".join(SC[:2]))
extra.append("wbroken pad:32768 note:" + tx("A"))
extra.append("wbroken pad:32767 note:" + tx(""))
extra.append("wbroken pad:5")
extra.append("wbroken pad:1 note:" + tx("x"))
extra.append("wbroken sign")
extra.append("wbroken")
extra.append("wbroken edecl")
print("\n".join(out + extra))
