#!/usr/bin/env python3
# Erzeugt Testeingaben fuer drv_k19_rasp (Weather/Rasp/RaspCache.cpp: SetTime/GetTime/Reload/IsInside/GetMapName/GetMapLabel,
# Weather/Rasp/Configured.cpp: Pfadwahl). Aufruf: gen_k19_rasp.py [anzahl] > eingaben.txt.
#   rc NAMEN BAD PARAM OPS   OPS: sH:M SetTime, rH:M Reload, z0/z1 Zip fehlt, iLON:LAT IsInside (Zehntelgrad), g GetTime
#   cfg PROFIL NAMEN FEHLT   PROFIL N = Profilpfad nicht gesetzt, sonst Hex ("-" = leerer Pfad)
# Erzwungen: unplausible Zeiten (Stunde 24..255, Minute 60..255), Zeit 00:00 (= "jetzt"), Zeiten an Viertelstundengrenzen,
# leere Namensliste, lueckenhafte Zeitreihen (naechste Zeit vorwaerts/rueckwaerts), kaputte Karten (Ausnahme beim Laden),
# fehlende Zip-Datei beim Nachladen, wiederholtes Nachladen mit gleicher Zeit, Punkte auf den Kartenraendern.
import random, os, sys
random.seed(int(os.environ.get("SEED", "19")))
N = int(sys.argv[1]) if len(sys.argv) > 1 else 2000
ri = random.randint
ch = random.choice

def tx(b):
    if isinstance(b, str):
        b = b.encode('latin-1', 'replace')
    return bytes(b).hex() if b else "-"

DESC = ["wstar", "wstar_bsratio", "blwindspd", "hbl", "dwcrit", "blcloudpct", "sfctemp", "hwcrit", "wblmaxmin", "blcwbase", "eigener_wert", "zz9"]
def fname(n, t):
    return "%s.curr.%02d%02dlst.d2.jp2" % (n, t // 4, (t % 4) * 15)

def names_list(dicht=False):
    names = []
    for n in random.sample(DESC, ri(0, 4) if ri(0, 7) else ri(5, 10)):
        r = ri(0, 4)
        if dicht or r == 0: ts = list(range(96))
        elif r == 1: ts = sorted(set(ri(0, 95) for _ in range(ri(1, 6))))
        elif r == 2: ts = [ri(0, 95)]
        elif r == 3: ts = [t for t in range(96) if t % 4 == 0 and 24 <= t <= 72]
        else: ts = sorted(set(ri(0, 12) for _ in range(3)) | set(ri(80, 95) for _ in range(3)))
        for t in ts: names.append(fname(n, t))
    if ri(0, 4) == 0: names.append(ch(["x.jp2", ".jp2", "wstar.jp2", "wstar.curr.1200lst.d2.png"]))
    random.shuffle(names)
    if not names: return "-"
    return ",".join(tx(x) for x in names)

def zeit():
    r = ri(0, 9)
    if r == 0: return (0, 0)
    if r == 1: return (ri(24, 255), ri(0, 59))
    if r == 2: return (ri(0, 23), ri(60, 255))
    if r == 3: return (ch([23, 0, 12]), ch([0, 14, 15, 29, 30, 44, 45, 59]))
    return (ri(0, 23), ri(0, 59))

def ops():
    o = []
    for _ in range(ri(1, 9)):
        r = ri(0, 11)
        if r < 3: z = zeit(); o.append("s%d:%d" % z)
        elif r < 7: z = zeit(); o.append("r%d:%d" % z)
        elif r == 7: o.append("z%d" % ri(0, 1))
        elif r == 8: o.append("g")
        else:
            lo = ch([0, 99, 100, -1, 50, 95, -100, 1800, 5, 0, 99]); la = ch([400, 499, 500, 399, 450, 420, 0, 900, -900, 400, 499])
            o.append("i%d:%d" % (lo, la))
        if ri(0, 3) == 0: o.append("i%d:%d" % (ri(-20, 120), ri(380, 520)))
    # Nachladen mit gleicher Zeit zweimal hintereinander
    if ri(0, 4) == 0 and any(x[0] == "r" for x in o):
        i = max(j for j, x in enumerate(o) if x[0] == "r"); o.insert(i + 1, o[i])
    o.append("g"); o.append("i%d:%d" % (ch([0, 50]), ch([400, 450])))
    return ",".join(o)

def gen_rc():
    names = names_list(dicht=ri(0, 3) == 0)
    bad = "-" if ri(0, 2) else ",".join(str(ri(0, 95)) for _ in range(ri(1, 8)))
    if bad != "-" and ri(0, 2) == 0: bad = ",".join(str(t) for t in range(0, 96, 4)) + "," + bad
    return "rc %s %s %d %s" % (names, bad, ri(0, 40), ops())

def gen_cfg():
    prof = ch(["N", "N", tx("/data/rasp.zip"), tx("/sdcard/XCSoarData/rasp.dat"), "-", tx("rasp.dat"), tx("C:\\x\\rasp.dat"), tx("/a b/%s"),
               tx("/p/" + "q" * ri(260, 400)), tx("/p/\xe4\xf6")])
    return "cfg %s %s %d" % (prof, names_list(), 1 if ri(0, 6) == 0 else 0)

print("\n".join(gen_cfg() if i % 5 == 4 else gen_rc() for i in range(N)))
