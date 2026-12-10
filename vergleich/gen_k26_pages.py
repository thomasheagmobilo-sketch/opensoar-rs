#!/usr/bin/env python3
"""Eingabe fuer drv_k26_pages (Welle k26). Aufruf: gen_k26_pages.py N [Startwert]. Deterministisch, keine NaN, keine Mac-Pfade.
Randfaelle: n_pages 1..8, Index am Anfang/Ende, Sonderseite gueltig/ungueltig, Karte aktiv/inaktiv, distinct_zoom 0/1,
Massstaebe <=0, -0.0, >0, sehr gross, alle Aktionen, alle Main-/Bottom-Werte."""
import random, sys
N = int(sys.argv[1]) if len(sys.argv) > 1 else 2000
rnd = random.Random(int(sys.argv[2]) if len(sys.argv) > 2 else 26)
AKT = ["next", "prev", "nextindex", "previndex", "configured", "current", "update", "open", "restore", "restorebottom",
       "showmap", "showonlymap", "radar", "thermal", "custom", "deferred"]
SK = ["-1", "0", "-0.0", "-5", "1", "2500", "0.5", "1e-300", "123456.789", "1e300", "30000", "7.25"]
def lay():
    return "%d %d %d %d %d %d" % (rnd.randint(0, 1), rnd.randint(0, 3), rnd.randint(0, 1), rnd.randint(0, 1),
                                  rnd.choice([0, 1, 2, 3, 7, 8, 100, 4000000000]), rnd.randint(0, 2))
def main():
    print("S 0"); print("S 1"); print("S 0")
    for i in range(N - 3):
        a = AKT[i % len(AKT)] if i < 16 * 40 else rnd.choice(AKT)
        n = rnd.randint(1, 8)
        cur = rnd.choice([0, n - 1, rnd.randint(0, 7), rnd.randint(0, 7), 0xFFFF % 8])
        z = []
        for _ in range(8): z += [rnd.choice(SK), rnd.choice(SK), str(rnd.randint(0, 1))]
        m = [rnd.choice(SK), rnd.choice(SK), str(rnd.randint(0, 1))]
        print("A %s %d %d %d %d  %s  %s  %s  %s  %s" % (a, n, rnd.randint(0, 1), rnd.randint(0, 1), cur, lay(),
              " ".join(lay() for _ in range(8)), " ".join(z), " ".join(m), lay()))
main()
