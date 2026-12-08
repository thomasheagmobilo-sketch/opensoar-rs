#!/usr/bin/env python3
# Generator k23_team: InfoBoxes/Content/Team.cpp. Aufruf: gen_k23_team.py <n> [seed]
import os, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from k23_gen import *

FNS = ["code", "brg", "bdiff", "dist"]
CHARS = "ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789 -._äß"

def word(r, n):
    """Text aus bis zu n Bytes (UTF-8, auch Mehrbyte-Zeichen), mit NUL-Rest; Rueckgabe als little-endian-Zahl"""
    k = r.choice([0, 0, 1, 2, 3, n - 1, n, r.randint(0, n)])
    b = "".join(r.choice(CHARS) for _ in range(k)).encode("utf-8")[:n]
    # nur ganze UTF-8-Zeichen: das Original bricht bei abgeschnittenem Mehrbyte-Zeichen unter Android/Linux per assert ab (CropIncompleteUTF8)
    b = b.decode("utf-8", "ignore").encode("utf-8")
    return int.from_bytes(b.ljust(n, b"\0"), "little")

def make(r):
    fn = r.choice(FNS)
    def brg(): return r.choice([0.0, 90.0, 180.0, 270.0, 359.5, 360.0, -0.5, -45.0, 0.49, 0.5, 1e3, r.uniform(-400, 400)])
    def dist(): return r.choice([0.0, 1.0, 99.5, 100.0, 1852.0, 9999.5, 1e5, 123456.7, abs(num(r, 1e6)), r.uniform(0, 5e5)])
    ids = [r.choice([0, 1, 2, 0x1234, 0xFFFFFFFF]) for _ in range(3)]
    fid = r.choice([0, 0] + ids)
    tn = r.randint(0, 3)
    p = [("ref", ("b", r.choice([0, 1, 5, 0xFFFFFFFF]))),
         ("fid", ("b", fid)),
         ("cs", ("b", word(r, 4))),
         ("tc0", ("b", word(r, 8))), ("tc1", ("b", word(r, 2))),
         ("own0", ("b", word(r, 8))), ("own1", ("b", word(r, 2))),
         ("fc0", ("b", word(r, 8))), ("fc1", ("b", word(r, 2))),
         ("cur", ("b", r.randint(0, 1))), ("avail", ("b", r.choice([0, 1, 1]))),
         ("vb", ("d", brg())), ("vd", ("d", dist())),
         ("trk_av", ("b", r.choice([0, 1, 1]))), ("trk", ("d", brg())),
         ("tn", ("b", tn))]
    for i in range(3):
        p.append(("t%d" % i, ("b", ids[i])))
    return fn, p

main_loop(int(sys.argv[1]), 233, make)
