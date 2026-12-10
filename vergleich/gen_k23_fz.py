#!/usr/bin/env python3
# Generator k23_fz: Speed.cpp, Time.cpp, Glide.cpp, Direction.cpp. Aufruf: gen_k23_fz.py <n> [seed]
import os, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from k23_gen import *

FNS = ["gnd", "ias", "tas", "mc", "dolphin", "tlocal", "tutc", "tflight", "gri", "grc", "gra", "ldv", "track", "drift"]

def make(r):
    fn = r.choice(FNS)
    av = lambda: r.choice([0, 1, 1])
    # Geschwindigkeiten (m/s): Rundung und NaN/Inf; "-nan" wird vermieden (macOS druckt "nan", glibc/bionic "-nan")
    def S():
        v = num(r, 100.0, nonfinite=True)
        return NAN if v != v else v
    HW = lambda: num(r, 100.0, nonfinite=False) if r.random() < 0.9 else r.choice([INF, -INF])  # wird negiert: kein NaN
    G = lambda: r.choice([0.0, -0.0, 1.0, 2.5, 9.95, 99.5, 100.0, 199.5, 200.0, 1e3, 1e6, -1.0, -50.0, 0.04, 0.05,
                          INF, -INF, float("nan"), r.uniform(-300, 300), r.uniform(0, 100)])
    ANG = lambda: r.choice([0.0, 90.0, 180.0, 270.0, 359.5, 360.0, -90.0, -0.5, 720.25, 0.5, 44.5, 1.5, r.uniform(-720, 720), r.uniform(0, 360)])
    p = []
    if fn == "gnd":
        p = [("gs_av", ("b", av())), ("gs", ("d", S())), ("hw_av", ("b", av())), ("hw", ("d", HW()))]
    elif fn in ("ias", "tas"):
        p = [("as_av", ("b", av())), ("ias", ("d", S())), ("tas", ("d", S()))]
    elif fn == "mc":
        p = [("vblock", ("d", S()))]
    elif fn == "dolphin":
        p = [("vstf", ("d", S())), ("block_stf", ("b", av()))]
    elif fn in ("tlocal", "tutc"):
        t = r.choice([0.0, -0.0, 86399.5, 86400.0, 86399.999, 59.999, 3599.5, 43200.0, -1.0, -3600.0, 86400.5, 172800.0, 1e6,
                      r.uniform(0, 86400), r.uniform(-86400, 2 * 86400), r.randint(0, 86400) + 0.5])
        p = [("time_av", ("b", av())), ("time", ("d", t)), ("dt_h", ("b", r.choice([0, 1, 9, 10, 12, 23, 24, 99, 255]))),
             ("dt_m", ("b", r.choice([0, 5, 9, 10, 59, 60, 99, 255]))), ("dt_s", ("b", r.choice([0, 5, 9, 10, 59, 60, 99, 255]))),
             ("utc_off", ("b", r.choice([0, 60, 120, -60, -300, 330, 840, -720, 1439, -1439, r.randint(-1440, 1440)]) & 0xffffffffffffffff))]
    elif fn == "tflight":
        p = [("flight_time", ("d", r.choice([0.0, -0.0, 0.4, 0.9, 1.0, 59.9, 60.0, 3599.9, 3600.0, 86399.9, 86400.0, 360000.0, -5.0,
                                              r.uniform(0, 40000), r.uniform(-100, 400000)])))]
    elif fn in ("gri", "gra", "ldv", "grc"):
        p = [("gr", ("d", G())), ("avg_gr", ("d", G())), ("ld_vario", ("d", G())), ("cruise_gr", ("d", G()))]
        if fn == "ldv":
            p += [("te_av", ("b", av())), ("as_av", ("b", av()))]
        if fn == "grc":
            p += [("loc_av", ("b", av())), ("lat", ("d", r.uniform(-89, 89))), ("lon", ("d", r.uniform(-179, 179))),
                  ("clat", ("d", r.uniform(-89, 89))), ("clon", ("d", r.uniform(-179, 179)))]
            if r.random() < 0.3:
                p[5:7] = [("lat", ("d", 48.0)), ("lon", ("d", 11.0))]
                p[7:9] = [("clat", ("d", 48.0 + r.choice([0, 1e-5, 1e-3, 0.01, 0.1, 1.0]))), ("clon", ("d", 11.0))]
    elif fn == "track":
        p = [("track_av", ("b", av())), ("track", ("d", ANG()))]
    elif fn == "drift":
        p = [("track_av", ("b", av())), ("track", ("d", ANG())), ("head_av", ("b", av())), ("head", ("d", ANG()))]
    return fn, p

main_loop(int(sys.argv[1]), 23, make)
