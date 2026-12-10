#!/usr/bin/env python3
# Generator k23_contest: InfoBoxes/Content/Contest.cpp. Aufruf: gen_k23_contest.py <n> [seed]
import os, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from k23_gen import *

def make(r):
    fn = r.choice(["contest", "speed"])
    def score(): return r.choice([0.0, -0.0, 0.5, 0.99, 0.999, 1.0, 1.0000001, 1.04, 1.05, 99.95, 123.456, 1e3, 1e6, -5.0, NAN, INF, r.uniform(0, 500)])
    def dist(): return r.choice([0.0, 1.0, 1000.0, 1852.0, 100e3, 300e3, 1e6, 1e7, 12345.678, abs(num(r, 1e6)), r.uniform(0, 1e6)])
    def tm(): return r.choice([0.0, -0.0, 1.0, 60.0, 3600.0, 7200.0, 36000.0, 1e-3, -100.0, r.uniform(0, 4e4)])
    p = [("enable", ("b", r.choice([0, 1, 1, 1]))),
         ("contest", ("b", r.choice([3, 3, 0, 1, 2, 4, 5, 15, r.randint(0, 15)]))),
         ("ptm", ("b", r.choice([0, 1, 1, 1])))]
    for i in range(4):
        if i == 0 or r.random() < 0.6:
            p += [("r%ds" % i, ("d", score())), ("r%dd" % i, ("d", dist())), ("r%dt" % i, ("d", tm()))]
    return fn, p

main_loop(int(sys.argv[1]), 232, make)
