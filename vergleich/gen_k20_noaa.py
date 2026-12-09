#!/usr/bin/env python3
# Erzeugt Testeingaben fuer drv_k20_noaa (NOAAUpdater/NOAADownloader/NOAAGlue, Welle k20). Zeilenaufbau siehe drv_k20_noaa.cpp.
import random, sys, os, time
random.seed(int(os.environ.get("SEED", "20")))
N = int(sys.argv[1]) if len(sys.argv) > 1 else 2000
ri = random.randint; ch = random.choice; rr = random.random
hx = lambda b: b.hex() if b else "-"

CODES = ["EDDL", "EDDF", "LOWI", "LSZH", "KJFK", "EGLL", "LFPG", "0000", "ZZZ9", "EDDM", "EDDB", "ETNS"]
NAMES = ["Duesseldorf, Germany", "Frankfurt/Main, Germany", "Innsbruck, Austria", "Zurich-Kloten, Switzerland", "Kennedy Airport, NY, United States", "London Heathrow Airport, United Kingdom", "Aéroport Paris, France", ""]

def gm(t): return time.gmtime(t)
def decoded_stamp(t, mode):
    g = gm(t)
    y, mo, d, h, mi = g.tm_year, g.tm_mon, g.tm_mday, g.tm_hour, g.tm_min
    r = rr()
    if mode == "bad" and r < .5:
        k = ri(0, 7)
        if k == 0: mo = ch([0, 13, 99, 255, 256, 300])
        elif k == 1: d = ch([0, 32, 99, 255, 257])
        elif k == 2: y = y + 65536
        elif k == 7: return ch(["2024.x.01 1200", "2024.01.x 1200", "2024.99999999999999999999999.01 1200", "2024.01.99999999999999999999999 1200"])
        elif k == 3: h, mi = ch([(25, 0), (99, 99), (0, 61), (300, 5)])
        elif k == 4: y = ch([1800, 2200, 1999, 100 + 65536])
        elif k == 5: return ch([" 2024.01.01 1200", "+2024.1.1 1200", "-2024.01.01 1200", "2024-01-01 1200", "2024.01.01", "2024.01.01 ", "2024.01. 1200", ".01.01 1200", "2024.01.01 x", "2024.x.01 1200", "2024.01.x 1200", "2024.99999999999999999999999.01 1200", "", "2024.01.01  1200", "2024.01.01\t1200"])
        else: return "x"
    s = ch(["%d.%02d.%02d %02d%02d", "%d.%d.%d %d%02d", "%d.%02d.%02d %d%02d"]) % (y, mo, d, h, mi)
    return s

def taf_stamp(t, mode):
    g = gm(t)
    y, mo, d, h, mi = g.tm_year, g.tm_mon, g.tm_mday, g.tm_hour, g.tm_min
    if mode == "bad" and rr() < .15:
        return ch(["2024/x/01 12:27", "2024/01/x 12:27", "2024/01/01 12:", "2024/99999999999999999999999/01 12:27", "2024/01/99999999999999999999999 12:27", "2024/-1/01 12:27", "2024/01/-1 12:27", "2024/01/01 -1:-5"])
    if mode == "bad" and rr() < .5:
        k = ri(0, 7)
        if k == 0: mo = ch([0, 13, 99, 256])
        elif k == 1: d = ch([0, 32, 99, 257])
        elif k == 2: y = y + 65536
        elif k == 3: h = ch([24, 25, 99, 300])
        elif k == 4: mi = ch([60, 99, 1000])
        elif k == 5: return ch(["2024/01/01 12:27x", "2024/01/01 12:", "2024/01/01 :27", "2024-01-01 12:27", "2024/01/01  12:27", " 2024/01/01 12:27", "+2024/1/1 1:2", "-1/01/01 12:27", "x", "", "2024/01 12:27", "2024/x/01 12:27", "2024/01/x 12:27", "2024/99999999999999999999999/01 12:27", "2024/01/01 12:27:59", "2024/01/01\t12:27"])
        elif k == 6: return ch(["2024/x/01 12:27", "2024/01/x 12:27", "2024/01/01 12:", "2024/01/01 12:x", "2024/99999999999999999999999/01 12:27", "2024/01/99999999999999999999999 12:27"])
        else: return "99999999999/1/1 1:1"
    return ch(["%d/%02d/%02d %02d:%02d", "%d/%d/%d %d:%d"]) % (y, mo, d, h, mi)

