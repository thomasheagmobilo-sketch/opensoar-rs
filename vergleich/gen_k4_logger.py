#!/usr/bin/env python3
# Erzeugt Szenarien (je Zeile: Befehle durch Leerzeichen, Felder durch ':') fuer drv_k4_logger.
# Textargumente = Hex der Bytes ("-" = leer), Doubles = Hex der Bits. Aufruf: gen_k4_logger.py [anzahl] > eingaben.txt
import random, struct, sys, os
random.seed(int(os.environ.get("SEED", "11")))
N = int(sys.argv[1]) if len(sys.argv) > 1 else 2000
h = lambda x: struct.pack('>d', x).hex()
def tx(b):
    if isinstance(b, str): b = b.encode('utf-8')
    return b.hex() if b else "-"
ri = random.randint; r = random.uniform; ch = random.choice

def lat_val():
    return ch([r(-89.99999, 89.99999), r(-89.99999, 89.99999), 0.0, -0.0, 89.99999999, -89.99999999, 12.99999999, -1e-9, 1e-9, 59.999991/60, r(-90, 90), 7.9999999, 50.0083333])
def lon_val():
    return ch([r(-179.99999, 179.99999), r(-179.99999, 179.99999), 0.0, -0.0, 179.99999999, -179.99999999, 12.999999999, -1e-9, 1e-9, r(-180, 180), 9.9999999, -0.0166666])
def alt():
    return ch([r(-500, 9000), r(-500, 9000), r(-2000, 12000), r(-30000, 150000), -0.4, -0.5, -0.6, -1.0, -9.5, 0.4, 0.5, 99999.4, 99999.6, 100000.0, -9999.5, -10000.0, -1e-9])

def nmea(t, date, o=None):
    """34 Felder: 30 wie gen_igc + alive, real, time(hex), sat_ids_avail"""
    o = o or {}
    y, mo, d = date
    sod = int(t) % 86400
    hh, mi, ss = sod // 3600, sod % 3600 // 60, sod % 60
    f = []
    f.append(str(ch([0, 1, 1, 1, 2, 2, 3, 4, 5, 6, 7, 8, 255, 256])))
    f.append(str(ch([ri(0, 12), ri(3, 12), 2, 3, 0])))
    f.append(str(ch([1, 1, 1, 0])))
    f.append(h(ch([r(0, 20), r(0, 5), -1.0, 0.0, 99.9, 1.0, 0.95, 9.99])))
    f.append(str(o.get("loc", ch([1, 1, 1, 0]))))
    f.append(h(lat_val())); f.append(h(lon_val()))
    f.append(str(ri(0, 1))); f.append(h(r(0, 359.99)))
    f.append(str(ri(0, 1))); f.append(h(r(0, 80)))
    f.append(str(ri(0, 1))); f.append(h(r(0, 80))); f.append(h(r(0, 80)))
    f.append(str(ch([1, 1, 0]))); f.append(h(alt()))
    f.append(str(ch([1, 0, 0, 1]))); f.append(h(alt()))
    f.append(str(ch([1, 0, 1, 0, 0]))); f.append(h(alt()))
    f.append(str(ch([1, 1, 1, 1, 0])))
    f += [str(y), str(mo), str(d), str(hh), str(mi), str(ss)]
    f.append(str(ri(0, 1))); f.append(str(ch([ri(0, 999), ri(0, 70000)])))
    f.append(",".join(str(ch([ri(1, 99), ri(1, 99), 0, 100, 193, -5])) for _ in range(12)))
    f.append(str(o.get("alive", ch([1, 1, 1, 1, 0]))))
    f.append(str(o.get("real", ch([1, 1, 1, 0]))))
    f.append(h(float(t) if o.get("tfrac") is None else t + o["tfrac"]))
    f.append(str(ch([1, 1, 0])))
    if o.get("stable") is not None:
        # feste Signallage und feste Satelliten-IDs: F-Record-Takt prueft nur noch die Zeit
        f[1] = str(o["stable"]); f[2] = "1"; f[29] = "1,2,3,4,5,6,7,8,9,10,11,12"; f[33] = "1"
    return f

def rt(maxlen):
    pool = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789 -_.äö"
    s = "".join(ch(pool) for _ in range(ri(0, maxlen)))
    b = s.encode()
    return b

