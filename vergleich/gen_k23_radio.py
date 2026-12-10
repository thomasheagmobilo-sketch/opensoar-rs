#!/usr/bin/env python3
# Generator k23_radio: InfoBoxes/Content/Radio.cpp. Aufruf: gen_k23_radio.py <n> [seed]
import os, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from k23_gen import *

FREQ = [0, 118000, 118005, 118025, 118020, 121500, 122800, 123450, 129990, 136995, 136990, 136999, 137000, 117995, 125020, 130045, 100, 121505]
CODES = [0, 0o7000, 0o7500, 0o7600, 0o7700, 0o1200, 0o0023, 0o7777, 0o10000, 0o12345, 0o4321, 0o0001, 0o0770]

def make(r):
    fn = r.choice(["active", "standby", "transponder"])
    p = []
    for key in ("af", "sf"):
        p.append((key, ("b", r.choice(FREQ) if r.random() < 0.8 else r.randrange(100000, 140000))))
    for key in ("an", "sn"):
        p.append((key, ("b", r.randrange(0, 8))))
    p.append(("tc", ("b", r.choice(CODES) if r.random() < 0.85 else r.randrange(0, 0o20000))))
    p.append(("tm", ("b", r.randrange(0, 7))))
    return fn, p

main_loop(int(sys.argv[1]), 237, make)