def ob_line():
    k = ri(0, 7)
    stn = ch(CODES)
    wind = ch(["22009KT", "00000KT", "VRB03KT", "27015G30KT", "36010MPS", "", "250/10"])
    vis = ch(["9999", "CAVOK", "4000", "0800", "10SM", "", "9999 -RA"])
    cl = ch(["FEW035 BKN038", "SCT040", "OVC008", "NSC", "CLR", ""])
    tmp = ch(["16/11", "M03/M05", "00/00", "25/", "//", "12/08"])
    q = ch(["Q1023", "A3021", "Q0950", "Q", ""])
    s = "%s %02d%02d%02dZ %s %s %s %s %s" % (stn, ri(1, 31), ri(0, 23), ri(0, 59), wind, vis, cl, tmp, q)
    if k == 0: s = ch(["", "garbage", "METAR", stn, stn + " 123"])
    return s + ch(["", "   ", " NOSIG", "\r", " \t "])

def metar_body(t, mode):
    name = ch(NAMES)
    stn = ch(CODES)
    head = "%s (%s) %s %s %dM" % (name, stn, ch(["51-18N 006-46E", "51-18N", "47-15N 011-20E", "00-00S 000-00W", "x"]), "", ri(0, 4000))
    l2 = "Sep 20, 2011 - 03:50 PM EDT / %s UTC" % decoded_stamp(t, mode)
    mid = ["Wind: from the SW (220 degrees) at 10 MPH (9 KT):0", "Visibility: greater than 7 mile(s):0", "Sky conditions: mostly cloudy",
           "Temperature: 60 F (16 C)", "Dew Point: 51 F (11 C)", "Relative Humidity: 72%", "Pressure (altimeter): 30.21 in. Hg (1023 hPa)"]
    random.shuffle(mid)
    mid = mid[:ri(0, 7)]
    ob = "ob: " + ob_line() if rr() < .9 else "ob:" + ob_line()
    lines = [head, l2] + mid + [ob, "cycle: 20"]
    sep = ch(["\n", "\n", "\n", "\r\n"])
    s = sep.join(lines) + ch(["\n", "", "\r\n", "\n\n  \n"])
    b = s.encode("latin-1", "replace") if rr() < .3 else s.encode("utf-8")
    if mode == "bad" or rr() < .25:
        k = ri(0, 14)
        if k == 0: b = b.replace(b"/", b"", 1)
        elif k == 1: b = b.replace(b"\nob:", b" ob:")
        elif k == 2: b = b.split(b"\n", 1)[0]
        elif k == 3: b = b[:ri(0, len(b))]
        elif k == 4: b = b.replace(b"\n", b"\x00", 1) if rr() < .5 else b[:ri(0, len(b))] + b"\x00" + b[ri(0, len(b)):]
        elif k == 5: b = b + bytes(ri(128, 255) for _ in range(ri(1, 40)))
        elif k == 6: b = b + b"x" * ri(900, 2400)
        elif k == 7: b = b.replace(b"ob:", b"ob:" + b"A" * ri(1000, 1300))
        elif k == 8: b = b"\n" + b
        elif k == 9: b = b""
        elif k == 10: b = b.replace(b"ob:", b"ob:" + bytes([0xe4, 0xf6, 0xfc, 0x20, 0x20]))
        elif k == 11: b = b.replace(b"\nob:", b"\nob:\x00")
        elif k == 12: b = b.replace(b"\nob:", b"\nob:   \n")
        elif k == 13: b = b + b"\x00" * ri(1, 5) + b"junk"
        else: b = b.replace(b"\n", b"\x01\x02\n", 1)
    return b

