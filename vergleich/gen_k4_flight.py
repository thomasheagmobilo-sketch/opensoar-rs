#!/usr/bin/env python3
# Erzeugt Szenarien fuer drv_k4_flight (FlightLogger, FlightParser, NMEALogger, LoggerFRecord, IGC-Dateinamen,
# LoggerSettings, UI-freie Teile von ExternalLogger). Aufruf: gen_k4_flight.py [anzahl] > eingaben.txt
# Je Zeile ein Szenario: Befehle durch Leerzeichen, Felder durch ':'. Text = Hex ("-" = leer), Doubles = Hex der Bits.
import random, struct, sys, os
random.seed(int(os.environ.get("SEED", "11")))
N = int(sys.argv[1]) if len(sys.argv) > 1 else 2000
h = lambda x: struct.pack('>d', x).hex()
def tx(b):
    if isinstance(b, str): b = b.encode('utf-8', 'surrogateescape')
    return b.hex() if b else "-"
ri = random.randint; r = random.uniform; ch = random.choice

DATES = [(2024, 6, 15), (2023, 12, 31), (2024, 2, 29), (2000, 1, 1), (1999, 12, 31), (2025, 1, 1), (1800, 1, 1),
         (1799, 12, 31), (2500, 12, 31), (2501, 1, 1), (0, 0, 0), (2024, 13, 1), (2024, 0, 5), (2024, 6, 31), (1950, 3, 9),
         (2024, 6, 0), (2024, 12, 31)]

