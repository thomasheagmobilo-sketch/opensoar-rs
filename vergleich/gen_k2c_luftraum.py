#!/usr/bin/env python3
# Erzeugt Testeingaben fuer drv_k2c_luftraum (OpenAir + TNP, Sichtbarkeit, Funkfrequenz).
# Aufruf: gen_k2c_luftraum.py [anzahl] > eingaben.txt ; Zeilen: "file <hex>" | "vis ..." | "rd <hex>"
import random, struct, sys, os
random.seed(int(os.environ.get("SEED", "21")))
N = int(sys.argv[1]) if len(sys.argv) > 1 else 2000
ri = random.randint; ch = random.choice; rr = random.random
hd = lambda x: struct.pack('>d', x).hex()
def tx(b):
    if isinstance(b, str): b = b.encode('latin-1')
    return bytes(b).hex() if b else "-"

def pick(l): return ch(l)
HEMI_N = ["N", "n", "S", "s"]; HEMI_E = ["E", "e", "W", "w"]
def coord_part(maxdeg, fmt):
    d = ri(0, maxdeg - 1) if rr() < .95 else ri(0, maxdeg + 1)
    if fmt == "dms":
        s = "%d:%d:%d" % (d, ri(0, 59) if rr() < .9 else ri(58, 62), ri(0, 59) if rr() < .9 else ri(58, 62))
        if rr() < .3: s = "%02d:%02d:%02d" % (d, ri(0, 59), ri(0, 60))
        if rr() < .2: s = "%d:%d:%.2f" % (d, ri(0, 59), rr() * 60)
    elif fmt == "dm":
        s = "%d:%.3f" % (d, rr() * 60)
        if rr() < .3: s = "%d:%d" % (d, ri(0, 60))
        if rr() < .1: s = "%d:%.6f" % (d, 60 * rr())
    elif fmt == "dec":
        s = "%.5f" % (d + rr()) if rr() < .8 else "%d" % d
    else:
        s = "%d" % d
    if rr() < .03: s = ch(["-", "+", ".", "x", "1e1", "0x1"]) + s
    return s
def hemi(l):
    r = ch(l)
    return r
def coord(lat=None, lon=None, fmt=None):
    fmt = fmt or ch(["dms", "dms", "dm", "dec", "d"])
    la = coord_part(90, fmt); lo = coord_part(180, fmt)
    hn = ch(HEMI_N) if rr() < .97 else ch(["", "X", "E"])
    he = ch(HEMI_E) if rr() < .97 else ch(["", "X", "N"])
    sp1 = ch([" ", " ", "", "  ", "\t"]); sp2 = ch([" ", " ", "", "  "])
    return la + sp1 + hn + sp2 + lo + ch([" ", "", " "]) + he
def okcoord(fmt=None):
    fmt = fmt or ch(["dms", "dm", "dec"])
    la = {"dms": "%d:%02d:%02d", "dm": "%d:%06.3f", "dec": "%.4f"}[fmt]
    def part(m):
        d = ri(0, m)
        if fmt == "dms": return la % (d, ri(0, 59), ri(0, 59))
        if fmt == "dm": return la % (d, rr() * 59.9)
        return la % (d + rr() * 0.99)
    return part(70) + " " + ch("NnSs") + " " + part(170) + " " + ch("EeWw")

CLASSES = ["R", "Q", "P", "CTR", "A", "B", "C", "D", "GP", "W", "E", "F", "TMZ", "G", "RMZ", "MATZ", "GSEC", "UNCLASSIFIED", "RESTRICTED", "TMA", "TRA", "TSA", "FIR", "UIR", "ADIZ", "ATZ", "AWY", "MTR", "ALERT", "WARNING", "DANGER", "PROHIBITED", "PROTECTED", "HTZ", "GLIDING_SECTOR", "TRP", "TIZ", "TIA", "MTA", "CTA", "ACC_SECTOR", "AERIAL_SPORTING_RECREATIONAL", "OVERFLIGHT_RESTRICTION", "MRT", "TFR", "VFR_SECTOR", "FIS_SECTOR", "LTA", "UTA", "AIRSPACECLASSCOUNT"]
def cls():
    c = ch(CLASSES) if rr() < .9 else ch(["X", "", "ctr", "Ctr", "UNKNOWN", "AC", "RR", "e", "gp", "tma", "CTR ", "A1"])
    if rr() < .3: c = c.lower()
    return c
