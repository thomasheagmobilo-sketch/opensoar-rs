#!/usr/bin/env python3
# Generator k23_trace: InfoBoxes/Content/Trace.cpp. Aufruf: gen_k23_trace.py <n> [seed]
import os, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from k23_gen import *

def make(r):
    fn = r.choice(["vario", "netto", "circ", "baro", "tband", "tprog"])
    def vs(): return r.choice([0.0, -0.0, 0.5, -0.5, 1.0, -1.0, 0.04, -0.04, 0.05, 2.5, -3.7, 9.99, -9.99, 10.0, 99.9, num(r, 30.0), r.uniform(-8, 8)])
    p = []
    for key in ("bv", "nv", "ca"):
        n = r.choice([0, 0, 1, 2, 5, 29, 30, 31, 45])
        p += [(key, ("d", vs())) for _ in range(n)]
    p += [("va", ("b", r.choice([0, 1, 1, 7, 640]))), ("cav", ("b", r.choice([0, 1, 1, 7, 640]))),
          ("nav", ("d", r.choice([0.0, 500.0, 1500.5, -50.0, 3000.0, 12345.6, r.uniform(-100, 6000)]))),
          ("baro_av", ("b", r.choice([0, 1]))), ("gps_av", ("b", r.choice([0, 1]))), ("loc_av", ("b", r.choice([0, 1, 1]))),
          ("pres_av", ("b", r.choice([0, 1]))), ("sp_av", ("b", r.choice([0, 1])))]
    return fn, p

main_loop(int(sys.argv[1]), 236, make)
