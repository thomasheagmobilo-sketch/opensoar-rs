#!/usr/bin/env python3
# Testeingaben fuer drv_k27_taskobs (Input/TaskEventObserver.cpp). Aufruf: gen_k27_taskobs.py N.
# Ausweichlisten leer/ein/mehrere Ziele, gleiche Kennung nacheinander (kein Ereignis), Wechsel, Kennung 0 und grosse Kennungen,
# volle Warteschlange (10 Wechsel ohne Abarbeiten), Abarbeiten dazwischen, neuer Beobachter (Startwert -1).
import random, sys
N = int(sys.argv[1]) if len(sys.argv) > 1 else 2000
r = random.Random(27004)
lines = ["clr", "check", "alts", "check", "alts 5", "check", "check", "alts 5 7", "check", "alts 6 5", "check", "do", "obs", "check", "alts 0", "check", "alts 4294967295", "check"]
while len(lines) < N:
    k = r.random()
    if k < 0.25: lines.append("alts " + " ".join(str(r.choice([0, 1, 2, 3, 7, 100, 4294967295, r.randrange(0, 5000)])) for _ in range(r.choice([0, 1, 1, 2, 3, 6]))))
    elif k < 0.70: lines.append("check")
    elif k < 0.82: lines.append("do")
    elif k < 0.87: lines.append("obs")
    elif k < 0.90: lines.append("clr")
    else: lines += ["alts %d" % r.randrange(0, 50), "check"] * r.randrange(1, 14)
print("\n".join(lines[:N]))