ALTS = ["1000 M FT", "1000m ft", "500 m Ft", "2000M FT MSL", "300 M AGL FT", "GND", "SFC", "UNL", "FL65", "FL 95", "FL095", "FL 100", "1500FT AMSL", "1500 ft MSL", "1500ft", "2500M", "2500 m", "500m AGL", "500 FT AGL", "3000", "3000 ft", "0", "-100", "-100ft", "100 AGL", "STD 5000", "5000 STD", "FL-5", "1000FT GND", "UNLIM", "UNLTD", "2000 MSL", "1500 M MSL", "FL", "FT", "M", "AMSL", "msl", "agl", "gnd", "sfc", "unl", "fl 100", "STD", "1.5", "1e3", "12.7FT", "4500 ft amsl", "7500 M AMSL", "abc", "", "  ", "4000 FT-MSL", "GND/SFC", "FL 195 UNL", "0 GND", "99999", "1500FT,AGL", "1000 meters", "3000 mfoo", "FL65M", "1 2 3", "1500.5 FT", "FL95.5", "3.5 STD"]
def alt():
    if rr() < .85: return ch(ALTS)
    return ch(["", " ", "  ", "\t"]) + ch(ALTS) + ch(["", " ", "  "])
NAMES = ["Test", "Frankfurt CTR", "A", "TMA Nord 1", "Gl\xe4rnisch", "Z\xfcrich", "Name mit  zwei", "x" * 80, "x" * 300, "", " ", "\xe9", "\xe9\xe9", "\xe9\xe9\xe9", "a\xe9", "\xe9a", "\xe9a\xe9", "caf\xc3\xa9", "\xc3\xa9", "\xc3\xa9\xc3\xa9", "\xff\xfe", "\xc3", "\xe2\x82\xac", "\xf0\x9f\x98\x80", "\xc0\x80", "\xed\xa0\x80", "bi\xdf", "TRA 5 (Zone)", "*not comment"]
NAMES_ALL = NAMES + ["\xef\xbb\xbfBOM", "\xef\xbb\xbf", "\xef\xbb\xbf\xe9", "x\xef\xbb\xbf", "Z\xc3\xbcrich", "\xc3\xa4\xc3\xb6", "\xe4\xf6\xfc", "\x80", "\x80\x80", "ab\x80"]
def nm(k=6):
    return ch(NAMES_ALL) if rr() < .4 else ch(NAMES[:k])

def alt_pair():
    return ["AL " + alt(), "AH " + alt()]

def circle_block(ncls=None):
    L = ["AC " + (ncls or ch(CLASSES[:20]))]
    if rr() < .95: L.append("AN " + nm())
    L += alt_pair()
    L.append(ch(["V X=", "v x=", "V X = ", "V  X="]) + okcoord())
    L.append(ch(["DC ", "dc ", "Dc "]) + ch(["5", "0", "0.1", "1000", "1001", "10.5", "999.9", "abc", "-1", "1e2", "", "5 ", "  5", "20.5", "300", "1e-9", "0.00001", "0x10", "nan", "inf"]))
    return L
def poly_block():
    L = ["AC " + ch(CLASSES[:20]), "AN " + nm()] + alt_pair()
    n = ri(1, 7)
    f = ch(["dms", "dm", "dec"])
    pts = [okcoord(f) for _ in range(n)]
    if rr() < .3 and n >= 3: pts.append(pts[0])
    for p in pts: L.append(ch(["DP ", "dp ", "DP  ", "DP\t"]) + (coord() if rr() < .08 else p))
    return L
