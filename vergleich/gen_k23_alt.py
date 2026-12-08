#!/usr/bin/env python3
# Generator k23_alt: Altitude.cpp (GPS, AGL, Baro, QFE, FlightLevel). Aufruf: gen_k23_alt.py <n> [seed]
import os, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from k23_gen import *

FNS = ["gps", "agl", "baro", "qfe", "fl"]

def make(r):
    fn = r.choice(FNS)
    av = lambda: r.choice([0, 1, 1])
    p = []
    big = r.random() < 0.15
    nf = fn != "fl"                       # iround(NaN) waere undefiniert
    sc = 1e5 if fn != "fl" else 2e4        # iround nur im int-Bereich
    A = lambda: num(r, sc, nonfinite=nf)
    if fn == "gps":
        p = [("gps_alt_av", ("b", av())), ("gps_alt", ("d", A()))]
    elif fn == "agl":
        p = [("agl_valid", ("b", av())), ("agl", ("d", A())), ("safety", ("d", r.choice([150.0, 0.0, A()])))]
        if r.random() < 0.3: p[1] = ("agl", ("d", p[2][1][1]))   # genau auf der Schwelle
    elif fn == "baro":
        p = [("baro_alt_av", ("b", av())), ("baro_alt", ("d", A())), ("pres_alt_av", ("b", av())), ("pres_alt", ("d", A()))]
    elif fn == "qfe":
        p = [("gps_alt_av", ("b", av())), ("gps_alt", ("d", A())), ("baro_alt_av", ("b", av())), ("baro_alt", ("d", A())),
             ("pres_alt_av", ("b", av())), ("pres_alt", ("d", A())), ("takeoff", ("b", av())), ("takeoff_alt", ("d", A()))]
    else:
        p = [("gps_alt_av", ("b", av())), ("gps_alt", ("d", A())), ("baro_alt_av", ("b", av())), ("baro_alt", ("d", A())),
             ("pres_alt_av", ("b", av())), ("pres_alt", ("d", A())), ("qnh_av", ("b", av())),
             ("qnh", ("d", r.choice([101325.0, 100000.0, 95000.0, 110000.0, 50000.0, r.uniform(30000, 110000)])))]
    return fn, p

main_loop(int(sys.argv[1]), 23, make)
