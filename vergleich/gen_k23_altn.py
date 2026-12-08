#!/usr/bin/env python3
# Generator k23_altn: InfoBoxes/Content/Alternate.cpp. Aufruf: gen_k23_altn.py <n> [seed]
import os, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from k23_gen import *

CHARS = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghij0123456789 -.äöüß"

def name(r):
    k = r.choice([0, 1, 5, 12, 30, 31, 32, r.randint(0, 40)])
    b = "".join(r.choice(CHARS) for _ in range(k)).encode("utf-8")[:32]
    b = b.ljust(32, b"\0")
    return [int.from_bytes(b[8 * i:8 * i + 8], "little") for i in range(4)]

def make(r):
    fn = r.choice(["name", "gr"])
    def brg(): return r.choice([0.0, 90.0, 180.0, 270.0, 359.5, 360.0, -0.5, -45.0, 0.49, 0.5, 1e3, r.uniform(-400, 400)])
    def dist(): return r.choice([0.0, 1.0, 100.0, 1852.0, 1e4, 1e5, 123456.7, -5.0, abs(num(r, 1e6)), r.uniform(0, 3e5)])
    def altd(): return r.choice([INF, -INF, NAN, 0.0, -0.0, 1.0, -1.0, 100.0, -100.0, 500.0, 3000.0, -3000.0, 1e-9, num(r, 3e3), r.uniform(-2000, 2000)])
    na = r.choice([0, 1, 1, 2, 3, 4, 8])
    p = [("ptm", ("b", r.choice([0, 1, 1, 1, 1]))), ("na", ("b", na)),
         ("idx", ("b", r.choice([0, 0, 1, 2, 3, 7, 100, 0xFFFFFFFF]))),
         ("track", ("d", brg())), ("track_av", ("b", r.choice([0, 1, 1])))]
    for i in range(na):
        for j, w in enumerate(name(r)):
            p.append(("a%dn%d" % (i, j), ("b", w)))
        p += [("a%db" % i, ("d", brg())), ("a%dd" % i, ("d", dist())), ("a%dad" % i, ("d", altd())),
              ("a%dhc" % i, ("d", r.choice([0.0, 0.0, -0.0, -10.0, 10.0, 1e-9, r.uniform(-50, 50)]))),
              ("a%dph" % i, ("d", r.choice([0.0, 50.0, -50.0, 1000.0, r.uniform(-500, 1500)]))),
              ("a%dv" % i, ("b", r.choice([0, 0, 0, 1, 2, 3])))]
    return fn, p

main_loop(int(sys.argv[1]), 234, make)
