#!/usr/bin/env python3
# Testeingaben fuer drv_k27_listener (Blackboard/Live-, Interface-, Proxy-, RateLimited-, Scope-Listener). Aufruf: gen_k27_listener.py N
# Eine Zeile = ein Fall; Operationen durch ';'. Anmelden/Abmelden nur gueltig (Original: assert bei Doppelanmeldung).
import random, struct, sys
N = int(sys.argv[1]) if len(sys.argv) > 1 else 2000
r = random.Random(27002)
def h(x): return "%016x" % struct.unpack("<Q", struct.pack("<d", x))[0]
def alt(): return h(r.choice([0.0, 100.0, 1234.5, r.uniform(-50, 3000)]))
def op():
    o = r.random()
    if o < 0.07: return "ar %d" % r.randrange(4)
    if o < 0.11: return "rr %d" % r.randrange(4)
    if o < 0.15: return "ap %d %d" % (r.randrange(2), r.randrange(4))
    if o < 0.18: return "rp %d" % r.randrange(2)
    if o < 0.25:
        per = r.choice([100000000, 500000000, 1000000000, 2000000000]); dl = r.choice([0, 10000000, 100000000]) if True else 0
        return "al %d %d %d %d" % (r.randrange(2), r.randrange(4), per, dl)
    if o < 0.28: return "rl %d" % r.randrange(2)
    if o < 0.31: return "cancel %d" % r.randrange(2)
    if o < 0.35: return "sg %d" % r.randrange(2)
    if o < 0.38: return "dsg %d" % r.randrange(2)
    if o < 0.42: return "sc %d" % r.randrange(2)
    if o < 0.45: return "dsc %d" % r.randrange(2)
    if o < 0.58: return "gps %s %s %s" % (h(r.uniform(-1.4, 1.4)), h(float(r.randrange(0, 86400))), alt())
    if o < 0.66: return "calc %d" % r.randrange(2)
    if o < 0.69: return "common %d %d" % (r.randrange(2), r.randrange(2))
    if o < 0.74: return "cset %d %d" % (r.randrange(0, 4), r.randrange(2))
    if o < 0.77: return "readcs %d %d" % (r.randrange(0, 4), r.randrange(2))
    if o < 0.82: return "uiset %d %d %d %d %d %d" % (r.randrange(0, 60), r.choice([100, 150, 200, r.randrange(50, 300)]), r.choice([0, 96, 160, 320]), r.randrange(2), r.randrange(2), r.randrange(2))
    return "adv %d" % r.choice([0, 1, 50000000, 99999999, 100000000, 250000000, 600000000, 1000000000, 3000000000, r.randrange(0, 4000000000)])
# erzwungen: zweiter Ausloeser waehrend der Timer laeuft (darf die Faelligkeit nicht verschieben)
fest = []
for per, dl in [(1000000000, 100000000), (500000000, 100000000), (100000000, 10000000)]:
    g = "gps %s %s %s" % (h(0.5), h(100.0), h(200.0))
    fest.append(" ; ".join(["ar 0", "al 0 0 %d %d" % (per, dl), g, "adv %d" % (dl // 2), g, "adv %d" % (dl // 2), "adv 1", "adv %d" % dl, "adv %d" % per]))
for z in fest[:N]: print(z)
for _ in range(max(N - len(fest), 0)):
    print(" ; ".join(op() for _ in range(r.randrange(4, 24))))