def tick(t, date, o):
    y, mo, d = date
    sod = int(t) % 86400
    f = ["tick", str(o.get("replay", 0)), str(o.get("sim", 0)), str(o.get("ta", 1)), str(y), str(mo), str(d),
         str(sod // 3600), str(sod % 3600 // 60), str(sod % 60), h(t), str(o["fly"]), str(o["gnd"])]
    return ":".join(f)

def flight_scn():
    ops = []
    date = ch(DATES[:5] + DATES[:3] + DATES[5:])
    t = ch([0.0, 100.0, 40000.0, 86300.0, r(0, 86400), 1e6])
    if random.random() < 0.15:
        ops.append("seed:" + tx(ch(["old line\n", "2020-01-01T00:00:00 start\n"])))
    if random.random() < 0.1:
        ops.append("badpath")
    # Zustandsfolge: Boden -> fliegen -> Boden
    state = ch(["ground", "ground", "air", "none"])
    for _ in range(ri(2, 40)):
        dt = ch([1.0, 1.0, 1.0, 0.3, 0.5, 0.49999, 0.5000001, 2.0, 5.0, 299.9, 300.0, 300.0001, 301.0, 600.0, -1.0, -400.0, 0.0, r(0, 10)])
        t += dt
        if t < 0: t = 5.0
        if random.random() < 0.3:
            state = ch(["ground", "takeoff", "air", "landing", "none"])
        fly, gnd = {"ground": (0, 1), "takeoff": (1, 1), "air": (1, 0), "landing": (1, 1), "none": (0, 0)}[state]
        o = {"fly": fly, "gnd": gnd}
        if random.random() < 0.06: o["replay"] = 1
        if random.random() < 0.06: o["sim"] = 1
        if random.random() < 0.06: o["ta"] = 0
        dd = date if random.random() < 0.9 else ch(DATES)
        ops.append(tick(t, dd, o))
        if random.random() < 0.04: ops.append("flreset")
        if random.random() < 0.1:
            state = ch(["ground", "takeoff", "air", "landing", "none"])
    return ops

def stamp(dt):
    y, mo, d, hh, mi, ss = dt
    return "%04d-%02d-%02dT%02d:%02d:%02d" % (y, mo, d, hh, mi, ss)

def parse_scn():
    lines = []
    base = [ch([2024, 2023, 2000, 1999]), ri(1, 12), ri(1, 28), ri(0, 23), ri(0, 59), ri(0, 59)]
    cur = list(base)
    for _ in range(ri(1, 14)):
        kind = ch(["start", "landing", "start", "landing", "junk", "nospace", "blank", "partial", "badnum", "extra", "sp"])
        # Zeit vorrücken
        adv = ch([0, 60, 3600, 13 * 3600, 14 * 3600, 14 * 3600 + 1, 15 * 3600, -3600, 86400 * 2, 7200])
        s = cur[3] * 3600 + cur[4] * 60 + cur[5] + adv
        day = cur[2] + (s // 86400)
        s %= 86400
        cur = [cur[0], cur[1], max(1, min(28, day)), s // 3600, s % 3600 // 60, s % 60]
        if kind in ("start", "landing"):
            lines.append(stamp(cur) + " " + kind)
        elif kind == "junk":
            lines.append(ch(["hello world", "x y", "2024-01-01 start", "random", "abc def ghi"]))
        elif kind == "nospace":
            lines.append(stamp(cur) + "start")
        elif kind == "blank":
            lines.append("")
        elif kind == "partial":
            lines.append(ch(["2024-01-01T10:00 start", "2024-01-01T10:00:00", "2024-01-01T10 start", "2024- start", "start"]))
        elif kind == "badnum":
            lines.append(ch(["2024-1-1T1:2:3 start", "+2024-01-01T10:00:00 start", "2024-01-01T10:00:00  start",
                             "20240101T100000 start", "2024-01-01T10:00:00 start ", "2024-01-01T10:00:00 landing\t", "99999-01-01T10:00:00 start",
                             "2024-01-01T10:00:00 Start", "0000-00-00T00:00:00 start", "2024-13-45T25:61:61 landing", " 2024-01-01T10:00:00 start",
                             "2024-01- 1", "2024-01-01T10: 5", "2024-01-01T10:00: 5", "2024-01-01T 1", "2024- 1", "2024-01-01T10:00:00", "2024 ", "2024-01-ab start", "2024-01-01Tab start", "2024-01-01T10:xx start", "2024-01-01T10:00:xx start"]))
        elif kind == "extra":
            lines.append(stamp(cur) + " " + kind + " more")
        else:
            lines.append(stamp(cur) + "  landing")
    sep = ch(["\n", "\n", "\n", "\r\n"])
    text = sep.join(lines) + ch(["", sep, sep + sep, ""])
    return ["parse:" + tx(text)]

def igc_text():
    kind = ri(0, 7)
    mf = "".join(ch("ABCXYZ") for _ in range(3))
    idd = "".join(ch("ABC123xyz") for _ in range(3))
    a = "A" + mf + idd + ch(["", "FLIGHT:1", "FLIGHTID", "x"])
    dd = ch(["HFDTE230919", "HFDTEDATE:230919,01", "HFDTE010100", "HFDTE311299", "HFDTE000000", "HFDTE", "HFDTE1", "HFDTE999999",
             "HFDTEDATE:010250", "HFDTE290224", "HFDTE31024", "XXDTE010203"])
    return ch([
        a + "\r\n" + dd + "\r\n" + "B1101355206343N00006198WA0058700558\r\n",
        a + "\n" + dd + "\n",
        a + "\n",
        "",
        a + "\n" + "garbage\n",
        "\n" + dd + "\n",
        a[:4] + "\n" + dd,
        "A" + "\n" + dd + "\n",
    ][kind:kind + 1] if kind < 8 else [a])

def meta_scn():
    ops = []
    for _ in range(ri(1, 3)):
        c = "meta:" + (ch(["x", tx(igc_text()), tx(igc_text()), tx(igc_text())]))
        if random.random() < 0.3:
            d = ch(DATES[:5])
            c += ":%d:%d:%d" % d
        ops.append(c)
    return ops

def flist_scn():
    ops = []
    ds = [ch(DATES[:3]) for _ in range(3)]
    for _ in range(ri(1, 8) if random.random() < 0.9 else ri(120, 135)):
        d = ch(ds)
        ops.append("fadd:%d:%d:%d:%d:%d:%d:%d:%d:%d" % (d + (ri(0, 23), ri(0, 59), ri(0, 59), ri(0, 23), ri(0, 59), ri(0, 59))))
    ops.append("fnum")
    return ops

def name_scn():
    ops = []
    for _ in range(ri(1, 5)):
        d = (ch([2024, 2020, 2009, 1999, 0, 2035, 12345]), ch([ri(0, 35), ri(1, 12), 0, 1, 9, 10, 35]), ch([ri(0, 35), ri(1, 31), 0, 1, 9, 10, 35]))
        n = ch([ri(0, 35), 1, 9, 10, 35, 0, 36 if False else 35])
        idd = "".join(ch("ABC123xyz-_") for _ in range(3))
        mf = "".join(ch("ABCXYZ") for _ in range(3))
        mc = ord(ch("ABCXYZwQ"))
        nl = ch([n, ri(0, 99999), 99, 100, 1000])
        ops.append("name:%d:%d:%d:%d:%s:%s:%d" % (d + (mc, tx(idd), tx(mf), n)))
        ops.append("name:%d:%d:%d:%d:%s:%s:%d" % (d + (mc, tx(idd), tx(mf), n)))
        if random.random() < 0.5:
            ops[-1] = "name:%d:%d:%d:%d:%s:%s:%d" % (d + (mc, tx(idd), tx(mf), nl if nl <= 35 else n))
    return ops

def fr_scn():
    ops = []
    t = ch([0.0, 100.0, 5000.0, 86000.0])
    for _ in range(ri(1, 30)):
        if random.random() < 0.08: ops.append("fr")
        t += ch([1.0, 1.0, 5.0, 30.0, 29.999, 30.0001, 31.0, 100.0, 269.9, 270.0, 270.1, 271.0, 600.0, -5.0, 0.0])
        avail = ch([1, 1, 0])
        used_av = ch([1, 1, 1, 0])
        used = ch([0, 2, 3, 4, 12, ri(0, 12)])
        ids = ch(["1,2,3", "1,2,3", "4,5,6,7", "0", "1,2,3,4,5,6,7,8,9,10,11,12", ""])
        ids = ids if ids else "0"
        ops.append("fu:%d:%d:%d:%s:%s:%d" % (avail, used_av, used, ids, h(t), ch([0, 0, 0, 1])))
    return ops

def nmea_scn():
    ops = []
    if random.random() < 0.3: ops.append("nlog:" + tx("early"))
    if random.random() < 0.25: ops.append("block")
    for _ in range(ri(1, 10)):
        k = ri(0, 6)
        if k == 0: ops.append("nenable")
        elif k == 1: ops.append("ntoggle")
        else:
            s = ch(["$GPRMC,1,2,3*00", "", "a" * 200, "zeile", "$GPGGA", "ä\xff".encode('latin-1').decode('latin-1'), "tab\there"])
            ops.append("nlog:" + tx(s.encode('latin-1', 'replace')))
    return ops

def misc_scn():
    return ["defaults"]

KINDS = [flight_scn] * 6 + [parse_scn] * 6 + [fr_scn] * 3 + [name_scn] * 3 + [meta_scn] * 3 + [flist_scn] * 2 + [nmea_scn] * 2 + [misc_scn]
for _ in range(N):
    ops = []
    k = ch(KINDS)
    ops += k()
    if random.random() < 0.08:
        ops += ch(KINDS)()
    print(" ".join(ops) if ops else "defaults")
