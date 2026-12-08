# Gemeinsame Hilfen der k23-Content-Generatoren (ohne Mac-Pfade). Zeilenformat siehe vergleich/k23_common.hpp.
import random, struct, sys

def hexd(x):
    return "%016x" % struct.unpack("<Q", struct.pack("<d", x))[0]

NAN = float("nan")
NEG_NAN = -float("nan")
INF = float("inf")

# Einheitenbereiche: distance 1-3, altitude 9-11, temp 12-14, speed 4-7, vspeed 4-8, wind 4-7, task 4-7, pressure 15-18, wing 19-20, mass 21-22, rotation 0-27
RANGES = [(1, 3), (9, 11), (12, 14), (4, 7), (4, 8), (4, 7), (4, 7), (15, 18), (19, 20), (21, 22), (0, 27)]

def units(r):
    return [r.randint(a, b) for a, b in RANGES]

def num(r, scale=1e4, nonfinite=False, neg=True):
    """Zahl mit Randfaellen: 0/-0, .5-Rundung (auch nach Umrechnung), kleine, grosse Werte; optional NaN/Inf."""
    k = r.randint(0, 11)
    if nonfinite and k == 0:
        return r.choice([NAN, INF, -INF, NEG_NAN])
    if k == 1: return r.choice([0.0, -0.0])
    if k == 2: return r.choice([0.5, 1.5, 2.5, -0.5, -1.5, 99.5, 100.5, 0.05, 0.95, 9.95, 99.95])
    if k == 3: return r.randint(-2000, 2000) / 2.0
    if k == 4: return r.uniform(-1, 1) * 1e-3
    if k == 5: return r.uniform(0, 1) * 1e7 * (1 if not neg or r.random() < 0.5 else -1)
    if k == 6: return r.choice([1e5, 99999.5, 3048.0, 304.8, 0.3048, 1852.0, 1609.344, 1e3, 9999.5])
    v = r.uniform(-scale, scale)
    return v if neg else abs(v)

def line(u, fn, pairs):
    out = [str(x) for x in u] + [fn]
    for k, (t, v) in pairs:
        out += [k, hexd(v) if t == "d" else "%x" % int(v)]
    return " ".join(out)

def main_loop(n, seed_default, make):
    """make(r) -> (fn, pairs). Ruft make n-mal auf, jede Funktion mit eigener Zufallsfolge."""
    seed = int(sys.argv[2]) if len(sys.argv) > 2 else seed_default
    r = random.Random(seed)
    for _ in range(n):
        fn, pairs = make(r)
        print(line(units(r), fn, pairs))
