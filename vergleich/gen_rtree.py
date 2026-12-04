#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-2.0-or-later
# Erzeugt Befehlsfolgen fuer drv_rtree (Differenztest R-Baum). Aufruf: gen_rtree.py [folgen]
import random, sys
N = int(sys.argv[1]) if len(sys.argv) > 1 else 2000
rnd = random.Random(int(sys.argv[2]) if len(sys.argv) > 2 else 20261130)
nid = 0
def box(g, span):
    x = rnd.randint(0, g); y = rnd.randint(0, g)
    w = rnd.choice([0, 0, 1, 2, rnd.randint(0, span)]); h = rnd.choice([0, 0, 1, 2, rnd.randint(0, span)])
    return (x, y, x + w, y + h)
for f in range(N):
    mode = rnd.choice(['gitter', 'gitter', 'cluster', 'breit', 'identisch'])
    g = {'gitter': 6, 'cluster': 40, 'breit': 2000, 'identisch': 1}[mode]
    span = {'gitter': 3, 'cluster': 8, 'breit': 300, 'identisch': 1}[mode]
    n = rnd.choice([3, 10, 17, 18, 40, 100, 200, 400]) if f % 7 else rnd.randint(1, 600)
    print("clear")
    live = []
    for _ in range(n):
        if mode == 'cluster' and rnd.random() < 0.7 and live:
            b = live[rnd.randrange(len(live))][1]
            bx = (b[0] + rnd.randint(-3, 3), b[1] + rnd.randint(-3, 3))
            w = rnd.randint(0, 5); h = rnd.randint(0, 5)
            bb = (bx[0], bx[1], bx[0] + w, bx[1] + h)
        else:
            bb = box(g, span)
        nid += 1
        live.append((nid, bb))
        print("insert %d %d %d %d %d" % ((nid,) + bb))
        if rnd.random() < 0.05:
            print("height")
    # Abfragen
    for _ in range(rnd.randint(3, 10)):
        q = box(max(g, 4) + 4, span * 2)
        print("intersects %d %d %d %d" % q)
        print("satisfies_box %d %d %d %d %d" % (q + (rnd.randint(0, nid),)))
        sx, sy = rnd.randint(-2, g + 4), rnd.randint(-2, g + 4)
        ex, ey = rnd.choice([sx, rnd.randint(-2, g + 4)]), rnd.choice([sy, rnd.randint(-2, g + 4)])
        print("segment %d %d %d %d" % (sx, sy, ex, ey))
    # Entfernen: Teil der vorhandenen, auch Unterlauf, gelegentlich nicht vorhandene
    k = rnd.choice([0, len(live) // 4, len(live) // 2, len(live) * 9 // 10, len(live)])
    rnd.shuffle(live)
    for i in range(k):
        v = live.pop()
        print("remove %d %d %d %d %d" % ((v[0],) + v[1]))
        if rnd.random() < 0.03:
            print("remove %d %d %d %d %d" % (v[0], v[1][0], v[1][1], v[1][2] + 1, v[1][3]))
        if i % 20 == 0:
            print("size"); print("height")
            q = box(g + 4, span * 2)
            print("intersects %d %d %d %d" % q)
    for _ in range(3):
        q = box(g + 4, span * 2)
        print("intersects %d %d %d %d" % q)
        print("segment %d %d %d %d" % (q[0], q[1], q[2], q[3]))
    # nach Teil-Entfernen weiter einfuegen
    for _ in range(rnd.randint(0, 30)):
        nid += 1
        print("insert %d %d %d %d %d" % ((nid,) + box(g, span)))
    print("size"); print("height")
    print("intersects -5 -5 3000 3000")
# --- covb: libc++-Algorithmen direkt (sort, partial_sort, nth_element, Heap-Funktionen) mit vielen Gleichstaenden ---
for _ in range(1500):
    kind = rnd.choice(["sort", "partial", "nth", "pushheap", "popheap", "sortheap"])
    n = rnd.choice([0, 1, 2, 3, 4, 5, 6, 7, 8, 12, 13, 14, 15, 16, 17, 20, 30, 31, 32, 33, 50, 100, 300, rnd.randint(1, 400)])
    rng = rnd.choice([1, 2, 3, 5, 10, 1000, 1000000])
    shape = rnd.choice(["rand", "rand", "asc", "desc", "organ", "same"])
    ks = [rnd.randint(0, rng) for _ in range(n)]
    if shape == "asc": ks.sort()
    elif shape == "desc": ks.sort(reverse=True)
    elif shape == "organ": ks.sort(); ks = ks[:n // 2] + ks[n // 2:][::-1]
    elif shape == "same" and n: ks = [ks[0]] * n
    m = rnd.randint(0, n) if kind == "nth" else rnd.randint(0, n)
    if kind in ("pushheap", "popheap") and n < 1: continue
    print("lalgo %s %d %d %s" % (kind, n, m, " ".join(map(str, ks))))
# Gegner gegen std::sort (Heapsort-Rueckfall) und "Schwanz"-Felder (kleine rechte Teilfolge, bereits partitioniert)
for _ in range(60):
    print("ladv %d" % rnd.choice([30, 50, 100, 200, 500, 1000, rnd.randint(25, 800)]))
for _ in range(400):
    n = rnd.randint(24, 200); mid = n // 2; mm = rnd.randint(1, 8)
    ks = [rnd.randint(0, 999) for _ in range(n)]
    ks[0] = rnd.choice([0, 1, 500]); ks[mid] = 1000; ks[n - 1] = rnd.choice([1000, 2000, 3000])
    for j in range(n - 1 - mm, n - 1): ks[j] = rnd.randint(1000, 3000)
    if rnd.random() < 0.3: ks[1:mid] = sorted(ks[1:mid])
    print("lalgo sort %d 0 %s" % (n, " ".join(map(str, ks))))
# --- 100-%-Lauf: leerer Baum (Abfragen, Entfernen, Hoehe), Baum bis auf null leeren, vorpartitionierte grosse Felder ---
print("clear")
print("empty"); print("height"); print("size"); print("remove 1 0 0 1 1")
print("intersects 0 0 100 100"); print("segment 0 0 100 100"); print("satisfies_box 0 0 100 100 0")
print("insert 1 5 5 9 9"); print("empty"); print("height"); print("remove 2 5 5 9 9"); print("remove 1 5 5 9 9"); print("empty"); print("height"); print("size")
for rep in range(6):
    cnt = rnd.choice([3, 17, 40, 200, 700])
    boxes = []
    for i in range(cnt):
        x, y = rnd.randint(0, 1000), rnd.randint(0, 1000)
        boxes.append((i + 1, x, y, x + rnd.randint(0, 60), y + rnd.randint(0, 60)))
        print("insert %d %d %d %d %d" % boxes[-1])
    order = boxes[:]
    rnd.shuffle(order)
    for j, b in enumerate(order):
        print("remove %d %d %d %d %d" % b)
        if j % 7 == 0: print("height"); print("intersects 0 0 1100 1100")
    print("height"); print("size"); print("intersects 0 0 1100 1100"); print("segment 0 0 1100 1100")
# Felder, die schon partitioniert sind, links und rechts aber unsortiert (insertion_sort_incomplete scheitert beidseitig)
for _ in range(300):
    n = rnd.randint(60, 300); mid = n // 2
    ks = [rnd.randint(0, 499) for _ in range(n)]
    ks[mid] = 500
    for j in range(mid + 1, n): ks[j] = rnd.randint(501, 1000)
    print("lalgo sort %d 0 %s" % (n, " ".join(map(str, ks))))