DATES = [(2024, 6, 15), (2024, 2, 29), (2023, 12, 31), (1999, 1, 1), (2025, 1, 31), (2100, 7, 4), (2024, 11, 5), (0, 0, 0), (1700, 1, 1), (2501, 5, 5)]
IDS = [b"", b"XYZ", b"ab", b"A1B2C3", b"+-%", b"Q", b"abc", b"1x", b"\xe4\xf6\xfc", b"Z9", b"  ", b"ab c"]
ASSET = [b"", b"ABC", b"d3", b"123456", b"!@#", b"g-1", b"xyzzy"]
DRV = [b"", b"LX", b"Vega", b"CAI 302", b"Flarm"]

def decl():
    n = ch([0, 0, 1, 2, 3, 5])
    s = [tx(rt(30)), tx(rt(12)), tx(rt(20)), tx(rt(10)), tx(rt(6)), str(n)]
    for _ in range(n):
        s += [tx(rt(14)), h(lat_val()), h(lon_val())]
    return s

def start_op(t, date, o):
    port = ch([0, 1, 2, 3, 4, 5, 10, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 25])
    f = nmea(t, date, o)
    f += [tx(ch(IDS)), tx(ch(ASSET)), str(port), tx(ch(DRV)), str(ch([0, 0, 1]))]
    return ch(["start", "start", "gstart"]) + ":" + ":".join(f + decl())

def scenario():
    date = ch(DATES)
    t = ch([ri(0, 80000), 86395, 86399, 0, ri(0, 86000), 43200])
    ops = []
    kind = ri(0, 9)
    ids_used = IDS
    for i in range(ri(2, 26)):
        r0 = ri(0, 19)
        step = ch([0.2, 1, 1, 1, 1, 5, 30, 100, 300, 600, 1.5, -3])
        t = max(0, t + step)
        if r0 < 9:
            ops.append("pt:" + ":".join(nmea(t, date, {"tfrac": ch([0.0, 0.25])} if ri(0, 5) == 0 else None)))
        elif r0 < 11:
            ops.append("ev:" + ":".join(nmea(t, date)) + ":" + tx(rt(22)[:22]))
        elif r0 < 12:
            ops.append(ch(["sta", "fin", "pev"]) + ":" + ":".join(nmea(t, date)) if ri(0, 2) == 0 else "note:" + tx(rt(40)))
        elif r0 < 15:
            ops.append(start_op(t, date, None))
        elif r0 < 16:
            ops.append("stop:" + ":".join(nmea(t, date)))
        elif r0 < 17:
            ops.append("clear")
        elif r0 < 18:
            ops.append("touch:" + tx(("<TODAY>-XCS-%s-01.igc" % "XYZ")))
        else:
            ops.append("pt:" + ":".join(nmea(t, date, {"loc": 1, "alive": 1, "real": ch([1, 0])})))
    if kind == 0:
        # Zaehler: alle 98 Namen belegen (Datum wie Start, Kennung XYZ)
        y, mo, d = date
        n = ch([1, 2, 97, 98, 99])
        pre = []
        for i in range(1, n + 1):
            nm = "%04d-%02d-%02d-XCS-XYZ-%02d.igc" % (y, mo, d, i) if y >= 1800 and 1 <= mo <= 12 else "<TODAY>-XCS-XYZ-%02d.igc" % i
            pre.append("touch:" + tx(nm))
        s = ch([ch(ids_used), b"XYZ"])
        f = nmea(t, date, {"loc": 1, "alive": 1, "real": 1}) + [tx(b"XYZ"), "-", "0", "-", "0", "-", "-", "-", "-", "-", "0"]
        ops = pre + ["start:" + ":".join(f)] + ops[:4]
    if kind == 1:
        # Vorstart-Puffer laeuft ueber (>60 Punkte vor dem Start), danach Start und weitere Punkte
        extra = ["pt:" + ":".join(nmea(t + i, date, {"loc": 1, "alive": 1, "real": 1})) for i in range(ri(58, 130))]
        ops = extra + [start_op(t + 200, date, None), "pt:" + ":".join(nmea(t + 201, date, {"loc": 1, "alive": 1, "real": 1}))]
    if kind == 3:
        # F-Record-Takt: gleichbleibende Signallage, Abstaende um 270 s (gut) bzw. 30 s (schlecht) herum
        good = ri(0, 1) == 0
        base = 270 if good else 30
        o = {"loc": 1, "alive": 1, "real": 1, "stable": 8 if good else 2}
        t = ri(0, 40000)
        ops = [start_op(t, date, o)]
        for _ in range(ri(4, 9)):
            t += base + ch([-1, 0, 0, 1, 0])
            ops.append("pt:" + ":".join(nmea(t, date, o)))
    if kind == 2:
        # Anlegen der Datei schlaegt fehl: "logs" ist eine regulaere Datei
        ops = ["block"] + ops
    return " ".join(ops)

for _ in range(N):
    print(scenario())
