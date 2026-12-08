#!/usr/bin/env python3
# Generator k23_task: InfoBoxes/Content/Task.cpp. Aufruf: gen_k23_task.py <n> [seed]
# Jede Zeile setzt den vollstaendigen Zustand (Task-Statistik, Wegpunkt, Zeiten); beide Treiber bauen daraus dieselbe Eingabe.
import os, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from k23_gen import *

FNS = ["bearing", "bdiff", "radial", "nextwp", "ndist", "ndistnom", "nete", "neta", "nalt", "nalt0", "nreq", "narr", "ngr",
       "fdist", "fete", "feta", "falt", "falt0", "freq", "tspd", "tspda", "tspdi", "tspdh", "tspde", "fgr", "aatt", "aatdt",
       "aatd", "aatdmax", "aatdmin", "aats", "aatsmax", "aatsmin", "tumh", "nevmg", "navmg", "fevmg", "ceff", "sopen",
       "sopena", "narrow", "etaaat"]
NAMES = ["", "A", "Mueggelsee", "Brocken", "WP 12345678901234567890123456789", "Flugplatz-Weser-Ems-Nord-Sued-Ost-West-X", "ab" * 16, "Überlingen"]
COMMENTS = ["", "Tower", "Gras 08/26", "x" * 31, "x" * 32, "x" * 40, "ASW 12.5 äö"]

def b8(s):
    """Zeichenfolge als vier 64-Bit-Woerter (little endian), hoechstens 32 Byte"""
    d = s.encode("utf-8")[:32].ljust(32, b"\0")
    return [int.from_bytes(d[8 * i:8 * i + 8], "little") for i in range(4)]

