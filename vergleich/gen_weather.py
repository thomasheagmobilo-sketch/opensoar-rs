#!/usr/bin/env python3
# Erzeugt Testeingaben fuer drv_weather (METARParser, NOAAFormatter, NOAAStore, RaspStyle, RaspStore, Configured).
# Aufruf: gen_weather.py [anzahl] > eingaben.txt. Textargumente = Hex der Bytes ("-" = leer), Zahlen dezimal.
# Je Hauptfunktion max(250, N//8) Faelle. Sprache = Originaltext (Identitaet).
# UB-Vermeidung: Tokens, die das Original per strtod in unsigned wandelt (Zeit, QNH, Temperatur), enthalten nie
# 'e','E','x','X','i','I','n','N' (kein "inf"/"nan"/Hex/Exponent) und kein '-' (negativ->unsigned waere UB); Ziffernfolgen
# sind kurz genug, dass kein Wert den Zahlenbereich sprengt.
import random, os, sys, struct
def h(x):
    return '%016x' % struct.unpack('>Q', struct.pack('>d', x))[0]
random.seed(int(os.environ.get("SEED", "11")))
N = int(sys.argv[1]) if len(sys.argv) > 1 else 2000
K = max(250, N // 8)
ri = random.randint
ch = random.choice

def tx(b):
    if isinstance(b, str):
        b = b.encode('latin-1')
    return bytes(b).hex() if b else "-"

DIG = "0123456789"
SAFE = "0123456789.+ABCDFGHJKLMOPQRSTUVWYZabcdfghjklmopqrstuvwyz"
LET = "ABCDEFGHIJKLMNOPQRSTUVWXYZ"
ICAO = ["EDDL", "EDDH", "KTTN", "ETOU", "LSZH", "LOWI", "EGLL", "KJFK", "LFPG", "EDDM", "ESSA", "BIKF"]
CLOUDS = ["FEW020", "SCT130", "BKN003", "OVC010", "NSC", "SKC", "VCTS", "SN", "FZFG", "RA", "BR", "-RA", "TSRA"]

def digs(n):
    return "".join(ch(DIG) for _ in range(n))

def icao():
    r = ri(0, 9)
    if r < 7: return ch(ICAO)
    if r == 7: return "".join(ch(LET) for _ in range(4))
    if r == 8: return "".join(ch(LET.lower()) for _ in range(4))
    return "".join(ch(LET + DIG + "-") for _ in range(ri(2, 6)))

def timecode():
    r = ri(0, 9)
    if r < 6: return digs(6) + ch("Zz")
    if r == 6: return "%02d%02d%02dZ" % (ri(1, 31), ri(0, 23), ri(0, 59))
    if r == 7: return "".join(ch(SAFE) for _ in range(6)) + "Z"
    if r == 8: return digs(5) + ch("Zz") + ch("Zz") if ri(0, 1) else digs(7)
    return digs(ri(0, 8)) + "Z"

def wind():
    r = ri(0, 9)
    unit = ch(["KT", "MPS", "kt", "mps", "Kt", "mPs"])
    if r < 5: return digs(5) + unit
    if r == 5: return "VRB" + digs(2) + unit
    if r == 6: return ch(["vrb", "Vrb", "VRB"]) + digs(2) + unit
    if r == 7: return "%03d%02d%s" % (ri(0, 360), ri(0, 99), unit)
    if r == 8: return digs(ri(3, 6)) + unit
    return "VRB" + digs(ri(0, 4)) + "KT"

def vis():
    r = ri(0, 9)
    if r < 3: return "9999"
    if r < 6: return digs(4)
    if r == 6: return ch(["CAVOK", "cavok", "CavOk"])
    if r == 7: return ch(["CAVOKK", "CAVO", "1/2SM", "10SM"])
    if r == 8: return "%04d" % ch([ri(0, 9999), ri(0, 120), ri(0, 1200), ri(9000, 9999)])
    return digs(ri(0, 5))

def temps():
    def one():
        s = ch(["", "", "M", "m"]) + digs(ri(1, 2))
        if ri(0, 15) == 0: s = digs(ri(0, 6))
        if ri(0, 25) == 0: s = "M" + "M" + digs(1)
        return s
    r = ri(0, 14)
    if r < 11: return one() + "/" + one()
    if r == 11: return one()  # kein Schraegstrich -> kein Temperaturtoken
    if r == 12: return one() + "/"
    if r == 13: return "/" + one()
    return one() + ch("Mm") + "/" + one()

def qnh():
    r = ri(0, 11)
    if r < 4: return ch("Qq") + "%04d" % ri(900, 1090)
    if r < 7: return ch("Aa") + "%04d" % ri(2800, 3100)
    if r == 7: return ch("Qq") + digs(3)
    if r == 8: return ch("Aa") + digs(4)
    if r == 9: return ch("QqAa") + "".join(ch(SAFE) for _ in range(ri(2, 5)))
    if r == 10 and ri(0, 2): return ch("QqAa") + "".join(ch("ABCDFGHJKLMOPQRSTUVWYZ") for _ in range(ch([3, 4])))
    if r == 10: return ch("Qq") + ch(".+") + digs(2)
    return ch("Qq") + digs(ri(0, 6))

def extra():
    r = ri(0, 8)
    if r < 5: return ch("Tt") + digs(8)
    if r == 5: return "T" + "%04d%04d" % (ri(0, 1999), ri(0, 1999))
    if r == 6: return ch("Tt") + digs(ri(0, 10))
    if r == 7: return "T1017" + "1017"
    if r == 8 and ri(0, 1): return ch(["T", "t"]) + digs(ri(0, 7)) + ch("ABCDFGHJKLMOPQRSTUVWYZ") + digs(ri(0, 1))
    if ri(0, 1): return "".join(ch(LET + DIG) for _ in range(9))
    return "RMK"

def content():
    if ri(0, 4) == 0: return content_deep()
    parts = []
    if ri(0, 6): parts.append(ch(["METAR", "SPECI", "METAR COR", "AUTO"]))
    if ri(0, 14): parts.append(icao())
    parts.append(timecode()) if ri(0, 25) else None
    if ri(0, 14): parts.append(wind())
    if ri(0, 14): parts.append(vis())
    for _ in range(ri(0, 3)): parts.append(ch(CLOUDS))
    if ri(0, 12): parts.append(temps())
    if ri(0, 12): parts.append(qnh())
    for _ in range(ri(0, 2)): parts.append(ch(["NOSIG", "RMK", "AO2", "SLP128", "P0000", "AUTO"]))
    if ri(0, 5): parts.append(extra())
    s = " ".join(p for p in parts if p is not None)
    k = ri(0, 14)
    if k == 0: s += "="
    elif k == 1: s += " ="
    elif k == 2: s = "=" + s
    elif k == 3: s = s.replace(" ", "  ", 1)
    elif k == 4: s = " " + s
    elif k == 5: s = s + " "
    elif k == 6 and len(s) > 3:
        i = ri(0, len(s) - 1); s = s[:i] + s[i + 1:]
    elif k == 7: s = s.replace(" ", "\t", 1)
    elif k == 8: s = ""
    elif k == 9: s = s + " " + " ".join(content_tail() for _ in range(ri(60, 140)))
    return s

def content_deep():
    # lueckenlose Zeile: jedes Token sitzt dort, wo der Parser es erwartet (Zeit, Wind, Sichtweite, Temperatur, QNH, Zusatz)
    v = ch(["%04d" % ri(0, 120), "%04d" % ri(0, 1200), "%04d" % ri(0, 9999), "9999", "CAVOK", "0000"])
    ex = ch(["T" + digs(8), "T" + digs(ri(0, 7)) + ch("ABCDFGHJ") + digs(ri(0, 1)), "".join(ch(LET + DIG) for _ in range(9)), "t" + digs(8)])
    return " ".join([ch(["METAR", "SPECI"]), ch(ICAO), "%02d%02d%02dZ" % (ri(1, 31), ri(0, 23), ri(0, 59)),
                     "%03d%02d%s" % (ri(0, 360), ri(0, 99), ch(["KT", "MPS"])), v, ch(CLOUDS),
                     "%s%02d/%s%02d" % (ch(["", "M"]), ri(0, 40), ch(["", "M"]), ri(0, 40)), qnh(), ex])

def content_tail():
    return ch(CLOUDS + ["12/10", "Q1013", "A2992", "T01230045", "9999", "31007KT"]) + ch(["", "", "X"])

def decoded_head():
    r = ri(0, 14)
    names = ["Duesseldorf, Germany", "Hamburg-Fuhlsbuettel, Germany", "Zurich / Kloten, Switzerland", "Innsbruck", "X",
             "Bad Name With  Spaces", "A" * ri(100, 140), ""]
    name = ch(names)
    ic = ch(ICAO)
    def dms():
        def part(c1, c2, w):
            d = ch(["%d" % ri(0, 89), "%03d" % ri(0, 179), "0", digs(ri(1, 12))])
            m = ch(["%02d" % ri(0, 59), "%d" % ri(0, 99), digs(ri(1, 12))])
            s = ""
            if ri(0, 3) == 0: s = "-" + ch(["%02d" % ri(0, 59), digs(ri(1, 3)), ""])
            sep = ch(["-", "-", "-", ":", ""]) if ri(0, 14) == 0 else "-"
            return d + sep + m + s + ch([c1, c2])
        lat = part("N", "S", 2) if ri(0, 20) else part("n", "s", 2)
        lon = part("E", "W", 3) if ri(0, 20) else part("e", "w", 3)
        if ri(0, 25) == 0: lat = lat[:-1] + "X"
        if ri(0, 25) == 0: lon = lon[:-1] + "Q"
        return lat + ch([" ", " ", " ", "  ", ""]) + lon
    loc = dms() + ch(["", " 41M", " 0M"])
    if r == 0: return name + " (" + ic + ")"  # keine Position
    if r == 1: return name + " " + ic + ") " + loc
    if r == 2: return name + " (" + ic + " " + loc
    if r == 3: return "(" + ic + ") " + loc
    if r == 4: return " ( " + ic + ") " + loc
    if r == 5: return name + " ((" + ic + ")) " + loc
    if r == 6: return name + " (" + ic + ")" + loc
    return name + ch([" ", "", "  "]) + "(" + ic + ")" + ch([" ", "", "   "]) + loc

BODY = [
    "Wind: from the SW (220 degrees) at 18 MPH (16 KT):0", "Wind: Calm:0", "Wind: variable at 3 MPH (3 KT):0",
    "Visibility: greater than 7 mile(s):0", "Visibility: 3 mile(s):0", "Visibility: 1/2 mile(s):0",
    "Sky conditions: mostly cloudy", "Sky conditions: clear", "Sky conditions: overcast",
    "Temperature: 41 F (5 C)", "Temperature: -4 F (-20 C)", "Dew Point: 35 F (2 C)", "Dew Point: 30 F (-1 C)",
    "Relative Humidity: 80%", "Pressure (altimeter): 29.47 in. Hg (0998 hPa)", "Pressure (altimeter): 30.12 in. Hg (1020 hPa)",
    "Weather: light rain", "Weather: thunderstorm", "Weather:", "Phenomena: haze", "ob: EDDH 142320Z", "cycle: 23",
    "Sky conditions:  clear   ", "Wind:   from the N (010 degrees) at 5 MPH (4 KT):0", ":no title", "no colon line",
    "Temperature:", "Dew Point:41 F", "Pressure (altimeter):x", "Pressure:", "Visibility:", "wind: lower", "WIND: upper",
    "Temperature : 5", "Pressure (altimeter) : 5", "Dew Point : 4",
    "Sky conditions: " + "x" * 80, "Weather: " + "y" * 90, "T" * 70 + ": long title", "Wind: " + "w" * 300,
    "Temperature: " + "t" * 300, "Visibility: " + "v" * 280, "Pressure (altimeter): " + "p" * 270,
    "Dew Point: " + "d" * 270, "Zzz" + ":" * 3 + "a",
]

def decoded():
    if ri(0, 14) == 0: return ""
    lines = [decoded_head()]
    if ri(0, 20): lines.append("Nov 04, 2011 - 07:50 PM EDT / 2011.11.04 2350 UTC")
    for _ in range(ri(0, 8)): lines.append(ch(BODY))
    if ri(0, 2) == 0:
        for b in ["Wind: from the SW (220 degrees) at 18 MPH (16 KT):0", "Visibility: 3 mile(s):0", "Sky conditions: clear",
                  "Temperature: 41 F (5 C)", "Dew Point: 35 F (2 C)", "Pressure (altimeter): 29.47 in. Hg (0998 hPa)"]:
            lines.append(b)
    sep = "\n"
    s = sep.join(lines)
    k = ri(0, 14)
    if k == 0: s += "\n"
    elif k == 1: s += "\n\n"
    elif k == 2: s = s.replace("\n", "", 1)
    elif k == 3: s = s.replace("\n", "\n\n", 1)
    elif k == 4: s = "\n" + s
    return s

def bytes_noise(s):
    # gelegentlich Nicht-ASCII-Bytes einstreuen (latin-1 -> Hex)
    b = bytearray(s.encode('latin-1', 'replace'))
    if ri(0, 12) == 0 and b:
        for _ in range(ri(1, 3)): b[ri(0, len(b) - 1)] = ri(0x80, 0xff)
    return bytes(b)

out = []
# ---- metar
for _ in range(K * 2):
    out.append("metar %s %s" % (tx(bytes_noise(content())), tx(bytes_noise(decoded()))))

# ---- fmt
DU = [1, 2, 3, 9, 10]
WU = [4, 5, 6, 7]
TU = [12, 13, 14]
PU = [15, 16, 17, 18]
TAFS = ["TAF EDDL 011100Z 0112/0218 31007KT 9999 FEW020", "", "TAF " + "x" * 600, "TAF A\nB", "ABC"]
for _ in range(K * 2):
    c = content()
    d = decoded()
    mode = ri(0, 3)
    out.append("fmt %d %d %d %d %d %d %d %s %s %s" % (
        ch(DU), ch(WU), ch(TU), ch(PU), 1 if ri(0, 7) else 0, mode, 1 if ri(0, 3) else 0,
        tx(bytes_noise(c)), tx(bytes_noise(d)), tx(ch(TAFS))))

for _ in range(K // 2):
    c = "METAR EDDL %02d%02d%02dZ 22015KT %s 15/10 Q1013" % (ri(1, 31), ri(0, 23), ri(0, 59), ch(["0000", "0000", "0003", "9999", "0500"]))
    out.append("fmt %d %d %d %d 1 1 1 %s %s %s" % (ch(DU), ch(WU), ch(TU), ch(PU), tx(c.encode()),
               tx(b"Dusseldorf (EDDL) 51-17N 006-46E 45M\nDec 01, 2026 - 11:20 AM EST / 2026.12.01 1620 UTC\nVisibility: 0 mile(s):0\nWind: from the W (260 degrees) at 5 MPH (4 KT):0"), tx(ch(TAFS))))


# ---- Formatter direkt (include_unit = false, Praezision, Smart-Schwellen)
def fv():
    k = ri(0, 5)
    if k == 0: return ch([0.0, -0.0, 1.0, -1.0, 0.5, 99.99, 100.0, 9.999, 10.0, 0.001, 999.5, 1013.25, 29.92])
    if k == 1: return random.uniform(-1000, 1000)
    if k == 2: return random.uniform(-1, 1) * 10 ** ri(-5, 8)
    if k == 3: return float(ri(-5000, 5000))
    return random.uniform(0, 300)
for _ in range(K // 2):
    inc = ri(0, 1)
    out.append("fmtd %d %s %d %d" % (ch(DU), h(fv()), inc, ri(0, 6)))
    out.append("fmts %d %s %d %d" % (ch(WU), h(fv()), inc, ri(0, 1)))
    out.append("fmtt %d %s %d" % (ch(TU), h(fv()), inc))
    out.append("fmtp %d %s %d" % (ch(PU), h(fv() * ch([1, 10, 100])), inc))
    out.append("fmtds %d %s %d %s %s" % (ch(DU), h(fv()), inc, h(ch([0.0, 1.0, 10.0, 100.0, 1000.0, 0.5, fv()])), h(ch([0.0, 10.0, 100.0, 1000.0, 1e9, fv()]))))

# ---- store
def code():
    r = ri(0, 9)
    if r < 6: return "".join(ch(LET + DIG) for _ in range(4))
    if r == 6: return "".join(ch(LET.lower()) for _ in range(4))
    if r == 7: return "".join(ch(LET) for _ in range(ri(0, 6)))
    if r == 8: return "".join(ch(LET + DIG + "-_") for _ in range(4))
    return ch(ICAO)
for _ in range(K * 2):
    toks = []
    for _ in range(ri(1, 12)):
        r = ri(0, 4)
        if r == 0: toks.append("v:" + tx(code()))
        elif r < 3: toks.append("a:" + tx(code()))
        else: toks.append("e:%d" % ri(0, 6))
    out.append("store " + " ".join(toks))

# ---- style (52 Eintraege, mehrfach)
for i in range(max(K, 52)):
    out.append("style %d" % (i % 52))

# ---- Zip-Namen
DESC = ["wstar", "wstar_bsratio", "blwindspd", "hbl", "dwcrit", "blcloudpct", "sfctemp", "hwcrit", "wblmaxmin", "blcwbase"]
def fname(n, t):
    return "%s.curr.%02d%02dlst.d2.jp2" % (n, t // 4, (t % 4) * 15)
def rname():
    r = ri(0, 11)
    if r < 3: return ch(DESC)
    if r < 7: return "".join(ch("abcdefghijklmnopqrstuvwxyz0123456789_") for _ in range(ri(1, 12)))
    if r == 7: return "x" * ri(28, 36)           # um die Grenze 32 (capacity)
    if r == 8: return "n\xe4m" + ch(["", "e", "\xc3\xa4"])  # Nicht-ASCII: SetASCII verwirft
    if r == 9: return "".join(chr(ri(0x80, 0xff)) for _ in range(ri(1, 4)))  # nur Nicht-ASCII -> leerer Name
    if r == 10: return ch(DESC).upper()
    return ch(["a b", "a-b", "A.B", "z"])
def names_list():
    names = []
    for _ in range(ri(0, 12) if ri(0, 6) else ri(40, 70)):
        n = rname()
        ts = sorted(set(ri(0, 95) for _ in range(ri(1, 10)))) if ri(0, 6) else list(range(96))
        for t in ts:
            names.append(fname(n, t).encode('latin-1', 'replace'))
        r = ri(0, 8)
        if r == 0: names.append(n.encode('latin-1', 'replace'))             # ohne Punkt
        elif r == 1: names.append(b"." + n.encode('latin-1', 'replace') + b".jp2")  # Punkt am Anfang
        elif r == 2: names.append((n + ".curr.1200lst.d2.png").encode('latin-1', 'replace'))  # kein .jp2
        elif r == 3: names.append(b".jp2")
        elif r == 4: names.append(b"")
        elif r == 5: names.append((n + ".jp2").encode('latin-1', 'replace'))
    random.shuffle(names)
    if ri(0, 5) == 0 and names: names = names[:ri(0, len(names))]
    names = [x for x in names if b"\x00" not in x]
    if not names: return "-"
    return ",".join(tx(x) if x else "-" for x in names)

def rpath():
    r = ri(0, 9)
    if r == 0: return ""
    if r == 1: return "x" * ri(1, 40)
    return ch(["/data/rasp.zip", "/sdcard/XCSoarData/rasp.dat", "rasp.dat", "C:\\x\\rasp.dat", "/a b/c", "/%s/p", "/tmp/q.zip"])

# ---- rasp
for _ in range(K * 2):
    out.append("rasp %s %d %s" % (tx(rpath()), 1 if ri(0, 8) == 0 else 0, names_list()))
for _ in range(K):
    out.append("rasp2 %s %s %s" % (tx(rpath()), names_list(), names_list()))
for _ in range(K * 2):
    out.append("rnear %s %d %d" % (names_list(), ri(0, 20), ri(0, 95)))
for _ in range(K):
    out.append("rtime %d" % ch([ri(0, 100), ri(0, 95), ri(0, 100000), 4294967295, 1023, 1024, 4000000000]))
for _ in range(K):
    r = ri(0, 9)
    if r == 0: p = "x" * ri(4090, 4200)
    elif r == 1: p = ""
    elif r == 2: p = "/p" + "q" * ri(0, 300)
    else: p = rpath()
    out.append("rfile %s %d" % (tx(p), ch([ri(0, 95), ri(0, 200), 96, 95, 0])))
# ---- viele Karten (Obergrenze 50): lauter verschiedene Namen, alle mit mindestens einer Zeit
def big_list():
    names = []
    base = ri(55, 90)
    for i in range(base):
        n = "m%d" % ri(0, 400) if ri(0, 3) else ch(DESC)
        for t in sorted(set(ri(0, 95) for _ in range(ri(1, 4)))):
            names.append(fname(n, t).encode())
    if ri(0, 1): names = [x for x in names if ri(0, 9)]
    random.shuffle(names)
    return ",".join(tx(x) for x in names) if names else "-"
for _ in range(K):
    out.append("rasp %s 0 %s" % (tx(rpath()), big_list()))
# ---- TAF::clear und StaticString<8>::SetASCII
for _ in range(K):
    out.append("tafclear %d %d %d %d %d %d %d %s" % (ri(0, 2100), ri(0, 12), ri(0, 31), ri(-1, 6), ri(0, 23), ri(0, 59), ri(0, 59),
               tx(ch([b"TAF EDDL 011100Z", b"", b"x" * ri(1, 1500), bytes(ri(1, 255) for _ in range(ri(1, 30)))]))))
for _ in range(K):
    r = ri(0, 4)
    if r == 0: b = bytes(ri(1, 255) for _ in range(ri(0, 20)))
    elif r == 1: b = bytes(ri(1, 127) for _ in range(ri(0, 20)))
    elif r == 2: b = bytes(ri(0x80, 255) if ri(0, 1) else ri(0x41, 0x5a) for _ in range(ri(0, 20)))
    elif r == 3: b = b"abcdefg" + bytes([ri(0x80, 255)]) + b"h"
    else: b = b"x" * ri(6, 12)
    out.append("sstr %s" % tx(b))
random.shuffle(out)
print("\n".join(out))
