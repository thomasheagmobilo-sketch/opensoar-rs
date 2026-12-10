#!/usr/bin/env python3
# Generator k23_other: InfoBoxes/Content/Other.cpp. Aufruf: gen_k23_other.py <n> [seed] [nb]
# Mit drittem Argument "nb": nur die Batterie-Zeilen fuer den Treiber ohne HAVE_BATTERY.
import os, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from k23_gen import *

NB = len(sys.argv) > 3 and sys.argv[3] == "nb"

def make(r):
    fn = "battery" if NB else r.choice(["hr", "g", "battery", "exp1", "exp2", "cpu", "ram", "horizon", "sat", "page", "battery"])
    B = lambda: ("b", r.choice([0, 1]))
    p = [("volt_av", B()), ("volt", ("d", r.choice([0.0, 11.9, 12.04, 12.05, 13.8, 24.7, -1.0, r.uniform(0, 30)]))),
         ("bat_av", B()), ("bat", ("d", r.choice([0.0, 1.0, 49.5, 50.0, 99.9, 100.0, r.uniform(0, 100)])))]
    if NB:
        return fn, p
    p += [("hr_av", B()), ("hr", ("b", r.choice([0, 1, 59, 60, 123, 220, 4000000000, r.randrange(0, 250)]))),
          ("acc_av", B()), ("g", ("d", r.choice([0.0, 1.0, -1.0, 0.995, 1.005, 2.5, -3.14159, 9.999, 10.0, 99.5, INF, -INF, NAN, r.uniform(-5, 8)]))),
          ("bank_av", B()), ("pitch_av", B()),
          ("alive", B()), ("loc_av", B()), ("gps_av", B()), ("sat_av", B()),
          ("sat", ("b", r.choice([0, 1, 7, 12, 24, 100, 0xFFFFFFFF, r.randrange(0, 40)]))),
          ("cpu", ("b", r.choice([255, 0, 1, 50, 99, 100, 101, r.randrange(0, 105)]))),
          ("ext", ("b", r.randrange(0, 3))),
          ("pct", ("b", r.choice([255, 0, 1, 50, 100, 101, r.randrange(0, 105)]))),
          ("pg_n", ("b", r.randrange(0, 9))), ("pg_i", ("b", r.randrange(0, 8))), ("pg_main", ("b", r.randrange(0, 5)))]
    return fn, p

main_loop(int(sys.argv[1]), 238, make)
