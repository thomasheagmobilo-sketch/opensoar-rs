#!/usr/bin/env python3
# k6: Testeingaben fuer drv_k6_format (src/Formatter vollstaendig). Aufruf: gen_k6_format.py [anzahl] > eingaben.txt.
# Doubles = 16-stelliges Hex der Bits, Strings hex-kodiert ("-" = leer), Ganzzahlen dezimal.
# Es werden 5*anzahl Zeilen erzeugt (viele Befehle, jeder Befehl mehrfach, Konfigurationen wechseln dazwischen).
# Bereiche: die Referenz hat aktive Asserts (size>=8 bei Bearing/ByteSize/GlideRatio, size>=7 bei HexColor, num<=35 bei IGC,
# Einheit != 0 bei GetUnitName); NaN und Werte ueber 1e12 bei Ganzzahlformaten (lround ist dort undefiniert) werden vermieden.
import random, os, sys, struct
def h(x):
    return '%016x' % struct.unpack('>Q', struct.pack('>d', x))[0]
def sx(s):
    return s.encode('latin-1').hex() if s else '-'
random.seed(int(os.environ.get("SEED", "6")))
N = int(sys.argv[1]) if len(sys.argv) > 1 else 2000
ri = random.randint
ch = random.choice
SPECIAL = [0.0, -0.0, 1.0, -1.0, 0.5, -0.5, 1.5, 2.5, -2.5, 3.5, 0.05, 0.15, 0.25, 0.35, 0.45, 0.001, 0.0005, -0.0005, 0.005, 0.995, 9.5, 9.95, 9.995,
           99.5, 99.95, 99.995, 100.0, 999.5, 1e-10, 1e10, -1e10, 1e-300, 0.3048, 3.6, 1.852, 1609.344, 1852.0, 1013.25, 101325.0,
           273.15, -273.15, 340.0, 59.99, 12.345, 0.45359237, 99999.5, 1e5, 1e-5, 1000.0, 999.9999, 1e9, 4.5, 0.55]
def val():
    r = ri(0, 9)
    if r < 3: return ch(SPECIAL)
    if r < 6: return random.uniform(-10000, 10000)
    if r < 8: return random.uniform(-1, 1) * 10 ** ri(-12, 11)
    return float(ri(-100000, 100000)) / ch([1, 2, 4, 8, 10, 100, 1000])
def U(): return ri(1, 27)
def b(): return ri(0, 1)
def prec(): return ri(-1, 5)
def ang():
    r = ri(0, 9)
    if r < 3: return ch([0.0, -0.0, 0.5, 359.5, 359.4999, -0.4, -0.5, 180.0, -180.0, 360.0, 89.9999999, 59.9999999, 0.9999999, 179.9999, 0.00001,
                         -0.00001, 1.0 / 7200, 0.5 / 3600, 59.99999 / 3600, 0.99999 / 60, 90.0, -90.0, 45.5, 10.123456, 1e-9, 1e-12])
    if r < 8: return random.uniform(-200, 200)
    return random.uniform(-720, 720)
def lat(): return ch([ang(), random.uniform(-90, 90), random.uniform(-90, 90)])
CFG = []
def cfg():
    return [ch([U(), U(), 9, 10]) for _ in range(11)]
out = []
def put(s): out.append(s)
def ucf(): put("ucf %d" % ri(0, 4))
def bdt():
    return "%d %d %d %d %d %d" % (ri(1970, 2100) if ri(0, 3) else ri(0, 70000), ri(0, 14) if ri(0, 3) == 0 else ri(1, 12), ri(1, 31) if ri(0, 3) else ri(0, 300),
                                  ri(0, 23) if ri(0, 3) else ri(0, 255), ri(0, 59) if ri(0, 3) else ri(0, 255), ri(0, 59) if ri(0, 3) else ri(0, 255))
def alt():
    return "%s %s %s %d" % (h(val()), h(float(ri(0, 500)) if ri(0, 1) else val()), h(abs(val()) if ri(0, 1) else float(ri(0, 5000))), ri(0, 2))
