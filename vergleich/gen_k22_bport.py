#!/usr/bin/env python3
# Eingaben fuer drv_k22_bport (Device/Port/BufferedPort.cpp, Protokoll siehe vergleich/drv_k22_bport.cpp). Aufruf: gen_k22_bport.py [anzahl]
# Erzwingt: Ringpuffer-Wrap und Ueberlauf (16384 Byte, Schuebe nach Read), leere Daten, Timeout ohne Daten (0, negativ, gross),
# Start/Stop des Empfangs-Threads (Puffer geloescht nur beim Wechsel stopp->lauf), Handler-Rueckgabe false, Read bei laufendem Thread,
# partielle Pakete (Read kleiner als Puffer).
import random, os, sys
random.seed(int(os.environ.get("SEED", "22")))
N = int(sys.argv[1]) if len(sys.argv) > 1 else 2000
ri = random.randint
def data():
    r = ri(0, 9)
    if r == 0: n = 0
    elif r <= 5: n = ri(1, 40)
    elif r <= 7: n = ri(100, 3000)
    elif r == 8: n = ri(8000, 20000)
    else: n = ri(16380, 16390)
    return "-" if n == 0 else bytes(ri(0, 255) for _ in range(n)).hex()
out = []
while len(out) < N:
    r = ri(0, 19)
    if r <= 6: out.append("d " + data())
    elif r <= 10: out.append("r %d" % random.choice([0, 1, 2, 7, 100, 5000, 16384, 20000, ri(0, 300)]))
    elif r <= 13: out.append("w %d" % random.choice([0, -1, -1000, 1, 5, 100, 500, 60000, ri(0, 2000)]))
    elif r == 14: out.append("f")
    elif r == 15: out.append("s")
    elif r == 16: out.append("g")
    elif r == 17: out.append("h %d" % ri(0, 1))
    elif r == 18:                       # Puffer teilweise fuellen, ganz leeren, dann fast volle Ladung: write_space muss bei leer neu bei 0 beginnen
        out += ["d " + bytes(ri(0, 255) for _ in range(ri(1, 500))).hex(), "r 20000", "d " + bytes(ri(0, 255) for _ in range(ri(16000, 16390))).hex(), "r 20000"]
    else: out.append("d " + data())
print("\n".join(out[:N]))
