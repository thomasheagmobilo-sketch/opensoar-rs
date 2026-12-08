#!/usr/bin/env python3
# Testeingaben fuer drv_k21_queue (Input/InputQueue.cpp). Aufruf: gen_k21_queue.py N
# Zustand vor dem ersten "clr" ist 0 (statische Felder), deshalb steht ein Teil der Zeilen vor jedem clr; Schlangen laufen voll (10 Plaetze), werden geleert, extreme Zahlen.
import random, sys
N = int(sys.argv[1]) if len(sys.argv) > 1 else 2000
r = random.Random(21021)
W = [0, 1, 2, 3, 27, 28, 131, 132, 2**31 - 1, 2**31, 2**32 - 1, 4294967294]
print("nmea 5"); print("gce 6"); print("do"); print("nmea 1")      # vor clr: Anfangszustand 0
n = 4
while n < N:
    o = r.random()
    if o < 0.03: print("clr")
    elif o < 0.45: print("nmea %d" % (r.choice(W) if r.random() < 0.3 else r.randrange(0, 132)))
    elif o < 0.80: print("gce %d" % (r.choice(W) if r.random() < 0.3 else r.randrange(0, 28)))
    else: print("do")
    n += 1
