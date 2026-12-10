#!/usr/bin/env python3
# Erzeugt Testeingaben fuer drv_k20_warn (ProtectedAirspaceWarningManager + AirspaceWarningCopy, Welle k20).
# Aufruf: gen_k20_warn.py [anzahl] > eingaben.txt ; Zeilenaufbau siehe drv_k20_warn.cpp.
import random, struct, sys, os, math
random.seed(int(os.environ.get("SEED", "20")))
N = int(sys.argv[1]) if len(sys.argv) > 1 else 2000
ri = random.randint; ch = random.choice; rr = random.random
hd = lambda x: struct.pack('>d', float(x)).hex()
R = 6371000.0

def wcfg():
    bits = "".join("1" if rr() < .85 else "0" for _ in range(47)) if rr() < .6 else "1" * 47
    return [str(ch([0, 5, 30, 60, 120, 600, 4294967295])), str(ri(0, 1)), str(ch([0, 1, 30, 60, 300, 4294967295])), str(ch([0, 50, 100, 500, 100000])), bits]

def polar():
    inv = 1 if rr() < .05 else 0
    return [str(inv), hd(ch([0.0, 0.5, 1.0, 2.5, 5.0])), hd(ch([0.7, 0.9, 1.0])), hd(ch([0.0, 0.3, 1.0]))]

def fs(lat, lon, alt, agl, t, gs, trk, vario):
    return [hd(lon), hd(lat), hd(alt), hd(agl), hd(ch([0.0, 0.5, 1.0])), hd(t), hd(gs), hd(trk), hd(vario)]

def pos_after(lat, lon, trk, d):
    lat2 = lat + math.cos(trk) * d / R
    lon2 = lon + math.sin(trk) * d / (R * max(0.05, math.cos(lat)))
    return lat2, lon2

def airspaces(mode):
    """Liste von (id, lat, lon, r, cls, days, base, top), Mittelpunkt, Radius-Bereich"""
    lat0 = ch([0.8, 0.0, 1.2, -0.5, 1.5]) + rr() * .01
    lon0 = ch([0.1, 0.0, -2.0, 3.0]) + rr() * .01
    out = []
    if mode == "flood":       # >64 Lufträume, gleiche Mitte (Inside/Warning-Flut, Kapazität 64)
        n = ri(66, 90)
        for i in range(n):
            out.append((i, lat0, lon0, 500.0 + 40 * i + rr() * 30, ch([1, 2, 3, 4, 7, 8, 12, 16, 19, 20]), ch([-1, -1, -1, 100]), ch([0.0, -100.0, 0.0]), ch([5000.0, 8000.0, 12000.0])))
    elif mode == "locs":      # >32 Warnungen mit Ort, getrennte Kreise (locations-Kapazität 32)
        n = ri(34, 45)
        for i in range(n):
            dl = (i % 8) * 0.0006
            out.append((i, lat0 + 0.00025 * (i // 8), lon0 + dl, 150.0 + rr() * 50, ch([1, 2, 3, 4, 7, 8]), -1, 0.0, 6000.0))
    else:
        n = ri(1, 6)
        for i in range(n):
            out.append((i, lat0 + (rr() - .5) * .02, lon0 + (rr() - .5) * .02, ch([300.0, 1000.0, 3000.0, 5000.0, 12000.0, 0.0, 1e7]) * (0.5 + rr()),
                        ri(1, 20), ch([-1, -1, 0, 3, 6, 100, 101]),
                        ch([0.0, -500.0, 500.0, 1000.0, 1e9, -1e9, 1e300]), ch([3000.0, 6000.0, 100000.0, 1e9, 0.0, -1e9, 1e300])))
    return lat0, lon0, out

def line():
    mode = ch(["n"] * 10 + ["flood"] * 2 + ["locs"] * 2)
    lat0, lon0, aas = airspaces(mode)
    cfg = wcfg()
    if mode != "n": cfg = ["0", "0", "0", "0", "1" * 47] if rr() < .1 else ["300", "1", ch(["60", "30"]), "100", "1" * 47]
    ptg = ch([0.0, 5.0, 30.0, 60.0, 100.0]); ptf = ch([0.0, 5.0, 30.0, 60.0])
    gs = ch([0.0, 10.0, 30.0, 45.0, 80.0]); trk = rr() * 2 * math.pi
    # Start ausserhalb oder innerhalb
    if mode == "flood": dist = ch([0.0, 0.0, 1500.0, 3000.0, 20000.0])
    elif mode == "locs": dist = ch([300.0, 600.0])
    else: dist = ch([0.0, 500.0, 2000.0, 8000.0, 50000.0])
    la, lo = pos_after(lat0, lon0, trk + math.pi, dist)
    if mode == "locs": trk = 0.0; la, lo = lat0 - 0.0012, lon0 + 0.0014   # Flug quer durch die Gitter
    alt = ch([100.0, 1500.0, 2500.0, 5500.0, -50.0, 1e9]); agl = ch([0.0, 100.0, 500.0])
    t = ch([0.0, 100.0, 1e6])
    pl = polar()
    ops = []
    for _ in range(ri(2, 14)):
        r = rr()
        if r < .55:
            dt = ch([0, 1, 1, 5, 5, 10, 30, 60, 4294967295, 100000])
            tn = t + ch([1.0, 1.0, 5.0, 10.0, 0.0, 0.0, -30.0, 100.0, 1e6, 1e12, -1e9, 60.0]) if rr() < .9 else t
            t = tn
            d = gs * max(0.0, ch([1.0, 5.0, 10.0, 30.0]))
            la, lo = pos_after(la, lo, trk, d)
            if rr() < .1: trk = rr() * 2 * math.pi
            ops.append(["u"] + fs(la, lo, alt + ch([0, 0, 50, -50]), agl, t, gs, trk, ch([0.0, 1.0, -2.0])) + [str(ri(0, 1)), str(dt)])
        elif r < .65: ops.append(["ack", str(ri(0, len(aas) + 1) % len(aas))])
        elif r < .72: ops.append(["ackw", str(ri(0, len(aas) - 1)), str(ri(0, 1))])
        elif r < .79: ops.append(["acki", str(ri(0, len(aas) - 1)), str(ri(0, 1))])
        elif r < .85: ops.append(["ackd", str(ri(0, len(aas) - 1)), str(ri(0, 1))])
        elif r < .88: ops.append(["acka"])
        elif r < .91: ops.append(["clear"])
        elif r < .93: ops.append(["rst"] + fs(la, lo, alt, agl, t, gs, trk, 0.0))
        elif r < .96: ops.append(["act", str(ri(0, 6))])
        elif r < .98: ops.append(["pol"] + polar())
        else: ops.append(["gad", str(ri(0, len(aas) - 1))])
    toks = ["warn"] + cfg + [hd(ptg), hd(ptf)] + pl + fs(la, lo, alt, agl, 0.0 if rr() < .8 else t, gs, trk, 0.0)
    toks += [str(len(aas))]
    for (i, a, o, r, c, dy, b, tp) in aas:
        toks += [str(i), hd(o), hd(a), hd(r), str(c), str(dy), hd(b), hd(tp)]
    toks += [str(len(ops))]
    for op in ops: toks += op
    return " ".join(toks)

print("\n".join(line() for _ in range(N)))