def make(r):
    fn = r.choice(FNS + ["sopen"] * 4 + ["sopena"] * 2)
    def f(sc):                       # endlich, gemischt
        return num(r, sc, nonfinite=False)
    def pos(sc):                     # meist positiv
        return abs(f(sc))
    def dist():                      # Strecke in m; -1 = undefiniert
        return r.choice([-1.0, -1.0, 0.0, 5.0, 10.0, 10.5, 11.0, 1000.0, 1e5, pos(1e5), pos(1e6), pos(5e4)])
    def dur(sc=4e4):                 # Dauer in s
        return r.choice([-100.0, -1.0, -0.5, 0.0, 0.5, 59.5, 3599.5, 86399.0, 86401.0, pos(sc), pos(3600), r.uniform(-5000, 5000)])
    def spd():
        return r.choice([-1.0, 0.0, 0.1, 5.0, 27.7, 55.5, pos(80), pos(300)])
    def valid():
        return r.choice([0, 1, 1, 1])
    p = []
    def P(k, t, v): p.append((k, (t, v)))
    for pre in ("t", "o"):
        P(pre + ".valid", "b", valid()); P(pre + ".inside", "b", r.choice([0, 1]))
        P(pre + ".finished", "b", r.choice([0, 1])); P(pre + ".targets", "b", valid())
        P(pre + ".dmax", "d", r.choice([-1.0, 0.0, 1e4, pos(2e5), pos(1e6)])); P(pre + ".dmin", "d", r.choice([-1.0, 0.0, 1e4, pos(2e5)]))
        P(pre + ".dmaxt", "d", r.choice([1e5, 2e5, pos(1e6), 3e5, 0.0]))
        P(pre + ".ifast", "d", spd()); P(pre + ".islow", "d", spd())
        P(pre + ".ceff", "d", r.choice([0.0, 0.5, 0.95, 1.0, 1.05, 2.5, pos(3)])); P(pre + ".emc", "d", r.choice([0.0, 0.5, 1.0, 1.5, -1.0, f(5)]))
        P(pre + ".start", "d", r.choice([-1.0, 0.0, 3600.0, pos(8e4)])); P(pre + ".hdur", "d", r.choice([-1.0, 0.0, 3600.0, pos(4000)]))
        P(pre + ".hspeed", "d", spd())
        for e in ("cl", "tot"):
            q = pre + "." + e + "."
            P(q + "vrd", "d", dist()); P(q + "vrb", "d", r.choice([0.0, 90.0, 180.0, 359.9, 360.0, -45.0, r.uniform(-400, 400)]))
            P(q + "trn", "d", dur()); P(q + "trs", "d", dur())
            P(q + "grad", "d", r.choice([-3.0, -0.0, 0.0, 1e-9, 1.0, 20.0, 49.9, 51.0, 1e3, pos(100)]))
            P(q + "remd", "d", dist()); P(q + "effd", "d", dist()); P(q + "effs", "d", spd())
            P(q + "trvd", "d", dist()); P(q + "trvs", "d", spd()); P(q + "pld", "d", dist()); P(q + "pls", "d", spd())
            for g in ("sr", "s0"):
                s = q + g + "."
                P(s + "val", "i", r.choice([0, 0, 0, 1, 2, 3]))
                P(s + "ad", "d", r.choice([-500.0, -0.4, 0.0, 0.4, 250.0, f(3000)])); P(s + "pad", "d", r.choice([-500.0, 0.0, 250.0, f(3000)]))
                P(s + "pmin", "d", pos(2000)); P(s + "ph", "d", pos(3000)); P(s + "hc", "d", r.choice([0.0, 0.0, 10.0, -5.0, pos(500)]))
                P(s + "te", "d", dur(1e4))
    P("track", "d", r.choice([0.0, 90.0, 359.0, r.uniform(-400, 400)])); P("track_av", "b", valid())
    P("lat", "d", r.choice([0.0, 52.5, -33.9, 89.9, r.uniform(-90, 90)])); P("lon", "d", r.choice([0.0, 13.4, 151.2, -179.9, r.uniform(-180, 180)]))
    P("loc_av", "b", valid()); P("baro_av", "b", r.choice([0, 1])); P("gps_av", "b", r.choice([0, 1]))
    P("nav", "d", r.choice([0.0, 500.0, 3048.0, pos(5000), -50.0])); P("gs", "d", r.choice([0.0, 0.1, 5.0, 27.7, 55.5, pos(80), pos(300)])); P("gs_av", "b", valid())
    now = 1700000000 + r.randint(0, 86400 * 2) if r.random() < 0.9 else r.choice([0, 86399, 3600])
    tm = r.choice([0.0, 100.0, 3599.0, 43200.0, 86399.0, 86400.0, -86000.0, pos(1e5)])
    P("time", "d", tm); P("time_av", "b", valid())
    P("dtl_h", "i", r.choice([0, 7, 12, 23, 23, 24, 30])); P("dtl_m", "i", r.choice([0, 30, 59, 59, 60, 61])); P("dtl_s", "i", r.choice([0, 1, 30, 59, 59, 60, 99]))
    P("aat_rem", "d", dur(1e4)); P("aat_tgt", "d", spd()); P("aat_max", "d", spd()); P("aat_min", "d", spd())
    P("tu", "d", r.choice([-1.0, 0.0, tm - 100.0, tm - 1.5, tm + 30.0, pos(1e5)]))
    mod = lambda: r.choice([0, 1, 59, 600, 720, 1439, 65535, r.randint(0, 1439), r.randint(0, 1439)])
    sp = r.choice([0, 600, 700, 65535, r.randint(0, 1439)]); P("open_s", "i", sp); P("open_e", "i", r.choice([0, 800, 900, 65535, mod()]))
    if r.random() < 0.5:
        ps = now + r.randint(-3 * 3600, 3 * 3600); po = ps + r.randint(-600, 1200); pc = po + r.randint(-300, 2400)
        if r.random() < 0.15: po = pc = ps
        P("pev_start", "i", max(ps, 0)); P("pev_open", "i", max(po, 0)); P("pev_closed", "i", max(pc, 0))
    else:
        P("pev_start", "i", r.choice([0, 0, now])); P("pev_open", "i", r.choice([0, now])); P("pev_closed", "i", r.choice([0, now]))
    P("osum_active", "i", r.choice([0, 0, 0, 1, 3]))
    P("drift", "b", r.choice([0, 1]))
    has = r.choice([0, 1, 1, 1]); P("wp_has", "i", has)
    P("wp_lat", "d", r.choice([0.0, 52.5, -33.9, r.uniform(-90, 90)])); P("wp_lon", "d", r.choice([0.0, 13.4, r.uniform(-180, 180)]))
    for i, w in enumerate(b8(r.choice(NAMES))): P("nm%d" % i, "i", w)
    for i, w in enumerate(b8(r.choice(COMMENTS))): P("cm%d" % i, "i", w)
    P("khz", "i", r.choice([0, 0, 118000, 118005, 123450, 136975, 130001, 5, 999, 1000, 123456]))
    P("now", "i", now); P("show95", "b", r.choice([0, 1])); P("maxh", "i", r.choice([0, 0, 500, 1500, 3000, 12345]))
    # Grenzfaelle (nach allen anderen Zuegen, damit die Grundfolge der Zufallszahlen erhalten bleibt)
    ov = {}
    if r.random() < (0.7 if fn == "aatd" else 0.05):        # AAT-Anteil genau 95 % bzw. 85 % von distance_max_total
        ov["o.tot.pld"] = ("d", r.choice([95000.0, 85000.0])); ov["o.dmaxt"] = ("d", 100000.0); ov["o.targets"] = ("b", 1); ov["show95"] = ("b", 1)
    if r.random() < (0.8 if fn.startswith("sopen") else 0.1):         # PEV-Grenzen genau auf der aktuellen Zeit
        d0 = r.choice([-1, 0, 1])
        k = r.choice(["closed", "open", "c20", "s2h", "s0", "neg"])
        ps, po, pc = now - 600, now - 300, now + 300
        if k == "closed": po, pc = now - 300, now + d0
        elif k == "open": po, pc = now + d0, now + 900
        elif k == "c20": pc = now - 1200 + d0; po = pc - 300; ps = pc - 600
        elif k == "s2h": ps = now - 7200 + d0; po = now - 100; pc = now + 100
        elif k == "neg": ps = -(1 << 64) - 5 + (1 << 64)
        else: ps = 0
        if fn.startswith("sopen"): ov["o.valid"] = ("b", 1); ov["osum_active"] = ("i", 0); ov["time_av"] = ("b", 1)
        ov["pev_start"] = ("i", ps % (1 << 64) if ps < 0 else ps); ov["pev_open"] = ("i", max(po, 0)); ov["pev_closed"] = ("i", max(pc, 0))
    if fn.startswith("sopen") and r.random() < 0.3 and "pev_start" not in ov:   # Zeit vor Mitternacht: Rest ueber einen Tag
        ov.update({"time": ("d", -86000.0), "time_av": ("b", 1), "o.valid": ("b", 1), "osum_active": ("i", 0), "open_s": ("i", r.choice([0, 65535])), "open_e": ("i", 800),
                   "pev_start": ("i", 0), "pev_open": ("i", 0), "pev_closed": ("i", 0)})
    p[:] = [(k2, v2) for k2, v2 in p if k2 not in ov] + list(ov.items())
    r.shuffle(p)
    return fn, p

if __name__ == "__main__":
    main_loop(int(sys.argv[1]), 23002, make)
