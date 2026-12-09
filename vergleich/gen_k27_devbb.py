#!/usr/bin/env python3
# Testeingaben fuer drv_k27_devbb (Blackboard/DeviceBlackboard.cpp, Device/Simulator.cpp). Aufruf: gen_k27_devbb.py N
# Eine Zeile = ein Fall: "new ... ; op ; op ...". Alter-Werte mit >= 2 s Abstand zu den Schwellen (10 s); Zeiten auch nahe Mitternacht (WrapClock).
import random, struct, sys, math
N = int(sys.argv[1]) if len(sys.argv) > 1 else 2000
r = random.Random(27001)
def h(x): return "%016x" % struct.unpack("<Q", struct.pack("<d", x))[0]
def lat(): return h(r.uniform(-1.4, 1.4))
def lon(): return h(r.uniform(-3.1, 3.1))
def ang(): return h(r.uniform(0, 2 * math.pi) if r.random() < 0.8 else r.choice([0.0, 2 * math.pi, 7.0, -1.0, 3.0]))
def spd(): return h(r.choice([0.0, 1.0, 12.5, 33.3, 55.0, r.uniform(0, 60)]))
def alt(): return h(r.choice([0.0, 500.0, 1234.5, r.uniform(-100, 4000)]))
def tm(): return h(float(r.choice([0, 1, 3599, 43200, 86398, 86399, 86390, r.randrange(0, 86400)])))
def age(): return r.choice(["-", h(0.1), h(2.0), h(12.0), h(40.0)])
def dev():
    return "dev %d %s %s %s %s %s %s %s %s %s %s %d" % (r.randrange(0, 6), lat(), lon(), ang(), spd(), alt(), tm(), age(), age(), age(), age(), r.randrange(0, 2))
def op():
    o = r.random()
    if o < 0.20: return dev()
    if o < 0.30: return "merge"
    if o < 0.38: return "expire"
    if o < 0.44: return "startup %s %s %s" % (lat(), lon(), alt())
    if o < 0.50: return "flying %d" % r.randrange(0, 2)
    if o < 0.56: return "simloc %s %s" % (lat(), lon())
    if o < 0.61: return "speed " + spd()
    if o < 0.66: return "track " + ang()
    if o < 0.71: return "alt " + alt()
    if o < 0.77: return "process"
    if o < 0.82: return "replay %s %s %s %s %s %s" % (age(), lat(), lon(), tm(), age(), age())
    if o < 0.86: return "stopreplay"
    if o < 0.90: return "readbb %d" % r.randrange(0, 2)
    if o < 0.94: return "lockget %d" % r.randrange(0, 6)
    if o < 0.97: return "lockset %d %d" % (r.randrange(0, 6), r.randrange(0, 6))
    return "isflarm %d" % r.randrange(0, 6)
def zusatz():
    o = r.random()
    if o < 0.5: return "alt_uhr %d" % r.randrange(0, 9)
    return "readset %d %d" % (r.randrange(0, 4), r.randrange(0, 2))
for _ in range(N):
    sim = r.randrange(0, 2)
    ops = ["new %d %d %d %d %d %d %d" % (r.choice([2024, 2026, 2000, 1999]), r.randrange(1, 13), r.choice([1, 15, 28]), r.randrange(0, 24), r.randrange(0, 60), r.randrange(0, 60), sim)]
    for _ in range(r.randrange(3, 14)): ops.append(zusatz() if r.random() < 0.12 else op())
    # erzwungen: Wiedergabe ueber Mitternacht (WrapClock) und veraltete Uhren vor merge/lockget
    z = r.random()
    if z < 0.15:
        for t0 in (86390.0, 10.0, 20.0): ops += ["replay %s %s %s %s %s %s" % (h(0.1), lat(), lon(), h(t0), h(0.1), h(0.1)), "merge"]
    elif z < 0.35:
        ops += ["stopreplay", dev(), "alt_uhr %d" % r.randrange(0, 6), "alt_uhr 6", "alt_uhr 7", "alt " + alt(), "alt_uhr 6", "merge", "alt_uhr %d" % r.randrange(0, 6), "lockget %d" % r.randrange(0, 6)]
    if r.random() < 0.15: ops += ["stopreplay", "speed " + spd(), "sim_alt", "merge"]
    print(" ; ".join(ops))
