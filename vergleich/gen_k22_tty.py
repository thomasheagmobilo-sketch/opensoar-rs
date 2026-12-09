#!/usr/bin/env python3
# Eingaben fuer drv_k22_tty (Device/Port/TTYEnumerator.cpp, Protokoll siehe vergleich/drv_k22_tty.cpp). Aufruf: gen_k22_tty.py [anzahl]
# Erzwingt: Verzeichnis fehlt (FAILED), leeres Verzeichnis, Pseudo-Terminals (ttya0..ttyez, ttyp0..ttyzf), "tty" allein, "tty0..",
# "rfcomm*", Namen mit 58/59/60 Zeichen (Kuerzung bei 64 Byte), Symlinks auf Zeichengeraet / Datei / ins Leere, Ordner.
import random, os, sys
random.seed(int(os.environ.get("SEED", "22")))
N = int(sys.argv[1]) if len(sys.argv) > 1 else 2000
ri = random.randint
H = lambda s: s.encode('latin-1').hex()
def name():
    r = ri(0, 14)
    if r == 0: return "tty"
    if r == 1: return "tty" + random.choice("abcdepqrstuvwxyz") + random.choice("0123456789abcdefghz")
    if r == 2: return "tty" + str(ri(0, 20))
    if r == 3: return "tty" + random.choice(["USB", "ACM", "S", "AMA", "XRUSB"]) + str(ri(0, 9))
    if r == 4: return "rfcomm" + str(ri(0, 5))
    if r == 5: return "rfcomm"
    if r == 6: return "tty" + "x" * random.choice([55, 56, 57, 58, 60, 100])
    if r == 7: return "rfcomm" + "y" * random.choice([52, 53, 54, 55, 80])
    if r == 8: return "tty" + random.choice("abcdepqrstuvwxyz") + random.choice("0123456789abcdefg") + random.choice(["", "x"])
    if r == 9: return random.choice(["ttyA", "ttyZ", "tt", "TTY0", "rfcom", "null", "random", "console", "ptmx"])
    if r == 10: return "tty" + random.choice("fgmnoz") + random.choice("0123456789")
    return "tty" + "".join(random.choice("abcdefABCxyz019") for _ in range(ri(1, 6)))
out = ["enum", "mkdv", "enum"]
while len(out) < N:
    r = ri(0, 9)
    if r <= 5: out.append("mk %s %s" % (H(name()), random.choice("cccfdbn")))
    elif r == 6: out.append("rm " + H(name()))
    elif r <= 8: out.append("enum")
    elif ri(0, 7) == 0: out += ["rmdv", "enum", "mk %s c" % H("ttyUSB0"), "mkdv"]
    else: out.append("enum")
print("\n".join(out[:N]))
