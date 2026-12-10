#!/usr/bin/env python3
# Generator k23_places: InfoBoxes/Content/Places.cpp. Aufruf: gen_k23_places.py <n> [seed]
import os, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from k23_gen import *

def make(r):
    fn = r.choice(["home", "hdiff", "takeoff", "atc"])
    def brg(): return r.choice([0.0, 90.0, 180.0, 270.0, 359.5, 360.0, -0.5, -45.0, 0.49, 0.5, 1e3, r.uniform(-400, 400)])
    def lat(): return r.choice([0.0, 50.0, 50.1, -33.3, 60.0, r.uniform(-60, 60)])  # nur gueltige Breiten: ungueltige loesen im Original eine Assertion aus
    def lon(): return r.choice([0.0, 8.0, 8.1, -120.0, 120.0, r.uniform(-120, 120)])  # nicht gegenueber: sonst WGS84-Assertion im Original
    def near(base, s): return base + r.uniform(-s, s)
    la, lo = r.choice([50.0, 47.5, 0.0, -30.0]), r.choice([8.0, 11.0, 0.0, 150.0])
    p = [("track", ("d", brg())), ("track_av", ("b", r.choice([0, 1, 1]))),
         ("lat", ("d", r.choice([la, near(la, 1.0), lat()]))), ("lon", ("d", r.choice([lo, near(lo, 1.0), lon()]))),
         ("loc_av", ("b", r.choice([0, 1, 1, 1]))),
         ("baro_av", ("b", r.choice([0, 1, 1]))), ("gps_av", ("b", r.choice([0, 1]))),
         ("nav", ("d", r.choice([0.0, 500.0, 1500.0, 3000.0, -50.0, r.uniform(0, 5000)]))),
         ("polar", ("b", r.choice([0, 1, 1, 1]))), ("mc", ("d", r.choice([0.0, 0.5, 1.0, 2.0, r.uniform(0, 5)]))),
         ("safety", ("d", r.choice([0.0, 100.0, 300.0, r.uniform(0, 500)]))),
         ("wind_av", ("b", r.choice([0, 1, 1]))), ("wind_n", ("d", r.choice([0.0, 5.0, 15.0, 30.0, r.uniform(0, 40)]))),
         ("wind_b", ("d", brg())),
         ("vh_d", ("d", r.choice([-1.0, 0.0, 100.0, 1852.0, 9999.0, 1e5, abs(num(r, 1e6)), r.uniform(0, 3e5)]))),
         ("vh_b", ("d", brg())),
         ("home_av", ("b", r.choice([0, 1, 1, 1]))),
         ("hlat", ("d", r.choice([la, near(la, 0.5), near(la, 0.1), lat()]))), ("hlon", ("d", r.choice([lo, near(lo, 0.5), near(lo, 0.1), lon()]))),
         ("helev_av", ("b", r.choice([0, 1, 1, 1]))), ("helev", ("d", r.choice([0.0, 100.0, 500.0, 1500.0, r.uniform(0, 2500)]))),
         ("alat", ("d", r.choice([la, near(la, 0.5), lat(), 200.0, 200.0]))), ("alon", ("d", r.choice([lo, near(lo, 0.5), lon()]))),
         ("decl", ("d", r.choice([0.0, 2.5, -3.0, 10.0, brg()]))),
         ("flying", ("b", r.choice([0, 1, 1]))),
         ("tlat", ("d", r.choice([la, near(la, 0.5), lat(), 200.0]))), ("tlon", ("d", r.choice([lo, near(lo, 0.5), lon()])))]
    return fn, p

main_loop(int(sys.argv[1]), 235, make)
