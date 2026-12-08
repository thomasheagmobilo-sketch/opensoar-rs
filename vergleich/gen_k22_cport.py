#!/usr/bin/env python3
# Eingaben fuer drv_k22_cport (Device/Port/ConfiguredPort.cpp, Protokoll siehe vergleich/drv_k22_cport.cpp). Aufruf: gen_k22_cport.py [anzahl]
# Porttypen 0..18 plus ungueltige (19, 99, 255), leere/gesetzte Pfade, PTY-Strecke (Datei, alter Link, fehlender/Datei-Elternordner), K6BT mit /rfcomm.
import random, os, sys
random.seed(int(os.environ.get("SEED", "22")))
N = int(sys.argv[1]) if len(sys.argv) > 1 else 2000
ri = random.randint
def path():
    r = ri(0, 9)
    if r <= 1: return "-"
    if r == 2: return "/dev/rfcomm" + str(ri(0, 3))
    if r == 3: return "/dev/ttyUSB" + str(ri(0, 3))
    if r == 4: return "bad" + str(ri(0, 2))
    if r == 5: return "nodir/p" + str(ri(0, 2))
    if r == 6: return "f0/p" + str(ri(0, 2))
    if r == 7: return "rfcomm" + str(ri(0, 3))
    return "p" + str(ri(0, 5))
out = ["mkf f0"]
while len(out) < N:
    r = ri(0, 11)
    if r == 0: out.append("mkf p%d" % ri(0, 5))
    elif r == 1: out.append("mkd d%d" % ri(0, 2))
    else:
        t = random.choice(list(range(19)) * 3 + [19, 99, 255])
        host = random.choice(["-", "h1", "bad", "10.0.0.1"])
        port = random.choice([0, 1, 4353, 4353, 65535, 70000])
        p = path()
        if t == 14 and (p.startswith("d") or p.startswith("/")): p = random.choice(["p0", "p1", "nodir/p0"])  # nie absolute Pfade: PTY legt Links an
        out.append("open %d %d %d %s %d %s" % (t, random.choice([0, 4800, 9600, 115200]), ri(0, 1), host, port, p))
print("\n".join(out[:N]))
