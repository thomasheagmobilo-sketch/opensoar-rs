#!/usr/bin/env python3
# Generator k23_th: Thermal.cpp, MacCready.cpp, Engine.cpp. Aufruf: gen_k23_th.py <n> [seed]
import os, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from k23_gen import *

FNS = ["vario", "netto", "t30", "tlavg", "tlgain", "tltime", "taall", "tavg", "tgain", "ttime", "tratio", "ncratio", "vdist",
       "nextleg", "stf", "circd", "mcr", "cht", "egt", "rpm"]

def make(r):
    fn = r.choice(FNS)
    av = lambda: r.choice([0, 1, 1])
    def V(nan=True):                      # vertikale Geschwindigkeit; "-nan" vermeiden (macOS druckt "nan", glibc/bionic "-nan")
        v = num(r, 30.0, nonfinite=nan)
        return NAN if v != v else v
    def FIN(sc=1e4): return num(r, sc, nonfinite=False)       # endlich: gain/duration (Umwandlung nach int)
    DUR = lambda: r.choice([0.0, -0.0, -1.0, 0.4, 0.9, 1.0, 59.9, 60.0, 3599.9, 3600.0, 86399.9, 90000.0, r.uniform(-100, 4000), r.uniform(0, 40000)])
    PCT = lambda: r.choice([-1.0, -0.5, 0.0, -0.0, 0.4, 0.5, 0.99, 1.0, 49.5, 50.0, 99.9, 100.0, 100.5, r.uniform(-5, 105), 1e9, 2.5e9])
    p = []
    if fn == "vario": p = [("brutto", ("d", V()))]
    elif fn == "netto": p = [("netto", ("d", V()))]
    elif fn == "t30":
        p = [("avg", ("d", V())), ("risk", ("d", V())), ("cur_rate", ("d", V(False)))]   # Kommentar mit "+": NaN-Ausgabe libc-abhaengig
        if r.random() < 0.3: p[1] = ("risk", ("d", 2 * p[0][1][1]))   # Schwelle genau getroffen
    elif fn in ("tlavg", "tlgain", "tltime"):
        p = [("last_dur", ("d", DUR())), ("last_rate", ("d", V(False))), ("last_gain", ("d", FIN()))]
    elif fn in ("tavg", "tgain", "ttime"):
        p = [("cur_dur", ("d", DUR())), ("cur_rate", ("d", V(False))), ("cur_gain", ("d", FIN())), ("risk", ("d", V()))]
        if r.random() < 0.3 and p[1][1][1] == p[1][1][1]: p[3] = ("risk", ("d", p[1][1][1] * 1.5))
    elif fn == "taall":
        p = [("t_circ", ("d", r.choice([0.0, -0.0, -5.0, 1.0, 100.0, 1e-9, r.uniform(0, 1e4)]))), ("gain_total", ("d", V(False)))]
    elif fn == "tratio":
        p = [("circ_pct", ("d", PCT())), ("circ_climb_pct", ("d", PCT()))]
    elif fn == "ncratio":
        p = [("nc_climb_pct", ("d", PCT()))]
    elif fn == "vdist":
        p = [("task_valid", ("b", av())), ("task_vario", ("d", V()))]
    elif fn == "nextleg":
        p = [("next_leg", ("d", V()))]
    elif fn == "stf":
        p = [("stf_mode", ("b", r.choice([0, 1, 2])))]
    elif fn == "circd":
        p = [("as_av", ("b", av())), ("tas", ("d", V(False) if r.random() < 0.9 else r.choice([INF, -INF]))),
             ("turn", ("d", r.choice([0.0, 0.5, 0.999, 1.0, -1.0, 1.0001, 3.0, -3.0, 10.0, 25.0, 180.0, 360.0, 1e-3, r.uniform(-30, 30), r.uniform(-360, 360)])))]
    elif fn == "mcr":
        p = [("auto_mc", ("b", av())), ("mc", ("d", V(False))), ("vblock", ("d", V()))]
    elif fn in ("cht", "egt"):
        p = [(fn + "_av", ("b", av())), (fn, ("d", r.choice([0.0, 273.15, 273.65, 300.0, 373.15, 500.0, 1273.15, 1e3, 12345.0, 0.5, 99.5, 1e5, r.uniform(0, 1500)]) if r.random() < 0.9 else NAN))]
    elif fn == "rpm":
        p = [("rps_av", ("b", av())), ("rps", ("d", r.choice([0.0, -0.0, 1.0, 0.5, 33.3, 50.0, 100.0, 1e7, 1e10, 1e-5, 1e-4, 1e16, 1e17, 123456.789, 3.14159,
                                                              r.uniform(0, 200), r.uniform(0, 1e5), NAN, INF, -INF])))]
    return fn, p

main_loop(int(sys.argv[1]), 23, make)
