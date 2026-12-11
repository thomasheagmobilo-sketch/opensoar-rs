#!/usr/bin/env python3
# Eingaben für den Differenztreiber w27_ptm (ProtectedTaskManager): N Fälle, je eine Zeile "neu" und danach eine Zeile je Operation.
# Gleitkommazahlen als 16 Hexziffern (Bitmuster).
import math, random, struct, sys

def h(x):
    return "%016x" % struct.unpack("<Q", struct.pack("<d", float(x)))[0]

def fall(r, out):
    fac = r.choice([0, 0, 1, 1, 2, 3])
    ntask = r.randint(2, 5)
    lat, lon = 50.0, 10.0
    pts = [(lat, lon)]
    for _ in range(ntask - 1):
        a = r.uniform(0, 2 * math.pi)
        d = r.uniform(0.05, 0.18)
        lat += d * math.cos(a)
        lon += d * math.sin(a) * 1.5
        pts.append((lat, lon))
    wps = [(p[0], p[1], r.uniform(100, 600), r.choice([0, 0, 1, 2, 3])) for p in pts]
    for _ in range(r.randint(1, 6)):
        p = r.choice(pts)
        wps.append((p[0] + r.uniform(-0.15, 0.15), p[1] + r.uniform(-0.2, 0.2), r.uniform(100, 900), r.choice([0, 1, 2, 2])))
    nwp = len(wps)
    rs, rt, rf = (r.choice([400.0, 1000.0, 3000.0, 8000.0]) for _ in range(3))
    req_arm = r.randint(0, 1)
    score_exit = r.randint(0, 1)
    fai_s = 1 if r.random() < 0.45 else 0
    fai_f = fai_s if r.random() < 0.8 else 1 - fai_s
    max_h = r.choice([0, 0, 1500, 5000])
    aatmin = r.choice([0, 600, 3600, 10800])
    terrain = 1 if r.random() < 0.5 else 0
    tmode = r.choice([0, 0, 1, 2])
    ntp = ntask if r.random() < 0.9 else r.randint(0, ntask)
    t = ["neu", str(fac), str(nwp)]
    for w in wps:
        t += [h(w[0]), h(w[1]), h(w[2]), str(w[3])]
    t += [str(ntp), h(rs), h(rt), h(rf), str(req_arm), str(score_exit), str(fai_s), str(fai_f), str(max_h), str(aatmin),
          str(terrain), str(tmode), h(r.choice([0.0, 0.5, 1.5, 3.0]))]
    out.append(" ".join(t))

    clock = [36000.0]

    def fly(pos, alt):
        clock[0] += r.choice([1, 5, 30, 120, 600])
        return "fly %s %s %s %s %s %s %s %s %d" % (
            h(pos[0]), h(pos[1]), h(alt), h(clock[0]), h(r.uniform(5, 60)), h(r.uniform(0, 360)),
            h(r.uniform(0, 360)), h(r.choice([0.0, 3.0, 12.0])), r.randint(0, 3) != 0)

    def zufall():
        k = r.randrange(24)
        if k == 0:
            return "polar %s %s %s %d" % (h(r.choice([0.0, 0.5, 2.0, 4.0])), h(r.choice([1.0, 0.8])), h(r.choice([0.0, 0.5])), r.random() < 0.85)
        if k == 1:
            def z():
                return r.choice([-1, 0, 599, 600, 700, 1439])
            return "span %d %d" % (z(), z())
        if k == 2:
            return "pev %d %d %d" % (r.choice([0, 36100, 40000]), r.choice([0, 36200]), r.choice([0, 36300, 50000]))
        if k in (3, 4):
            return "lock %d %d" % (r.randint(0, ntask), r.randint(0, 1))
        if k in (5, 6):
            return "inc %d" % r.choice([-2, -1, 1, 1, 2, 10])
        if k in (7, 8, 9):
            return "incarm %d" % r.choice([-1, -1, 0, 1, 1, 2])
        if k == 10:
            return "goto %d" % r.randint(1, nwp)
        if k == 11:
            return "commit %d %d %d %d" % (r.randint(0, 4), r.randint(0, ntask), r.randint(1, nwp), r.randint(0, 1))
        if k == 12:
            return "reset"
        if k == 13:
            return "resettask"
        if k == 14:
            return "abort"
        if k == 15:
            return "resume"
        if k == 16:
            return "setactive %d" % r.randint(0, ntask)
        if k in (17, 18):
            return "arm %d" % r.randint(0, 2)
        if k == 19:
            p = r.choice(pts)
            return "target %d %s %s %d" % (r.randint(0, ntask), h(p[0] + r.uniform(-0.01, 0.01)), h(p[1] + r.uniform(-0.01, 0.01)), r.randint(0, 1))
        if k == 20:
            return "route %d" % r.randint(0, 1)
        if k in (21, 22):
            p = r.choice(pts)
            return "reach %s %s %s %s %d" % (h(p[0] + r.uniform(-0.05, 0.05)), h(p[1] + r.uniform(-0.05, 0.05)), h(r.uniform(200, 3000)), h(r.choice([0, 5000])), r.random() < 0.9)
        return "abfrage"

    base = r.uniform(900, 2800)
    flug_p = r.choice([0.45, 0.65, 0.85])
    idx, frac = 0, 0.0
    for _ in range(r.randint(25, 60)):
        if r.random() >= flug_p:
            out.append(zufall())
            continue
        a = pts[idx % ntask]
        b = pts[(idx + 1) % ntask]
        m = r.random()
        if m < 0.45:
            pos = (a[0] + r.uniform(-0.002, 0.002), a[1] + r.uniform(-0.003, 0.003))
        elif m < 0.75:
            frac = r.choice([0.1, 0.3, 0.5, 0.9, 1.1])
            pos = (a[0] + (b[0] - a[0]) * frac, a[1] + (b[1] - a[1]) * frac)
        else:
            idx += 1
            pos = (b[0] + r.uniform(-0.002, 0.002), b[1] + r.uniform(-0.003, 0.003))
        out.append(fly(pos, max(150.0, base + r.uniform(-900, 300))))

def main():
    n = int(sys.argv[1]) if len(sys.argv) > 1 else 200
    r = random.Random(270)
    out = []
    for _ in range(n):
        fall(r, out)
    print("\n".join(out))

main()