def arc_block():
    L = ["AC " + ch(CLASSES[:20]), "AN Arc"] + alt_pair()
    L.append("DP " + okcoord("dm"))
    cen = okcoord("dm"); 
    if rr() < .5: L.append("V X=" + cen)
    else: L.append("V X=" + ch(["10:0:0 N 10:0:0 E", "47:0:0 N 8:0:0 E", "52:30:00 N 13:20:00 E", "0:0:0 N 0:0:0 E", "89:0:0 N 0:0:0 E"]))
    if rr() < .5: L.append(ch(["V D=-", "V D=+", "V D=+", "v d=-", "V D=-1", "V D=*", "V D=-\nV D=+", "V D=-\nv d=+"]))
    for _ in range(ri(1, 3)):
        if rr() < .5:
            L.append(ch(["DA ", "da "]) + ("%s %s,%s" if rr() < .1 else "%s,%s,%s") % (ch(["5", "0.5", "20", "35", "100", "2", "0", "6", "8", "10", "12", "13.5", "5.4", "13.6", "26.9", "27", "27.1", "x", "1001", "-1"]), ch(["0", "90", "180", "270", "359", "361", "362", "-1", "45.5", "10", "350"]), ch(["10", "90", "270", "360", "0", "180", "350", "200", "361", "400"])))
        else:
            c1 = okcoord("dm"); c2 = okcoord("dm")
            if rr() < .6:
                c1 = ch(["10:0:0 N 10:0:0 E"]) ; c2 = ch(["10:5:0 N 10:0:0 E", "10:0:0 N 10:5:0 E", "9:55:0 N 10:0:0 E", "10:0:0 N 9:55:0 E", "10:0:0 N 10:0:0 E"])
                if rr() < .7: L.append("V X=10:0:0 N 10:0:0 E")
            if rr() < .1: c1 = coord()
            if rr() < .1: c2 = coord()
            L.append(ch(["DB ", "db "]) + c1 + ch([",", " ,", ", ", ",", ",", ""]) + c2)
        if rr() < .5: L.append(ch(["V D=-", "V D=+"]))
    L.append("DP " + okcoord("dm")); L.append("DP " + okcoord("dm"))
    return L

def junk_lines():
    return [ch(["* comment", "", "   ", "\t", "ZZ foo", "XX", "AX x", "DX 1", "V", "V Y=3", "DP", "D", "A", "*", "AC", "AC ", "ACA", "AT 12:00", "SB 1,2,3", "SP 1,2,3,4,5", "AY", "AY ", "AI Z", "AG x", "AF", "AR", "# x", "DP*", "a"])]

def open_air():
    L = []
    if rr() < .1: L.append("* header")
    nb = ri(1, 4)
    for _ in range(nb):
        r = rr()
        blk = circle_block() if r < .3 else poly_block() if r < .6 else arc_block() if r < .85 else (circle_block() + poly_block())
        if rr() < .15: blk.insert(ri(0, len(blk)), ch(junk_lines()[0:1]))
        if rr() < .2: blk[ri(0, len(blk) - 1)] += ch(["*x", " * kommentar", "*"])
        if rr() < .15:
            blk.insert(ri(0, len(blk)), ch(["AY UNCLASSIFIED", "ay unclassified", "AY AIRSPACECLASSCOUNT", "AC AIRSPACECLASSCOUNT", "AC UNCLASSIFIED", "AY " + ch(CLASSES), "AY ", "ay " + ch(CLASSES[:20]), "AY FOO", "AF " + ch(["123.45", "118.0", "122.500", "136.975", "137", "118", "123.455", "999", "abc", "", "12.", ".5", "118.000 xyz", "118,5"]), "AR " + ch(["123.45", "118.0", "122.500"]), "AF 120.5 abc", "af 125.1", "ar 135.4"]))
        if rr() < .08: blk = [l for l in blk if not l.startswith(ch(["AL", "AH", "AN", "AC"]))]
        if rr() < .05: blk.append("DC 5")
        L += blk
    if rr() < .1: L.append(ch(["AC C", "AC", "DP 1:0:0 N 1:0:0 E"]))
    return L

def tnp_coord(min_sec=True):
    la = "%s%02d%02d%02d" % (ch("NSns"), ri(0, 89) if rr() < .95 else ri(88, 92), ri(0, 59) if rr() < .95 else ri(59, 61), ri(0, 59) if rr() < .95 else ri(59, 61))
    lo = "%s%03d%02d%02d" % (ch("EWew"), ri(0, 179) if rr() < .95 else ri(178, 182), ri(0, 59) if rr() < .95 else ri(59, 61), ri(0, 59) if rr() < .95 else ri(59, 61))
    if rr() < .1: la = ch("NS") + "%d" % ri(0, 899999)
    if rr() < .05: lo = ch("EW") + "%d" % ri(0, 1799999)
    if rr() < .05: la = ch("NS") + "%02d%02d" % (ri(0, 89), ri(0, 59))
    r = la + ch([" ", " ", " ", "  ", ""]) + lo
    if rr() < .08: r = ch(["X123456 E0100000", "N", "N 1", "N500000", "N500000 X", "N500000 E", "N500000 Ex", "N500000E0100000", "", "S", "x", "N5000000 E0100000", "N900000 E0100000", "N910000 E0100000", "N500000 W1810000", "N506000 E0100000", "N500060 E0100000", "N500000 E0106000", "N500000 E0100060"])
    return r
