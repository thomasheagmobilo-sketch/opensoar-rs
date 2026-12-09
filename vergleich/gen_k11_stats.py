#!/usr/bin/env python3
# Erzeugt Eingaben fuer drv_k11_stats. Fall "stats" (StatsComputer/FlightStatistics) und "log" (LogComputer); Format siehe drv_k11_stats.cpp.
import random, os, sys, math
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from k1_gen_common import h
rnd = random.Random(int(os.environ.get("SEED", "113")))
N = int(sys.argv[1]) if len(sys.argv) > 1 else 2000

def stats_case(r):
    n = r.choice([r.randint(3, 60), r.randint(60, 400), r.randint(400, 1200), r.randint(1, 3)])
    kind = r.choice(["flug", "flug", "flug", "sprung", "zeit", "reset", "wenig"])
    dt = r.choice([1.0, 1.0, 1.0, 5.0, 30.0, 60.0, 61.0, 59.0, 0.5])
    t = r.choice([0.0, 100.0, 3600.0, r.uniform(0, 80000)])
    take = t - r.choice([0.0, 10.0, 300.0, 4000.0])
    lat = r.uniform(-60, 70); lon = r.uniform(-170, 170)
    alt = r.uniform(300, 2500); tterr = r.uniform(0, 600)
    mode = 0; cst = 0.0; crst = 0.0
    lt_start = 0.0; lt_end = 0.0; lt_dur = 0.0; lt_gain = 0.0; lt_salt = 0.0; lt_lift = 0.0
    thermal_open_at = None
    bits = 0b0111001  # flying, final glide aus, location, baro
    bits = 1 | (1 << 1) | (1 << 3) | (1 << 4) | (1 << 5)
    steps = []
    for i in range(n):
        d = dt
        if kind == "zeit" and r.random() < 0.05: d = r.choice([0.0, -5.0, -100.0, 3600.0])
        t = max(0.0, t + d)
        if kind == "sprung" and r.random() < 0.05:
            lat += r.choice([0.0005, 0.002, -0.002, 0.0017, 0.0019, 0.0021]); lon += r.choice([0.0, 0.001])
        else:
            lat += r.uniform(-0.0003, 0.0003); lon += r.uniform(-0.0003, 0.0003)
        lat = max(-89.0, min(89.0, lat))
        alt = max(0.0, alt + r.uniform(-20, 20))
        if r.random() < 0.01: alt = r.uniform(0, 4000)
        tterr = max(0.0, tterr + r.uniform(-5, 5))
        # Flug-Zustand
        for bit, p in ((0, 0.01), (1, 0.01), (2, 0.02), (3, 0.01 if kind != "sprung" else 0.1), (4, 0.01), (5, 0.01), (6, 0.03)):
            if r.random() < p: bits ^= 1 << bit
        if kind == "wenig": bits |= 1; 
        # Thermik: Modus wechselt, Thermikende erzeugt last_thermal
        if r.random() < 0.03:
            mode = r.choice([0, 1, 2, 3, 2, 0])
            if mode == 2: cst = t
            if mode == 0: crst = t
            if r.random() < 0.7 and mode in (0, 3):
                lt_start = t - r.uniform(30, 600); lt_end = t
                lt_dur = r.choice([lt_end - lt_start, 0.0, r.uniform(1, 600)])
                lt_gain = r.choice([r.uniform(-50, 900), 0.0, r.uniform(1, 1500), -10.0])
                lt_salt = r.uniform(300, 2500)
                lt_lift = lt_gain / lt_dur if lt_dur > 0 else 0.0
        b = bits
        if r.random() < 0.03: b |= 1 << 7
        if r.random() < 0.03: b |= 1 << 8
        if r.random() < 0.03: b |= 1 << 9
        if r.random() < 0.03: b |= 1 << 10
        if r.random() < 0.02: b |= 1 << 11
        op = r.choice([5, 5, 5, 0, 1, 5, 5, 0])
        if kind == "reset" and r.random() < 0.08: op = r.choice([2, 3, 4])
        elif r.random() < 0.004: op = r.choice([2, 3, 4])
        vario = r.choice([r.uniform(-3, 5), r.uniform(-9, 9), 7.5, -7.5, 0.0, 8.0, -8.0, r.uniform(-1, 1)])
        islow = r.choice([r.uniform(0, 40), -1.0, 0.0, r.uniform(0, 60)])
        mc = r.choice([0.0, r.uniform(0, 4), -1.0, 1.5])
        fl = t - take
        steps.append("%d %s %s %s %s %d %s %s %s %s %s %s %d %s %s %s %s %s %s %s %s %s" % (
            op, h(t), h(t), h(math.radians(lat) if False else lat), h(lon), b, h(alt), h(fl), h(take), h(tterr), h(vario), h(islow), mode,
            h(cst), h(crst), h(lt_start), h(lt_end), h(lt_dur), h(lt_gain), h(lt_salt), h(lt_lift), h(mc)))
    return "stats %d %s" % (n, " ".join(steps))

def log_case(r):
    n = r.choice([r.randint(3, 60), r.randint(60, 400), r.randint(1, 3)])
    has = r.choice([1, 1, 1, 0])
    dt = r.choice([1.0, 1.0, 2.0, 5.0, 10.0, 0.5, 0.0])
    t = r.choice([0.0, 3600.0, r.uniform(0, 80000)])
    lat = r.uniform(-60, 70); lon = r.uniform(-170, 170)
    cs = r.choice([1, 2, 5, 10, 0, 3]); cr = r.choice([1, 2, 5, 10, 20, 30, 0])
    bits = 1
    steps = []
    for i in range(n):
        t = max(0.0, t + dt * r.choice([1, 1, 1, 0, 2, -3]))
        if r.random() < 0.05: lat += r.choice([0.0019, 0.0021, 0.01, -0.002, 0.0017])
        else: lat += r.uniform(-0.0003, 0.0003)
        lon += r.uniform(-0.0003, 0.0003)
        lat = max(-89.0, min(89.0, lat))
        if r.random() < 0.05: bits ^= 1
        if r.random() < 0.1: bits ^= 2
        if r.random() < 0.02: cs = r.choice([1, 2, 5, 10, 0, 3])
        if r.random() < 0.02: cr = r.choice([1, 2, 5, 10, 20, 30, 0])
        op = r.choice([0] * 12 + [1, 2, 3])
        if r.random() < 0.05: op = 3
        steps.append("%d %s %s %s %s %d %d %d" % (op, h(t), h(t), h(lat), h(lon), bits, cs, cr))
    return "log %d %d %s" % (has, n, " ".join(steps))

if __name__ == "__main__":
    for i in range(N):
        print(log_case(rnd) if i % 4 == 3 else stats_case(rnd))
