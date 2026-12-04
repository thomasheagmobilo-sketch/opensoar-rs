#!/usr/bin/env python3
import math
import random
import struct
import sys

random.seed(42)
N = int(sys.argv[1]) if len(sys.argv) > 1 else 2000
h = lambda x: struct.pack('>d', float(x)).hex()
i = lambda x: str(int(x))


def wco():
    a = random.uniform(0.0004, 0.001)
    b = -random.uniform(0.04, 0.08)
    c = random.uniform(0.1, 0.4)
    v = [30.0, 45.0, 60.0]
    out = [h(x) for x in v]
    out += [h(-(a * x * x + b * x + c)) for x in v]
    return out


def vw():
    v = [8.0, 15.0, 25.0]
    a, b, c = 0.00157, -0.0734, 1.48
    scale = random.uniform(0.9, 1.1)
    out = []
    for x in v:
        w = (a * x * x + b * x + c) * scale + random.uniform(-0.02, 0.02)
        out.extend([x, max(0.05, w)])
    return out


def slice_tokens(n=1, time=1.0, dt=1.0):
    return [random.uniform(-1.0, 5.0), random.uniform(-1.0, 5.0),
            random.uniform(0.0, n * 2.0), time, dt]


out = []

for _ in range(N):
    mc = random.choice([0.0, random.uniform(0.2, 4.0), random.uniform(0.5, 3.0)])
    bugs = random.uniform(0.6, 1.0)
    ballast = random.uniform(0.0, 40.0)
    v = random.uniform(15.0, 32.0)
    vmax = random.uniform(60.0, 90.0)
    dist = random.uniform(100.0, 30000.0)
    bearing = random.uniform(-math.pi, math.pi)
    htarget = random.uniform(0.0, 1500.0)
    alt = htarget + random.uniform(-200.0, 3000.0)
    windb = random.uniform(-8.0, 8.0)
    windn = random.uniform(-8.0, 8.0)
    track = random.uniform(-math.pi, math.pi)
    flag = random.randint(0, 1)

    out.append("glidesettings")
    out.append("polarcoeff " + " ".join(h(x) for x in vw() + [
        random.uniform(10.0, 30.0), random.uniform(0.5, 6.0),
        random.uniform(15.0, 35.0), random.uniform(1.0, 8.0)]))

    out.append("glidepolar " + " ".join(h(x) for x in [
        mc, bugs, ballast, vmax, random.uniform(0.7, 1.1),
        random.choice([mc, random.uniform(0.0, 3.0)]), v,
        random.uniform(0.9, 1.4), random.uniform(8.0, 25.0),
        random.uniform(0.0, 1.0), random.uniform(0.1, 0.9),
        random.uniform(-3.0, 3.0), random.uniform(-3.0, 3.0),
        random.uniform(-2.0, 3.0)]))
    out.append("glidepolarmass " + " ".join(h(x) for x in [
        mc, random.uniform(8.0, 16.0), random.uniform(250.0, 400.0),
        random.uniform(200.0, 350.0), random.uniform(60.0, 120.0),
        random.uniform(0.0, 1.0), random.uniform(0.0, 60.0)] + vw()))
    out.append("glidepolarinvalid " + h(mc))
    out.append("glidepolarmisc " + " ".join(h(x) for x in [
        mc, bugs, ballast, dist, bearing, htarget, alt, windb, windn,
        track, random.uniform(-4.0, 5.0), random.uniform(-12.0, 12.0),
        random.uniform(-2.0, 4.0), htarget + random.uniform(-300.0, 2000.0),
        random.uniform(-8.0, 8.0), random.uniform(-8.0, 8.0)]))

    out.append("glidestate " + " ".join(h(x) for x in [
        dist, bearing, htarget, alt, windb, windn, v,
        random.uniform(0.0, 120.0), random.uniform(-8.0, 8.0),
        random.uniform(-8.0, 8.0)]))
    out.append("glideresult " + " ".join([
        h(mc), h(dist), h(bearing), h(htarget), h(alt), h(windb), h(windn),
        h(v), i(flag), h(random.uniform(15.0, 32.0)), h(dist * 0.6),
        h(bearing + 0.3), h(htarget + 50.0), h(alt - 100.0),
        h(-windb), h(-windn)]))

    out.append("instant " + " ".join(h(x) for x in [
        mc, dist, bearing, random.uniform(-12.0, 12.0),
        random.uniform(-500.0, 500.0), track, random.uniform(10.0, 40.0),
        random.uniform(-3.0, 5.0), random.choice([mc, v]), windb, windn]))
    out.append("maccready " + " ".join([
        h(mc), h(bugs), h(ballast), h(dist), h(bearing), h(htarget), h(alt),
        h(windb), h(windn), h(v), h(random.uniform(-3.0, 5.0)), i(flag)]))

    out.append("gluestate " + " ".join(h(x) for x in [
        dist, bearing, htarget, random.uniform(0.0, 1000.0),
        random.uniform(0.0, 5000.0), random.uniform(-0.2, 0.2),
        random.uniform(-0.2, 0.2), alt, windb, windn,
        random.uniform(-3.0, 5.0)]))
    lon1 = random.uniform(-0.1, 0.1)
    lat1 = random.uniform(-0.1, 0.1)
    lon2 = lon1 + random.uniform(-0.05, 0.05)
    lat2 = lat1 + random.uniform(-0.05, 0.05)
    out.append("tasksolution " + " ".join([
        h(lon1), h(lat1), h(lon2), h(lat2), h(htarget), h(alt),
        h(windb), h(windn), h(mc), i(flag)]))
    out.append("gradient " + " ".join(h(x) for x in [
        random.uniform(-0.3, 0.3), random.uniform(-2.0, 2.0),
        random.choice([0.0, random.uniform(-0.2, 0.2)])]))

    ac_time = random.uniform(0.0, 5000.0)
    ac_lat = random.uniform(-0.2, 0.2)
    ac_lon = random.uniform(-0.2, 0.2)
    out.append("aircraft " + " ".join([
        h(ac_time), h(ac_lat), h(ac_lon), h(alt), h(random.uniform(0.0, 1.0)),
        h(random.uniform(0.0, 500.0)), h(random.uniform(10.0, 40.0)),
        h(random.uniform(10.0, 40.0)), h(random.uniform(-3.0, 5.0)),
        h(random.uniform(-3.0, 5.0)), h(track), h(random.uniform(0.9, 1.4)),
        h(windb), h(windn), h(random.randint(0, 1)),
        str(round(random.uniform(0.5, 5.0), 3))]))
    out.append("tracehistory " + " ".join(h(x) for x in [
        random.uniform(0.0, 5000.0), random.uniform(-3.0, 5.0),
        random.uniform(-3.0, 5.0)]))

    cutoff = random.uniform(10.0, 30.0)
    dtf = random.uniform(0.5, 2.0)
    t1 = random.uniform(0.0, 2000.0)
    lat = random.uniform(-0.001, 0.001)
    lon = random.uniform(-0.001, 0.001)
    sf = [cutoff, dtf, t1]
    for k in range(3):
        sf.extend([lat + k * random.uniform(0.0001, 0.0006),
                   lon + k * random.uniform(0.0001, 0.0006),
                   alt + k * random.uniform(-10.0, 10.0),
                   random.uniform(10.0, 40.0), track + k * 0.01,
                   random.uniform(-2.0, 4.0)])
    out.append("aircraftstatefilter " + " ".join(h(x) for x in sf))

    out.append("thermalslice " + " ".join(h(x) for x in [
        random.uniform(-1.0, 5.0), random.uniform(-1.0, 5.0),
        random.uniform(0.0, 3.0), random.uniform(0.0, 200.0),
        random.uniform(0.5, 10.0), random.uniform(-1.0, 5.0),
        random.uniform(-1.0, 5.0), random.uniform(0.0, 200.0),
        random.uniform(5.0, 40.0)]))

    band_args = [random.uniform(0.0, 500.0), random.uniform(5.0, 40.0)]
    for k in range(8):
        band_args.extend(slice_tokens(3, 10.0 + k * random.uniform(5.0, 20.0),
                                      random.uniform(0.5, 15.0)))
    band_args.extend([random.uniform(-1.0, 5.0), random.uniform(0.0, 3.0),
                      random.uniform(-1.0, 5.0), random.uniform(0.0, 200.0),
                      random.uniform(0.5, 10.0), random.uniform(600.0, 1200.0),
                      random.uniform(0.0, 300.0)])
    out.append("thermalband " + " ".join(h(x) for x in band_args))

    tb = []
    th0 = random.uniform(0.0, 500.0)
    tt0 = random.uniform(0.0, 100.0)
    for k in range(6):
        tb.extend([tt0 + k * random.uniform(5.0, 25.0),
                   th0 + k * random.uniform(20.0, 60.0)])
    out.append("thermalencounterband " + " ".join(h(x) for x in tb))

    coll = []
    for k in range(8):
        coll.extend(slice_tokens(3, 10.0 + k * 20.0, random.uniform(1.0, 10.0)))
    for k in range(4):
        coll.extend(slice_tokens(2, 20.0 + k * 30.0, random.uniform(1.0, 10.0)))
    coll.extend([random.uniform(0.0, 500.0), random.uniform(0.0, 100.0)])
    out.append("thermalencountercollection " + " ".join(h(x) for x in coll))

    vals = random.sample([3, 7, 11, 19, 23, 29, 31, 37], 4)
    vals.sort()
    out.append("dijkstra " + " ".join(map(i, [0, 0, 1, 0, vals[0], 1, 1,
                                               vals[1], 2, 0, vals[2], 2, 1,
                                               vals[3]])))
    out.append("navdijkstra " + i(random.randint(2, 4)))
    ops = []
    for _q in range(random.randint(10, 60)):
        if random.random() < 0.3:
            ops += ["1", "0", "0", "0", "0", "0"]
        else:
            ops += ["0", str(random.randint(0, 3)), str(random.randint(0, 7)),
                    str(random.randint(0, 3)), str(random.randint(0, 7)),
                    str(random.randint(0, 40))]
    out.append("dijkstra2 " + str(len(ops) // 6) + " " + " ".join(ops))
    gm_mask = random.randint(0, 31)
    out.append("glidemisc2 " + " ".join([
        h(abs(mc)), i(gm_mask), h(random.uniform(-15.0, 15.0)),
        h(-random.uniform(5.0, 30.0) if (gm_mask & 4 and random.random() < 0.5) else random.uniform(0.0, 3.0)),
        h(random.uniform(50.0, 90.0)), h(dist), h(bearing),
        h(random.choice([htarget, alt + random.uniform(10.0, 800.0)])), h(alt),
        h(windb), h(windn), h(v), h(random.uniform(5.0, 15.0))] + wco()))
    out.append("tasksolution2 " + " ".join(h(x) for x in [
        dist, bearing, dist * 0.7, bearing + 0.2, random.uniform(0.0, 500.0),
        random.choice([0.0, 300.0, 1000.0]), alt, windb, windn, mc]))
    def gres():
        valid = random.choice([0, 0, 0, 1, 2, 3])
        ma = random.uniform(0.0, 1500.0)
        hg = random.uniform(0.0, 800.0)
        ph = random.uniform(0.0, 800.0)
        return [i(valid), h(random.uniform(0.0, 80000.0)), h(random.uniform(0.0, 6.28)),
                h(ma), h(random.uniform(-500.0, 800.0)), h(random.uniform(0.0, 1500.0)),
                h(random.uniform(-500.0, 800.0)), h(ph), h(hg), h(random.uniform(0.0, 300.0)),
                h(random.uniform(0.0, 3000.0)), h(random.uniform(0.0, 3000.0)),
                h(random.uniform(25.0, 60.0)),
                h(random.choice([0.0, random.uniform(0.0, 20.0)])),
                h(random.choice([0.0, random.uniform(-3.0, 3.0)]))]
    out.append("glideadd " + " ".join(gres() + gres()))
    out.append("scanpt " + " ".join(map(i, [random.randint(0, 3), random.randint(0, 100), random.randint(0, 65534)])))
    out.append("navdijkstra2 " + " ".join(map(i, [random.randint(2, 4), random.randint(0, 2), random.choice([0, 1, 2, 20])])))

# cova: zusätzlicher Zufallsstrom, damit die bisherigen Fälle unverändert bleiben
rnd2 = random.Random(4242)
R = rnd2.uniform
for _n in range(1200):
    mc = rnd2.choice([0.0, 0.0, R(0.2, 4.0), R(0.5, 3.0), 0.05])
    dist = rnd2.choice([0.0, 0.0, R(100.0, 30000.0), R(1.0, 500.0)])
    htarget = R(0.0, 1500.0)
    alt = htarget + rnd2.choice([R(-400.0, -1.0), R(0.0, 3000.0), 0.0, -1e-9])
    # Wind: auch stärker als v_best_ld (Wind excessive) und sehr stark
    w = rnd2.choice([R(-8.0, 8.0), R(-40.0, 40.0), R(-80.0, 80.0)])
    wn = rnd2.choice([R(-8.0, 8.0), R(-40.0, 40.0)])
    if mc <= 0.0:
        # OptimiseGlide (mc<=0) bricht im Original bei extremem Wind mit assert(xmin < xmax) ab -> UB, nicht erzwingen
        w, wn = R(-8.0, 8.0), R(-8.0, 8.0)
    out.append("glidex " + " ".join(h(x) for x in [
        mc, rnd2.choice([1.0, R(0.6, 1.0)]), rnd2.choice([0.0, R(0.0, 40.0)]), dist,
        R(-math.pi, math.pi), htarget, alt, w, wn,
        rnd2.choice([1.0, R(-2.0, 3.0), 0.0]), R(-3.0, 5.0) + rnd2.choice([0.0, 4.0]),
        R(15.0, 32.0), rnd2.choice([R(-0.5, 1.5), 0.5, 1.5, -1.0]),
        rnd2.choice([R(0.0, 1.0), 0.05, 0.1, 0.9, 0.95, 0.5]),
        rnd2.choice([R(-8.0, 8.0), R(-120.0, 120.0), 0.0, -60.0]), rnd2.choice([R(-8.0, 8.0), 0.0, R(-120.0, 120.0)]),
        R(0.6, 1.0), R(0.0, 1.5), R(-math.pi, math.pi), R(0.0, 300.0)]) +
        " " + " ".join(map(i, [rnd2.randint(0, 1), rnd2.randint(0, 1), 1 if _n % 11 == 0 else 0])))

for _n in range(600):
    nops = rnd2.randint(1, 80)
    toks = [str(nops)]
    for _k in range(nops):
        toks += [str(rnd2.choice([0, 0, 0, 1, 2, 3])), h(R(-5.0, 5.0))]
    toks.append(h(rnd2.choice([0.0, R(0.0, 5000.0), 0.001])))
    out.append("tracehistory2 " + " ".join(toks))

for _n in range(500):
    dtf = rnd2.choice([R(0.5, 2.0), R(0.5, 2.0), -3.0, 0.0, 70.0, 31.0, 0.0001])
    sf = [R(10.0, 30.0), dtf, R(0.0, 2000.0)]
    lat = R(-0.001, 0.001); lon = R(-0.001, 0.001)
    for k in range(3):
        step = rnd2.choice([R(0.0001, 0.0006), 0.00002, 0.0])
        sf.extend([lat + k * step, lon + k * step, 1000.0 + k * R(-10.0, 10.0),
                   R(10.0, 40.0), R(-3.0, 3.0), R(-2.0, 4.0)])
    sf.append(rnd2.choice([R(0.0, 30.0), 0.0, 1.0]))
    out.append("aircraftstatefilter2 " + " ".join(h(x) for x in sf))

for _n in range(700):
    kind = rnd2.choice(["norm", "norm", "low", "high", "emptyA", "shortB", "bigdelta", "dh2", "big"])
    na = rnd2.randint(2, 12)
    nb = rnd2.randint(2, 12)
    dha = rnd2.choice([50.0, 100.0, 100.0, 75.0])
    dhb = dha
    ha = rnd2.choice([0.0, 100.0, 400.0, R(0.0, 500.0)])
    hb = ha
    if kind == "low":
        hb = ha - dha * rnd2.randint(1, 6) - R(0.0, 40.0)
    elif kind == "high":
        hb = ha + dha * rnd2.randint(1, 8) + R(0.0, 40.0)
    elif kind == "emptyA":
        na = 0
    elif kind == "shortB":
        nb = rnd2.choice([0, 1])
    elif kind == "bigdelta":
        hb = ha - dha * rnd2.randint(20, 70)
        na = rnd2.randint(10, 30)
    elif kind == "dh2":
        dhb = rnd2.choice([25.0, 200.0, 50.0, 150.0])
        hb = ha + dha * rnd2.randint(0, 3)
    elif kind == "big":
        na = rnd2.randint(30, 60)
        nb = rnd2.randint(30, 60)
        hb = ha + dha * rnd2.randint(0, 5)
    toks = [str(na), str(nb), h(ha), h(hb), h(dha), h(dhb)]
    for k in range(na):
        toks += [h(x) for x in [R(-1.0, 5.0), R(-1.0, 5.0), R(0.0, 4.0), 10.0 * k, R(5.0, 20.0)]]
    for k in range(nb):
        toks += [h(x) for x in [R(-1.0, 5.0), R(-1.0, 5.0), R(0.0, 4.0), 10.0 * k + 20.0, R(5.0, 20.0)]]
    out.append("thermalcoll2 " + " ".join(toks))

fixed = [
    "glidepolar " + " ".join(h(x) for x in [0.0, 1.0, 0.0, 75.0, 1.0, 0.0,
        20.0, 1.0, 10.0, 0.5, 0.5, 0.0, 0.0, 0.0]),
    "glidepolar " + " ".join(h(x) for x in [0.5, 0.6, 1.0, 75.0, 1.0, 0.5,
        20.0, 1.0, 30.0, 0.5, 0.5, 0.0, 0.0, 0.0]),
    "glidepolarmass " + " ".join(h(x) for x in [
        1.5, 10.0, 300.0, 250.0, 90.0, 0.0, 0.0] + vw()),
    "glidepolarmass " + " ".join(h(x) for x in [
        1.5, 10.0, 300.0, 250.0, 90.0, 1.0, 90.0] + vw()),
    "glidepolarmisc " + " ".join(h(x) for x in [
        0.0, 1.0, 0.0, 5000.0, 0.0, 100.0, 800.0, 0.0, 45.0, 0.0,
        -5.0, 30.0, 0.0, 200.0, 0.0, 0.0]),
    "glidestate " + " ".join(h(x) for x in [
        5000.0, 0.0, 100.0, 800.0, 0.0, 40.0, 20.0, 100.0, 0.0, 0.0]),
    "glideresult " + " ".join([
        h(0.0), h(1000.0), h(0.0), h(100.0), h(500.0), h(0.0), h(0.0),
        h(20.0), i(0), h(15.0), h(1000.0), h(0.0), h(200.0), h(300.0),
        h(0.0), h(0.0)]),
    "maccready " + " ".join([
        h(0.0), h(1.0), h(0.0), h(5000.0), h(0.0), h(100.0), h(800.0),
        h(0.0), h(30.0), h(20.0), h(-2.0), i(0)]),
    "gluestate " + " ".join(h(x) for x in [
        1000.0, 0.0, 500.0, 0.0, 100.0, 0.0, 0.0, 200.0, 0.0, 20.0, -3.0]),
    "gradient " + " ".join(h(x) for x in [0.0, 1.0, -1.0]),
    "aircraft " + " ".join([
        h(100.0), h(0.0), h(0.0), h(1000.0), h(0.5), h(50.0), h(25.0),
        h(25.0), h(2.0), h(1.0), h(0.0), h(1.0), h(0.0), h(0.0), h(1.0),
        "2.5"]),
    "aircraftstatefilter " + " ".join(h(x) for x in [
        20.0, 2.0, 100.0, 0.0, 0.0, 1000.0, 20.0, 0.0, 1.0,
        0.0005, 0.0005, 1010.0, 21.0, 0.0, 2.0,
        0.001, 0.001, 1020.0, 22.0, 0.0, 3.0]),
    "thermalslice " + " ".join(h(x) for x in [0.0, 0.0, 0.0, 0.0, 0.0,
                                               0.0, 0.0, 0.0, 10.0]),
    "thermalband " + " ".join(h(x) for x in [
        0.0, 10.0] + [0.0] * 40 + [0.0, 0.0, 0.0, 0.0, 0.0, 500.0, 0.0]),
    "thermalencounterband " + " ".join(h(x) for x in [
        0.0, 1000.0, 10.0, 900.0, 20.0, 800.0,
        30.0, 700.0, 40.0, 600.0, 50.0, 500.0]),
    "thermalencountercollection " + " ".join(h(x) for x in (
        [1.0, 0.0, 0.0, 0.0, 0.0] * 8 +
        [0.0, 0.0, 0.0, 0.0, 0.0] * 4 + [0.0, 0.0])),
    "dijkstra " + " ".join(map(i, [0, 0, 1, 0, 3, 1, 1, 7, 2, 0, 11, 2, 1, 19])),
    "navdijkstra 2",
    "navdijkstra 4",
]

# grz1: Grenzwerte engine_glide (eigener Zufallsstrom, haengt hinten an,
# damit alle bisherigen Ausgabezeilen unveraendert bleiben).
rnd3 = random.Random(70931)
R3 = rnd3.uniform
extra = []


def gadd(cmd, vals):
    extra.append(cmd + " " + " ".join(vals))


def gnum(xs):
    return [h(x) for x in xs]


# --- GlidePolar: MC / Bugs / Ballast / Vmax / Cruise-Effizienz / SetMC ---
def e_gp(mc, bugs, bal, vmax, ce, newmc, v, n, hw, hf, rg, cw, nw, stf):
    gadd("glidepolar", gnum(
        [mc, bugs, bal, vmax, ce, newmc, v, n, hw, hf, rg, cw, nw, stf]))


for mc in [0.0, -0.0, 1e-300, 5.2, 5.3, 10.0, 1e9]:
    e_gp(mc, 1.0, 0.0, 75.0, 1.0, mc, 20.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0)
for bugs in [1.0, 0.999999, 1e-9, 1e-300]:
    e_gp(1.0, bugs, 0.0, 75.0, 1.0, 1.0, 20.0, 1.0, 0.0, 0.5, 0.5, 0.0, 0.0, 0.0)
for bal, vmax in [(0.0, 75.0), (-0.0, 75.0), (1.0, 75.0), (40.0, 75.0),
                  (1e9, 1e9), (1e300, 1e300)]:
    e_gp(1.0, 1.0, bal, vmax, 1.0, 1.0, 20.0, 1.0, 0.0, 0.5, 0.5, 0.0, 0.0, 0.0)
for ce in [0.0, -0.0, -1.0, 0.5, 1e9, -1e9]:
    e_gp(1.0, 1.0, 0.0, 75.0, ce, 1.0, 20.0, 1.0, 0.0, 0.5, 0.5, 0.0, 0.0, 0.0)
for newmc in [0.0, -0.0, 5.2, 10.0, 1e9]:
    e_gp(1.0, 1.0, 0.0, 75.0, 1.0, newmc, 20.0, 1.0, 0.0, 0.5, 0.5, 0.0, 0.0, 0.0)
for v in [0.0, -0.0, -1.0, 1e9, 1e300]:
    e_gp(1.0, 1.0, 0.0, 75.0, 1.0, 1.0, v, 1.0, 0.0, 0.5, 0.5, 0.0, 0.0, 0.0)
for n in [0.0, 1.0, -1.0, 1e9]:
    e_gp(1.0, 1.0, 0.0, 75.0, 1.0, 1.0, 20.0, n, 0.0, 0.5, 0.5, 0.0, 0.0, 0.0)
for hw in [0.0, -0.0, 1.0, -1.0, 10.0, -10.0]:
    e_gp(1.0, 1.0, 0.0, 75.0, 1.0, 1.0, 20.0, 1.0, hw, 0.5, 0.5, 0.0, 0.0, 0.0)
for hf in [0.0, 1.0, -1.0, 2.0, 1e9, -0.0]:
    for rg in [0.0, 0.1, 0.9, 1.0, -1.0, 1e9, -0.0]:
        e_gp(1.5, 1.0, 0.0, 75.0, 1.0, 1.5, 20.0, 1.0, 0.0, hf, rg, 0.0, 0.0, 0.0)
for stf in [0.0, -0.0, 1e9, -1e9]:
    e_gp(1.5, 1.0, 0.0, 75.0, 1.0, 1.5, 20.0, 1.0, 0.0, 0.5, 0.5, 0.0, 0.0, stf)

# --- GlidePolar Masse / Ballast / Referenzmasse ---
def e_gpm(mc, wing, refm, emptym, crewm, ratio, litres, cf):
    gadd("glidepolarmass", gnum(
        [mc, wing, refm, emptym, crewm, ratio, litres] + list(cf)))


_coef = (30.0, 1.0, 45.0, 2.0, 60.0, 5.0)
for wing in [0.0, -0.0, -1.0, 1.0, 1e9]:
    e_gpm(1.5, wing, 300.0, 300.0, 90.0, 0.3, 10.0, _coef)
for refm in [1e-300, 1.0, 300.0, 1e300]:
    e_gpm(1.5, 10.0, refm, 300.0, 90.0, 0.3, 10.0, _coef)
for ratio in [0.0, -0.0, -1.0, 1.0, 1e9]:
    e_gpm(1.5, 10.0, 300.0, 300.0, 90.0, ratio, 10.0, _coef)
for litres in [0.0, -0.0, 1.0, 1e9, 1e300]:
    e_gpm(1.5, 10.0, 300.0, 300.0, 90.0, 0.3, litres, _coef)
for emp in [-0.0, 0.0, 1e-300, 1e300]:
    e_gpm(1.5, 10.0, 300.0, emp, 90.0, 0.3, 10.0, _coef)
e_gpm(1.5, 10.0, 300.0, 300.0, 90.0, 0.3, 10.0, (0, 0, 0, 0, 0, 0))
e_gpm(1.5, 10.0, 300.0, 300.0, 90.0, 0.3, 10.0, (-1, 1, 0, -1, 0, 0))

# --- PolarCoefficients: entartet / negativ / gross ---
for cv in [(30.0, 1.0, 45.0, 2.0, 60.0, 5.0),
           (0.0, 0.0, 0.0, 0.0, 0.0, 0.0),
           (1.0, 1.0, 1.0, 1.0, 1.0, 1.0),
           (-1.0, 1.0, 0.0, -1.0, 0.0, 0.0),
           (1e9, 1e9, -1e9, 1e9, 30.0, -1e9)]:
    gadd("polarcoeff", gnum(list(cv) + [10.0, 1.0, 20.0, 2.0]))

# --- GlideState / GlideSettings (Sicherheitshoehe = htarget) ---
for htarget, alt in [(0.0, 0.0), (-0.0, -0.0), (1e9, 1e9), (-1e9, -1e9),
                     (1e9, -1e9), (-1e9, 1e9)]:
    gadd("glidestate", gnum([5000.0, 0.0, htarget, alt, 0.0, 5.0, 20.0,
                             100.0, 0.0, 1.0]))

# --- GlideState::Remaining (Sicherheitshoehe min_h / Gelaendehoehe) ---
for minh, elev, alt in [(0.0, 0.0, 0.0), (-0.0, -0.0, -0.0),
                        (-1.0, -1.0, -1.0), (1000.0, 1000.0, 1000.0),
                        (1001.0, 1001.0, 1001.0), (1e9, 0.0, 1e9),
                        (0.0, 1e9, 0.0), (-1e9, 0.0, 1e9),
                        (1e9, -1e9, 0.0)]:
    gadd("gluestate", gnum([5000.0, 0.0, elev, minh, 100.0, 0.0, 0.0,
                            alt, 0.0, 10.0, -2.0]))

# --- TaskSolution::GlideSolutionRemaining (Zielhoehe) ---
for te, alt in [(0.0, 0.0), (-0.0, -0.0), (1e9, 1e9), (-1e9, -1e9),
                (1e9, -1e9), (-1e9, 1e9)]:
    gadd("tasksolution", gnum([0.0, 0.0, 0.01, 0.01, te, alt, 0.0, 5.0,
                               1.5]) + [i(0)])

# --- TaskSolution geplant (elev/min_h Grenze) ---
for elev, minh, alt in [(0.0, 0.0, 0.0), (-0.0, -0.0, -0.0),
                        (1e9, 0.0, 1e9), (0.0, 1e9, 0.0), (-1e9, 0.0, 1e9),
                        (1e9, -1e9, 0.0), (1000.0, 1001.0, 1001.0)]:
    gadd("tasksolution2", gnum([5000.0, 0.0, 4000.0, 0.01, elev, minh, alt,
                                0.0, 5.0, 1.5]))

# --- MacCready: MC / Bugs Grenzen ---
for mc in [0.0, -0.0, 1e-300, 5.2, 10.0, 1e9]:
    gadd("maccready", gnum([mc, 1.0, 0.0, 5000.0, 0.0, 100.0, 800.0, 0.0,
                            20.0, 20.0, -2.0]) + [i(0)])
for bugs in [1.0, 0.999999, 1e-9, 1e-300]:
    gadd("maccready", gnum([1.5, bugs, 0.0, 5000.0, 0.0, 100.0, 800.0, 0.0,
                            20.0, 20.0, -2.0]) + [i(0)])

# --- GlideResult::Add / Sicherheitshoehen (gestaffelte min-arrival-Werte) ---
def e_add(a_ok, a_dist, a_ma, a_hg, a_ph, b_ok, b_dist, b_ma, b_hg, b_ph,
          bearing, windb, windn, v):
    def one(ok, dist, ma, hg, ph):
        return ([i(ok)] + gnum([dist, bearing, ma, ma + 500.0, ma - 100.0,
                                ma + 100.0, ph, hg, 0.0, 2000.0, 300.0, v,
                                windb, windn]))
    gadd("glideadd", one(a_ok, a_dist, a_ma, a_hg, a_ph) +
         one(b_ok, b_dist, b_ma, b_hg, b_ph))


for d1, d2 in [(0.0, 0.0), (1000.0, 1000.0), (0.0, 1e9), (1e9, 0.0),
               (-0.0, -0.0)]:
    for ma1, ma2 in [(0.0, 0.0), (-0.0, -0.0), (100.0, 200.0),
                     (1e9, 1e9), (1000.0, 1001.0)]:
        e_add(0, d1, ma1, 50.0, 40.0, 0, d2, ma2, 30.0, 20.0,
              0.0, 0.0, 5.0, 20.0)

# --- MacCready::Solve / Risiko-MC / Speed-to-Fly / Sink n ---
def e_gx(mc, bugs, bal, dist, bearing, htarget, alt, wb, wn, gl, netto,
         v, rh, rg, bwb, bwn, bugs2, bal2, track, litres, drift, block, inv):
    gadd("glidex", gnum([mc, bugs, bal, dist, bearing, htarget, alt, wb, wn,
                         gl, netto, v, rh, rg, bwb, bwn, bugs2, bal2, track,
                         litres]) + [i(drift), i(block), i(inv)])


for rh in [0.0, 1.0, -1.0, 2.0, 1e9, -0.0]:
    for rg in [0.0, 0.1, 0.9, 1.0, -1.0, 1e9, -0.0]:
        e_gx(1.5, 1.0, 0.0, 5000.0, 0.0, 100.0, 800.0, 0.0, 0.0, 1.0, 0.0,
             20.0, rh, rg, 0.0, 5.0, 1.0, 10.0, 0.0, 10.0, 1, 0, 0)
for gl in [0.0, -0.0, -1.0, 1.0, 1e9]:
    e_gx(1.5, 1.0, 0.0, 5000.0, 0.0, 100.0, 800.0, 0.0, 0.0, gl, 0.0, 20.0,
         0.5, 0.5, 0.0, 5.0, 1.0, 10.0, 0.0, 10.0, 1, 0, 0)
for mc, bugs, bal in [(1e9, 1.0, 1e300), (1.5, 1e-300, 1e9),
                      (0.0, 1.0, 1e300), (1e300, 1.0, 0.0)]:
    e_gx(mc, bugs, bal, 5000.0, 0.0, 100.0, 800.0, 0.0, 0.0, 1.0, 0.0, 20.0,
         0.5, 0.5, 0.0, 5.0, 1.0, 10.0, 0.0, 10.0, 1, 0, 1)

# --- SetVMax / SetMC / SetInvalid Grenzen ---
def e_gm2(mc, mask, hw, mc2, vmax, dist, bearing, htarget, alt, wb, wn, v,
          vlow, cf):
    gadd("glidemisc2", [h(mc), i(mask)] + gnum(
        [hw, mc2, vmax, dist, bearing, htarget, alt, wb, wn, v, vlow] +
        list(cf)))


for vmax in [75.0, 1e9, 1e300]:
    e_gm2(1.5, 0, 0.0, 1.5, vmax, 5000.0, 0.0, 100.0, 800.0, 0.0, 0.0,
          20.0, 10.0, _coef)
for mc2 in [-1.0, -1e9, -0.0]:
    e_gm2(1.5, 4, 0.0, mc2, 75.0, 5000.0, 0.0, 100.0, 800.0, 0.0, 0.0,
          20.0, 10.0, _coef)
for mc2 in [0.0, -0.0, 1e9]:
    e_gm2(1.5, 16, 0.0, mc2, 75.0, 5000.0, 0.0, 100.0, 800.0, 0.0, 0.0,
          20.0, 10.0, _coef)

# --- gestreute Grenzkombinationen aus dem eigenen Strom rnd3 ---
_bnd = [0.0, -0.0, 1.0, -1.0, 1e9, -1e9, 1e300, -1e300, 3.141592653589793,
        -3.141592653589793, 1000.0, 1001.0, 5.2, 10.0]
for _ in range(20):
    mc3 = rnd3.choice([0.0, R3(0.2, 5.0), 5.2, 10.0])
    ht = rnd3.choice(_bnd)
    al = ht + rnd3.choice([-1.0, 0.0, 1.0, 1e9, -1e9, R3(-3000.0, 3000.0)])
    wb = rnd3.choice([0.0, -0.0, R3(-10.0, 10.0)])
    wn = rnd3.choice([0.0, -0.0, R3(-10.0, 10.0)])
    gadd("glidestate", gnum([rnd3.choice([0.0, 1e9, R3(10.0, 30000.0)]),
                             R3(-math.pi, math.pi), ht, al, wb, wn, 20.0,
                             rnd3.choice([0.0, 100.0, 1e9]), 0.0, 1.0]))
    gadd("maccready", gnum([mc3, rnd3.choice([1.0, 0.999999, 1e-9]),
                            rnd3.choice([0.0, -0.0, R3(0.0, 40.0)]),
                            rnd3.choice([0.0, 1e9, R3(100.0, 30000.0)]),
                            R3(-math.pi, math.pi), ht, al, wb, wn, 20.0,
                            -2.0]) + [i(0)])
    la = R3(-1.0, 1.0)
    lo = R3(-math.pi, math.pi)
    gadd("gluestate", gnum([rnd3.choice([0.0, 1e9, R3(100.0, 30000.0)]),
                            R3(-math.pi, math.pi), rnd3.choice(_bnd),
                            rnd3.choice(_bnd), R3(0.0, 5000.0), la, lo, al,
                            wb, wn, -2.0]))
    gadd("tasksolution", gnum([lo, la, lo + R3(-0.5, 0.5), la + R3(-0.1, 0.1),
                               rnd3.choice(_bnd), al, wb, wn, 1.5]) + [i(0)])
for _ in range(20):
    gadd("glidepolar", gnum([rnd3.choice([0.0, -0.0, 5.2, 10.0, 1e9]), 1.0,
                             0.0, 75.0, 1.0, 1.5, 20.0, 1.0, 0.0,
                             rnd3.choice([-0.0, 0.0, 0.5, 1.0, 1e9]),
                             rnd3.choice([-1.0, 0.0, 0.1, 0.9, 1.0, 1e9]),
                             0.0, 0.0, 0.0]))

sys.stdout.write("\n".join(out + fixed + extra) + "\n")