def tnp():
    L = []
    if rr() < .3: L.append(ch(["INCLUDE=YES", "include=yes", "INCLUDE=NO", "INCLUDE=Y", "INCLUDE=NOPE", "INCLUDE=", "include=no"]))
    for _ in range(ri(1, 4)):
        L.append("TITLE=" + (ch(["", " ", "  "]) if rr() < .1 else nm(8)))
        if rr() < .9: L.append("TYPE=" + ch(["C", "CTA", "CTR", "CTA/CTR", "CTR/CTA", "R", "RESTRICTED", "P", "PROHIBITED", "D", "DANGER", "G", "GSEC", "T", "TMZ", "CYR", "CYD", "CYA", "MATZ", "RMZ", "CLASS C", "class a", "CLASS B", "CLASS G", "CLASS X", "CLASS ", "CLASS", "x", "", "ctr", "CLASS D foo", "CLASSC", "CLASS Cx"]))
        if rr() < .6: L.append("CLASS=" + ch(["A", "B", "C", "D", "E", "F", "G", "X", "", "c", "AB"]))
        if rr() < .95: L.append("TOPS=" + alt())
        if rr() < .95: L.append("BASE=" + alt())
        if rr() < .3: L.append("RADIO=" + ch(["123.450", "118.000", "122.5", "136.975", "abc", "", "130.0 foo", "118.005", "137.000"]))
        if rr() < .3: L.append("ACTIVE=" + ch(["WEEKEND", "WEEKDAY", "EVERYDAY", "weekend", "weekday", "everyday", "x", "", "WEEKENDS", "WEEKEND "]))
        r = rr()
        if r < .25:
            L.append(ch(["CIRCLE RADIUS=", "circle radius=", "CIRCLE RADIUS=", "CIRCLE  RADIUS=", "CIRCLE RADIUS ="]) + ch(["17.00", "5", "0", "0.5", "1000", "1001", "x", "34.95", "-2"]) + ch([" CENTRE=", " CENTRE=", " centre=", "CENTRE=", " CENTER="]) + tnp_coord())
        else:
            for _ in range(ri(0, 5)):
                L.append(ch(["POINT=", "point=", "POINT=", "POINT = ", "POINT="]) + tnp_coord())
            if rr() < .4:
                R = ch(["RADIUS=34.95", "RADIUS=5", "R=3", "RADIUS=0", "x", "RADIUS=8", "RADIUS=12"])
                L.append(ch(["CLOCKWISE ", "ANTI-CLOCKWISE ", "clockwise ", "anti-clockwise ", "CLOCKWISE", "ANTICLOCKWISE "]) + R + ch([" CENTRE=", " centre=", " CENTRE=", " CENTRE", "CENTRE="]) + "N523333 E0131603" + ch([" TO=", " TO=", " to=", "TO=", " TO"]) + tnp_coord())
                for _ in range(ri(0, 2)): L.append("POINT=" + tnp_coord())
        if rr() < .15: L.append("TYPE=" + ch(["C", "R", "D", "CLASS B"]))
        if rr() < .1: L.append(ch(["# comment", "# x=1", "FOO=1", "COLOR=1", "TITLE", "POINT", "TYPE", ""]))
        if rr() < .05: L.append("INCLUDE=" + ch(["YES", "NO"]))
    return L

def fixed_circle_tnp(i):
    return ["TITLE=T%d" % i, "TYPE=C", "TOPS=3000FT", "BASE=GND", "CIRCLE RADIUS=5 CENTRE=N500000 E0100000"]

EOLS = [b"\n", b"\r\n", b"\r", b"\n", b"\r\n"]
def mutline(l):
    if not isinstance(l, str) or not l: return l
    i = ri(0, len(l) - 1); k = ri(0, 3)
    if k == 0: return l[:i] + l[i + 1:]
    if k == 1: return l[:i] + ch("*,:=-+ .xN0\x00\x7f\xff") + l[i + 1:]
    if k == 2: return l[:i] + ch([",", ":", " ", "=", "*", "e"]) + l[i:]
    return l[:i]
