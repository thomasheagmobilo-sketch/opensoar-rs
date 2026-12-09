#!/usr/bin/env python3
# Generator k25_terrain: InfoBoxes/Content/Terrain.cpp (Hoehe, Kollision). Aufruf: gen_k25_terrain.py <n> [seed]
import os, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from k23_gen import *

FNS = ["height", "collision"]

def make(r):
    fn = r.choice(FNS)
    av = lambda: r.choice([0, 1, 1])
    p = []
    if fn == "height":
        p = [("terr_valid", ("b", av())), ("terr_alt", ("d", num(r, 1e5, nonfinite=False)))]
    else:
        lat = r.choice([48.0, 0.0, -33.9, 89.9, -89.9, r.uniform(-89, 89)])
        lon = r.choice([11.0, 0.0, 179.9, -179.9, r.uniform(-179, 179)])
        near = r.random() < 0.5
        wlat = lat + (r.choice([0, 1e-6, 1e-5, 1e-3, 0.01, 0.1, 1.0, -0.5]) if near else r.uniform(-5, 5))
        wlon = lon + (r.choice([0, 1e-6, 1e-5, 1e-3, 0.01, 0.1, 1.0, -0.5]) if near else r.uniform(-5, 5))
        p = [("loc_av", ("b", av())), ("lat", ("d", lat)), ("lon", ("d", lon)),
             ("wlat", ("d", wlat)), ("wlon", ("d", wlon))]
        if r.random() < 0.3:
            p.append(("winv", ("b", 1)))
    return fn, p

main_loop(int(sys.argv[1]), 25, make)