def sep(): return ri(0, 9)
SUF = ["", "\xb0", "deg", "x", "abcdefghijklmnopqrstuvwxyz0123456789", " ", "'", "\xc2\xb0"]
def one(kind):
    if kind == 0:
        c = ch(["fa", "fm", "fw", "fra", "ft"]); put("%s %d %s %d" % (c, U(), h(val()), b()))
    elif kind == 1:
        put("fd %d %s %d %d" % (U(), h(ch([val(), val(), float("nan")])), b(), prec()))
    elif kind == 2:
        put("fsd %d %s %d %d" % (U(), h(val()), b(), prec()))
    elif kind == 3:
        put("fds %d %s %d %s %s" % (U(), h(val()), b(), h(ch([0.0, 1.0, 100.0, 1000.0, val(), abs(val())])), h(ch([100.0, 9.999, 0.0, abs(val()), 10.0]))))
    elif kind == 4:
        put("fs %d %s %d %d" % (U(), h(val()), b(), b()))
    elif kind == 5:
        c = ch(["gvf", "gpf"])
        put("gvf %d %d %d" % (U(), b(), b()) if c == "gvf" else "gpf %d %d" % (U(), b()))
    elif kind == 6:
        put("%s %d" % (ch(["gvs", "gps"]), U()))
    elif kind == 7:
        put("fv %d %s %d %d" % (U(), h(val()), b(), b()))
    elif kind == 8:
        put("fp %d %s %d" % (U(), h(ch([val(), float("nan"), 1013.25, 1013.0, 29.92 * 33.8639, abs(val())])), b()))
    elif kind == 9:
        put("ucfg " + " ".join(map(str, cfg()))); put("ucf %d" % ri(0, 4))
    elif kind == 10:
        c = ch(["ufa", "ufaa", "ufra", "ufw", "ufm", "uft", "ufms", "ufp"]); put("%s %s %d" % (c, h(val()), b()))
    elif kind == 11:
        put("ufd %s %d %d" % (h(val()), b(), prec()))
    elif kind == 12:
        put("ufsd %s %d %d" % (h(val()), b(), prec()))
    elif kind == 13:
        put("ufds %s %d %s %s" % (h(val()), b(), h(ch([0.0, 1.0, 100.0, 1000.0, abs(val())])), h(ch([100.0, 9.999, 0.0, abs(val())]))))
    elif kind == 14:
        put("%s %s %d %d" % (ch(["ufs", "ufws", "ufts"]), h(val()), b(), b()))
    elif kind == 15:
        put(ch(["ugvf %d %d" % (b(), b()), "ugvs", "ugpf %d" % b(), "ugps"]))
    elif kind == 16:
        put("ufv %s %d %d" % (h(val()), b(), b()))
    elif kind == 17:
        s = ch(SUF); put("bd %d %d %s %d" % (ri(8, 40), ch([ri(0, 400), ri(0, 360), 4294967295, 359, 360]), sx(s), 1 if ri(0, 3) == 0 else 0))
    elif kind == 18:
        s = ch(SUF); put("bg %d %s %s %d" % (ri(8, 40), h(ang()), sx(s), 1 if ri(0, 3) == 0 else 0))
    elif kind == 19:
        put("%s %d %s" % (ch(["ad", "vad"]), ri(8, 40), h(ch([ang(), random.uniform(-180, 180)]))))
    elif kind == 20:
        n = ch([str(ri(0, 2000)), str(ri(0, 10 ** ri(1, 19))), "1023", "1024", "1048575", "1048576", "1572864", "1073741823", "1073741824", "18446744073709551615",
                "1048064", "1048065", "1024000", "1023999", "1025", "1535", "1536", "10240", "10239", "10752", "10751", "104857", "1073689395"])
        put("bs %d %s %d" % (ri(8, 40), sx(n), b()))
    elif kind == 21:
        put("gr %d %s" % (ri(8, 30), h(ch([val(), 99.95, 99.949999, 100.0, 99.5, 0.05, -0.05, -99.95, 1e10, float('inf'), float('-inf'), 999.5, 10.25, 10.35]))))
    elif kind == 22:
        put("hc %d %d %d %d" % (ri(7, 20), ri(0, 255), ri(0, 255), ri(0, 255)))
    elif kind == 23:
        s = ch(["#123456", "123456", "#12345", "#GGGGGG", "", "#", "#1234567", "# 123456", "#0x1234", "#abcdef", "#ABCDEF", "#00000g", "#0x12345", "0x123456",
                "#fffffff", "#ffffff", "#1234", "#12", "#1", "#-12345", "#+12345", "#1234zz", "#12 456", "#123456 ", "# 12345", "#\t12345", "#0x", "#0X1234",
                "#" + "".join(ch("0123456789abcdefABCDEF") for _ in range(ri(0, 8))), "#100000000", "#ffffffffffffffffff", "#1000000", "#1ffffff"])
        put("ph " + sx(s))
    elif kind == 24:
        put("igc %d %d %d %d %s %d" % (ri(0, 70000), ri(0, 35), ri(0, 35), ri(33, 126), sx("".join(ch("ABCXYZ0123789") for _ in range(3))), ri(0, 35)))
    elif kind == 25:
        put("igcl %d %d %d %s %s %d" % (ri(0, 70000), ri(0, 300), ri(0, 300), sx("".join(ch("ABCXYZ") for _ in range(3))), sx("".join(ch("0123456789ABC") for _ in range(3))),
                                        ch([ri(0, 100), ri(0, 4294967295)])))
    elif kind == 26:
        put("lt %s %d" % (h(ch([val(), float(ri(0, 200000)), ri(0, 200000) + 0.5, 86399.5, 86399.999, 59.5, -1.5, 3599.5, random.uniform(0, 1e6)])), ri(-2000, 2000)))
    elif kind == 27:
        put(ch(["isod %d %d %d" % (ri(0, 70000), ri(0, 300), ri(0, 300)), "isodt " + bdt(), "isot %d" % ch([ri(-10 ** 9, 10 ** 10), ri(0, 4000000000), 0, -1, 86399, 951782400])]))
    elif kind == 28:
        put("%s %s" % (ch(["ftm", "ftl"]), h(ch([val() * 100, float(ri(-100000, 100000)), ri(0, 100000) + 0.5, ri(0, 86399) + 0.9999, 59.5, 59.9999, 3599.9999,
                                                  86399.9999, 86399.99999, -0.5, -0.9, 0.9999, 1e6 + 0.5, random.uniform(0, 100000), random.uniform(-100000, 100000)]))))
    elif kind == 29:
        put("%s %d" % (ch(["fsh", "ft2"]), ch([ri(-10 ** 6, 10 ** 6), ri(0, 86400), 59, 60, 3599, 3600, -59, -60, -3600, 86399, 86400, 359999, 360000, 3599999, 10 ** 9, -10 ** 9])))
    elif kind == 30:
        put("fts %d %d %s" % (ch([ri(-10 ** 7, 10 ** 7), 86405, 90005, 3605, 86700, 86707, -86405, ri(0, 100), 59, 60, 61, 3599, 3600, 86399, 86400, 31 * 86400, 86400 * 365, 86400 * 366, ri(0, 10 ** 9)]), ri(1, 4), sx(ch([" ", ", ", "-", "", "  "]))))
    elif kind == 31:
        put("%s %d %d %s" % (ch(["lon", "lat"]), ri(1, 40), ri(0, 4), h(ang())))
    elif kind == 32:
        put("gp %d %d %d %s %s" % (ri(0, 60), ri(0, 4), ch([32, 44, 47, 59, 0x41, 1]), h(ang()), h(lat())))
    elif kind == 33:
        put("%s %d %s" % (ch(["ulon", "ulat"]), ri(1, 40), h(ang())))
    elif kind == 34:
        put("ugp %d %d %s %s" % (ri(1, 60), ch([32, 44, 47, 59]), h(ang()), h(lat())))
    elif kind == 35:
        put("%s %s" % (ch(["nl", "nlo", "nv"]), h(ch([ang(), random.uniform(-180, 180)]))))
    elif kind == 36:
        put("%s %s" % (ch(["nt", "nd"]), bdt()))
    elif kind == 38:
        put("ac %d" % ch([ri(0, 255), ri(0, 50)]))
    elif kind == 39:
        put("aco %d %d" % (ri(0, 46), ri(0, 46)))
    elif kind == 40:
        put("aal " + alt())
    elif kind == 41:
        put("aas %s %d" % (alt(), b()))
