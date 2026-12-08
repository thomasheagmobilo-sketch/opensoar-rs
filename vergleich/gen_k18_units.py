#!/usr/bin/env python3
# k18: verschaerfte Testeingaben fuer drv_k18_units (wie k6, plus NaN/Inf/+-0/Max/Min/Denormal, Skalennullpunkte) (Units: Descriptor, System, Settings, Units, UnitsStore, Glue, Temperature).
# Aufruf: gen_k18_units.py [anzahl] > eingaben.txt. Doubles = 16-stelliges Hex der Bits, Einheiten/Gruppen dezimal.
# Alle 28 Einheiten werden je Befehl erschoepfend durchlaufen (desc, conv), danach zufaellige Konfigurationen.
import random, os, sys, struct
def h(x):
    return '%016x' % struct.unpack('>Q', struct.pack('>d', x))[0]
random.seed(int(os.environ.get("SEED", "18")))
N = int(sys.argv[1]) if len(sys.argv) > 1 else 2000
ri = random.randint
ch = random.choice
SPECIAL = [float('nan'), -float('nan'), float('inf'), -float('inf'), 1.7976931348623157e308, -1.7976931348623157e308, 2.2250738585072014e-308, 5e-324, -5e-324, 2.220446049250313e-16, 255.372222222222222, -17.77777777777778, 32.0, -40.0, -459.67, 0.0, -0.0, 1.0, -1.0, 0.5, -0.5, 273.15, 288.15, -273.15, 1013.25, 101325.0, 1e-10, 1e10, -1e10, 1e-300, 1e300, 0.3048, 3.6, 1.852,
           1609.344, 0.45359237, 1e-5, 99999.5, 0.001, 0.005, 2.5, 3.5, 100.0, 1852.0, 340.0, 15.0, 59.99, 12.345]
def cfgu():
    # die ersten 8 Einheiten dienen der Namensabfrage (GetUnitName asserted bei UNDEFINED) -> 1..27; Wing/Mass/Rotation 0..27
    return [ri(1, 27) for _ in range(8)] + [ri(0, 27) for _ in range(3)]
def val():
    r = ri(0, 9)
    if r < 2: return ch(SPECIAL)
    if r < 6: return random.uniform(-10000, 10000)
    if r < 8: return random.uniform(-1, 1) * 10 ** ri(-12, 12)
    return float(ri(-100000, 100000)) / ch([1, 2, 4, 8, 10, 100])
out = []
for u in range(28):
    out.append("desc %d" % u)
    for v in SPECIAL:
        out.append("conv %d %s" % (u, h(v)))
for i in range(4):
    out.append("store %d" % i)
out.append("glue"); out.append("defaults")
# gleiche Konfiguration wie die Voreinstellungen (EqualsPresetUnits liefert 1..4)
PRE = [[1, 9, 13, 4, 7, 4, 4, 15, 19, 21, 27], [1, 10, 13, 5, 5, 5, 4, 16, 19, 21, 27], [3, 10, 14, 5, 5, 5, 6, 18, 20, 22, 27],
       [1, 10, 13, 5, 5, 5, 4, 15, 19, 21, 27]]
for p in PRE:
    out.append("cfg " + " ".join(map(str, p)) + " " + h(1.0))
    out.append("eq " + " ".join(map(str, p)) + " " + " ".join(map(str, p)))
    for k in range(11):
        q = list(p); q[k] = (q[k] % 27) + 1
        out.append("eq " + " ".join(map(str, p)) + " " + " ".join(map(str, q)))
        out.append("cfg " + " ".join(map(str, q)) + " " + h(val()))
for u in SPECIAL[:14]:
    for v in SPECIAL[:6] + [0.0, 273.15, -0.0]:
        out.append("tmp %s %s %s" % (h(u), h(v), h(ch(SPECIAL))))
while len(out) < N:
    r = ri(0, 9)
    if r == 9 and ri(0, 1):
        out.append("tmp %s %s %s" % (h(val()), h(val()), h(val()))); continue
    if r < 7:
        cfg = cfgu()
        out.append("cfg " + " ".join(map(str, cfg)) + " " + h(val()))
    elif r < 8:
        out.append("conv %d %s" % (ri(0, 27), h(val())))
    else:
        a = [ri(0, 27) for _ in range(11)]; b = list(a)
        if ri(0, 1): b[ri(0, 10)] = ri(0, 27)
        out.append("eq " + " ".join(map(str, a)) + " " + " ".join(map(str, b)))
print("\n".join(out))