def encode(lines):
    lines = [mutline(l) if rr() < .03 else l for l in lines]
    eol = random.choice(EOLS)
    out = bytearray()
    for i, l in enumerate(lines):
        if isinstance(l, str): b = l.encode('latin-1', 'replace') if rr() < .6 else bytes(ord(c) & 255 for c in l)
        else: b = l
        out += b
        out += eol if (i < len(lines) - 1 or rr() < .7) else b""
        if rr() < .02: out += b"\n"
    return bytes(out)

def make_file():
    r = rr()
    if r < .55: L = open_air()
    elif r < .85: L = tnp()
    elif r < .9: L = ch([["AC C", "AN a"], ["FOO", "BAR"], [], [""], ["AC"], ["AC\tC"], ["AC  C"], ["ACX"], ["title=x"], ["type=c"], ["include=yes"], ["* only comment"], ["  AC C"], ["AC"]]) 
    else: L = open_air() if rr() < .5 else tnp()
    # utf8 name varianten
    b = encode(L)
    if rr() < .12: b = b"\xef\xbb\xbf" + b
    if rr() < .05:
        k = ri(0, 3)
        if b: 
            i = ri(0, len(b) - 1)
            if k == 0: b = b[:i] + bytes([ri(0, 255)]) + b[i + 1:]
            elif k == 1: b = b[:i]
            elif k == 2: b = b[:i] + b"\x00" + b[i:]
            else: b = b[:i] + b[i + 1:]
    return b

def vis_line():
    c = ri(0, 46); t = ri(0, 46)
    def alt_():
        ref = ri(0, 2)
        v = [0.0, 100.0, 1000.0, 3000.0, -50.0, 1524.0, 6000.0, 50000.0]
        return [hd(ch(v) + (rr() if rr() < .3 else 0)), hd(ch([0.0, 65.0, 100.0, 195.0, 5.5])), hd(ch([0.0, -1.0, 100.0, 500.0])), str(ref)]
    base = alt_(); top = alt_()
    mode = ri(0, 5)
    disp = "".join(ch("01") if rr() < .5 else "1" for _ in range(47))
    return "vis %d %d %s %s %d %d %s %s %s" % (c, t, " ".join(base), " ".join(top), mode, ch([0, 1000, 3000, 6000, 12345]) , 0, "", "") if False else \
        "vis %d %d %s %s %d %d %d %s %s %s" % (c, t, " ".join(base), " ".join(top), mode, ch([0, 1000, 3000, 6000, 12345]), ch([0, 100, 500, 1000, 5000]),
                                               hd(ch([0.0, 500.0, 1000.0, 1500.0, 3000.0, 5000.0, 7000.0, 10000.0]) + (rr() if rr() < .3 else 0)), hd(ch([0.0, 100.0, 500.0, -20.0, 1500.0])), disp)

def rd_line():
    s = ch(["123.450", "118.000", "122.5", "136.975", "abc", "", "130", "118.005", "137.000", "137.025", "-", "+", "+123.45", ".5", "123.", "118.0000001", "123.455", "121.500", "118.025", "118.020", "136.9999", "12345", "123.45 ", " 123", "1e3", "118,5", "0", "0.0", "00123.450", "123.4500000000000000000", "999999.5", "118.0.0", "123.45x", "123.425", "118.0625", "118.075", "134.000", "125.9999999", "118.0005", "121.5005", "118.0004999", "119.4995", "130.0015", "131.0025", "118.0015", "-0", "-0.0", "+0"])
    if rr() < .3: s = "%d.%d" % (ri(100, 140), ri(0, 999))
    return "rd " + tx(s)

lines = []
for i in range(N):
    r = rr()
    if r < .08: lines.append(vis_line())
    elif r < .13: lines.append(rd_line())
    else: lines.append("file " + tx(make_file()))
# w29: TNP-Bogen ohne Leerzeichen hinter dem ersten Wort ("Arc syntax error")
fix = ["file " + tx(("TITLE=a\nTYPE=C\nTOPS=3000FT\nBASE=GND\nPOINT=N500000 E0100000\n%s\n" % z).encode()) for z in ("CLOCKWISE x", "ANTI-CLOCKWISE RADIUS=5", "CLOCKWISE ")]
lines[-len(fix):] = fix
print("\n".join(lines))