def taf_body(t, mode):
    stn = ch(CODES)
    first = taf_stamp(t, mode)
    body = ["TAF %s 011100Z 0112/0218 32010KT 9999 SCT040" % stn, "      TEMPO 0112/0119 4000 SHRA SCT030CB PROB30", "      BECMG 0210/0213 31010KT"]
    body = body[:ri(0, 3)]
    s = first + ch(["\n", "\n", "\r\n", " junk\n", ""]) + "\n".join(body) + ch(["", "\n", "   \n\n", " \t\r\n"])
    b = s.encode("utf-8") if rr() < .8 else s.encode("latin-1", "replace")
    if mode == "bad" or rr() < .25:
        k = ri(0, 7)
        if k == 0: b = first.encode()
        elif k == 1: b = first.encode() + b"\n"
        elif k == 2: b = b + bytes(ri(128, 255) for _ in range(ri(1, 20)))
        elif k == 3: b = b + b"y" * ri(900, 2400)
        elif k == 4: b = b[:ri(0, len(b))]
        elif k == 5: b = b.replace(b"\n", b"\n\x00", 1)
        elif k == 6: b = b + b"\n" + b"z" * ri(1020, 1030)
        else: b = b""
    return b

def stamp_for(now, kind):
    lim = 86400 if kind == "m" else 172800
    r = rr()
    if r < .55: return now - ri(0, lim - 1)
    if r < .65: return now - lim
    if r < .72: return now - lim - 1
    if r < .8: return now - lim - ri(2, 400000)
    if r < .9: return now + ri(1, 100000)
    if r < .95: return now - 7 * 86400
    return now

def profile_str():
    r = rr()
    if r < .1: return None
    if r < .17: return b""
    k = ri(0, 7)
    n = ri(0, 8) if rr() < .9 else ri(12, 40)
    codes = [ch(CODES) for _ in range(n)]
    if k == 0: s = ",".join(codes)
    elif k == 1: s = ",".join(codes) + ","
    elif k == 2: s = ",".join(c if rr() < .8 else ch(["EDD", "EDDLX", "eddl", "ED L", "EDD-", "", " EDDL", "EDDL ", "ÄDDL", "ED\x00L"]) for c in codes) + ","
    elif k == 3: s = ",,".join(codes)
    elif k == 4: s = ",".join(codes) + ",EDD"
    elif k == 5: s = "," + ",".join(codes)
    elif k == 6: s = ",".join(codes) + ",\x00EDDL,"
    else: s = "".join(codes)
    return s.encode("latin-1", "replace")

def line():
    now = ri(1_700_000_000, 1_800_000_000) if rr() < .85 else ch([0, 86400 * 400, 2_000_000_000, 4_000_000_000, 1_000_000_000])
    prof = profile_str()
    ops = []
    known = []
    def newnet(code=None, kinds="mt"):
        code = code or ch(CODES)
        known.append(code)
        for kd in kinds:
            if rr() < .1: ops.append("net %s %s fail -" % (kd, hx(code.encode())))
            else:
                st = stamp_for(now, kd)
                mode = ch(["ok", "ok", "bad"])
                body = metar_body(st, mode) if kd == "m" else taf_body(st, mode)
                ops.append("net %s %s ok %s" % (kd, hx(code.encode()), hx(body)))
    n_extra = ri(2, 9)
    for _ in range(n_extra):
        r = rr()
        if r < .25: newnet(None, ch(["m", "t", "mt", "mt"]))
        elif r < .4: ops.append("load")
        elif r < .5: ops.append("loads " + hx(profile_str() or b""))
        elif r < .58: ops.append("save")
        elif r < .66:
            c = ch(CODES + ["ABC", "ABCDE"]); ops.append("add " + hx(c.encode()))
        elif r < .8: ops.append("upd %d" % ri(0, 7))
        else: ops.append("updall")
    if rr() < .6: ops.insert(0, "load")
    if rr() < .5: ops.append("updall")
    return "noaa %d %s %d %s" % (now, "N" if prof is None else hx(prof), len(ops), " ".join(ops))

print("\n".join(line() for _ in range(N)))