def nmea():
    ids = [ch([0, ri(1, 50), ri(-3, 300)]) for _ in range(12)]
    f = [str(int(ri(0, 3) > 0)), str(int(ri(0, 3) > 0)), h(ang() if ri(0, 1) else random.uniform(-180, 180)), h(lat()),
         h(ch([val(), random.uniform(0, 80), 0.0, 51.4444, 0.514444 * 3.5])), h(ch([ang(), random.uniform(0, 360)])), h(ch([ang(), random.uniform(-30, 30), 0.0])), str(b()),
         bdt(), str(ch([ri(0, 300), ri(0, 9)])), str(ri(-3, 40)), str(b()), " ".join(map(str, ids)), str(b()),
         h(ch([abs(val()), random.uniform(0, 30), -1.0, 0.95, 1.05, 2.25])), h(ch([abs(val()), random.uniform(0, 30), -1.0, 1.25])), h(ch([random.uniform(0, 30), -1.0, 0.05, 99.95])),
         h(ch([val(), random.uniform(-500, 9000), 1234.5675, 0.0005, -0.0005])), str(b()), h(ch([val(), random.uniform(-500, 9000), 0.5, 1.5, -0.5, 2.5])), str(b()),
         str(ch([256, 1024, ri(0, 400), ri(0, 60), 1, 2, 20]))]
    put("nmea " + " ".join(f))
total = N * 5
# Durchlauf 1: jede Art mehrfach (damit jeder Befehl sicher vorkommt)
for rep in range(6):
    put("ucfg " + " ".join(map(str, cfg()))); ucf()
    for k in range(42):
        if k == 37: nmea()
        else: one(k)
while len(out) < total:
    if ri(0, 6) == 0:
        put("ucfg " + " ".join(map(str, cfg()))); ucf()
    k = ri(0, 41)
    if k == 37: nmea()
    else: one(k)
print("\n".join(out))
