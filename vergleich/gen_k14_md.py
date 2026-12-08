#!/usr/bin/env python3
# Zufallseingaben für drv_k14_md (MultipleDevices). Aufruf: gen_k14_md.py N [Saat]
import random, sys
N = int(sys.argv[1]) if len(sys.argv) > 1 else 2000
R = random.Random(int(sys.argv[2]) if len(sys.argv) > 2 else 14)
def dbl():
    return R.choice(["0", "1", "-1", "0.5", "1.5", "nan", "inf", "-inf", "1e300", "-0", "%.6f" % R.uniform(-1000, 1000), "%.3f" % R.uniform(0, 3)])
def khz():
    return R.choice([0, 118000, 118005, 118020, 121500, 123450, 136995, 137000, 117995, 119000, 122500, 118025, 130000, R.randrange(118000, 137000), R.randrange(0, 200000)])
def name():
    return R.choice(["-", "A", "Tower", "Lyon", "x_y"])
def cmd(ids):
    k = R.random()
    if k < 0.06: return "tk"
    if k < 0.12: return "op"
    if k < 0.16: return "cl"
    if k < 0.21: return "ar"
    if k < 0.26: return "hv"
    if k < 0.31: return "vw" + R.choice(["$PDVSC,S,x*00", "A", "hello"])
    if k < 0.35: return "mc" + dbl()
    if k < 0.39: return "bg" + dbl()
    if k < 0.43: return "bl%s:%s" % (dbl(), dbl())
    if k < 0.47: return "vo%d" % R.choice([0, 1, 50, 100, 4294967295, R.randrange(0, 200)])
    if k < 0.50: return "pe"
    if k < 0.56: return "af%d:%s" % (khz(), name())
    if k < 0.62: return "sf%d:%s" % (khz(), name())
    if k < 0.66: return "tc%d" % R.choice([0, 1200, 7000, 4096, 65535, R.randrange(0, 4096)])
    if k < 0.70: return "qn" + dbl()
    if k < 0.74: return "su%d" % R.randrange(-5, 100)
    if k < 0.78: return "cu%d:%d" % (R.randrange(-5, 100), R.randrange(-5, 100))
    if k < 0.84: return "al%d" % R.choice(ids)
    if k < 0.89: return "rl%d" % R.choice(ids + [9])
    if k < 0.94: return "ps"
    return "pr" + R.choice(["boom", "", "x y"[0:1], "Err"])
out = []
for _ in range(N):
    ids = [1, 2, 3, 4, 5, 6]
    mask = "".join(R.choice("01") for _ in range(6)) if R.random() < 0.9 else R.choice(["000000", "111111"])
    cs = [cmd(ids) for _ in range(R.randrange(1, 14))]
    if R.random() < 0.3:   # Doppeleintrag (Release ohne assert): Entfernen muss ALLE Eintraege loeschen
        i = R.choice(ids); cs += ["al%d" % i, "al%d" % i, "rl%d" % i, "ps", "pr%s" % R.choice(["a", "b"])]
    out.append("md 0 %s 0 - %s %s" % (R.choice(["0"] * 6 + [str(R.randrange(1, 12))]), mask, " ".join(cs)))
print("\n".join(out))
