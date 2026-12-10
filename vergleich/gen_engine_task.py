#!/usr/bin/env python3
# -*- coding: utf-8 -*-
import math
import os
import random
import struct
import sys

random.seed(42)
zr = random.Random(13)
fz = random.Random(21)
iz = random.Random(31)
N = int(sys.argv[1]) if len(sys.argv) > 1 else 2000
h = lambda x: struct.pack('>d', float(x)).hex()
u = lambda x: str(int(x))
PI = math.pi
TAU = 2.0 * PI
R_E = 6378137.0
F = 1.0 / 298.257223563
R_P = R_E * (1.0 - F)


def fp(p):
    return h(p[0]) + " " + h(p[1])


def hs(xs):
    return " ".join(h(x) for x in xs)


def us(xs):
    return " ".join(str(int(x)) for x in xs)


def cmd(name, *tokens):
    return name + (" " + " ".join(tokens) if tokens else "")


def offset(p, bearing, distance):
    lon1, lat1 = p
    sin_a = math.sin(bearing)
    cos_a = math.cos(bearing)
    tan_u1 = (1.0 - F) * math.tan(lat1)
    cos_u1 = 1.0 / math.hypot(1.0, tan_u1)
    sin_u1 = tan_u1 * cos_u1
    sigma1 = math.atan2(tan_u1, cos_a)
    sin_alpha = cos_u1 * sin_a
    cos_sq = 1.0 - sin_alpha * sin_alpha
    factor = (R_E * R_E - R_P * R_P) / (R_P * R_P)
    u_sq = cos_sq * factor
    A = (16384.0 + u_sq * (4096.0 + u_sq * (-768.0 + u_sq * (320.0 - 175.0 * u_sq)))) / 16384.0
    B = u_sq * (256.0 + u_sq * (-128.0 + u_sq * (74.0 - 47.0 * u_sq))) / 1024.0
    sigma = distance / (R_P * A)
    sigma_p = TAU
    cos_2 = math.cos(2.0 * sigma1 + sigma)
    for _ in range(20):
        sin_sigma = math.sin(sigma)
        cos_sigma = math.cos(sigma)
        delta = B * sin_sigma * (cos_2 + B / 4.0 * (cos_sigma *
            (-1.0 + 2.0 * cos_2 * cos_2) - B / 6.0 * cos_2 *
            (-3.0 + 4.0 * sin_sigma * sin_sigma) *
            (-3.0 + 4.0 * cos_2 * cos_2)))
        sigma_p = sigma
        sigma = distance / (R_P * A) + delta
        cos_2 = math.cos(2.0 * sigma1 + sigma)
        if abs(sigma - sigma_p) <= 1e-7:
            break
    sin_sigma = math.sin(sigma)
    cos_sigma = math.cos(sigma)
    tmp = sin_u1 * sin_sigma - cos_u1 * cos_sigma * cos_a
    lat2 = math.atan2(sin_u1 * cos_sigma + cos_u1 * sin_sigma * cos_a,
                      (1.0 - F) * math.hypot(sin_alpha, tmp))
    lam = math.atan2(sin_sigma * sin_alpha,
                     cos_u1 * cos_sigma - sin_u1 * sin_sigma * cos_a)
    C = F / 16.0 * cos_sq * (4.0 + F * (4.0 - 3.0 * cos_sq))
    L = lam - (1.0 - C) * F * sin_alpha * (sigma + C * sin_sigma *
        (cos_2 + C * cos_sigma * (-1.0 + 2.0 * cos_2 * cos_2)))
    lon2 = lon1 + L
    while lon2 > PI:
        lon2 -= TAU
    while lon2 < -PI:
        lon2 += TAU
    return lon2, lat2


def times5():
    t = random.uniform(0.0, 100.0)
    out = []
    for _ in range(5):
        out.append(t)
        t += random.uniform(1.0, 700.0)
    return out


def track5():
    d = random.uniform(100.0, 10000.0)
    out = []
    for _ in range(5):
        out.append(d)
        d += random.uniform(500.0, 20000.0)
    return out


out = []

for _ in range(N):
    center_lon = random.uniform(-1.0, 1.0)
    center_lat = random.uniform(-1.0, 1.0)

    def rp():
        return (center_lon + random.uniform(-0.02, 0.02),
                center_lat + random.uniform(-0.02, 0.02))

    c = rp()
    p1 = rp()
    p2 = rp()
    p3 = rp()
    p4 = rp()
    radius = random.uniform(1.0, 30000.0)
    inner = radius * random.uniform(0.1, 0.8)
    length = random.uniform(100.0, 50000.0)
    ang0 = random.uniform(-TAU, TAU)
    ang1 = random.uniform(-TAU, TAU)
    ang2 = random.uniform(-TAU, TAU)
    dist = random.uniform(100.0, 1e6)
    d1 = random.uniform(100.0, 1e6)
    d2 = random.uniform(100.0, 1e6)
    d3 = random.uniform(100.0, 1e6)
    threshold = random.randint(0, 2)
    tp_type = random.randint(0, 4)
    state = random.randint(0, 2)
    ts = times5()
    ds = track5()
    t0 = random.uniform(0.0, 100.0)
    t1 = t0 + random.uniform(1.0, 300.0)
    t2 = t1 + random.uniform(1.0, 300.0)
    dd0 = random.uniform(100.0, 10000.0)
    dd1 = dd0 + random.uniform(100.0, 20000.0)
    dd2 = dd1 + random.uniform(100.0, 20000.0)
    alt = random.uniform(-100.0, 3000.0)
    elev = random.uniform(0.0, 2000.0)
    speed = random.uniform(0.0, 60.0)
    wp_id = random.randint(0, 100000)

    out.append(cmd("tasktype", u(random.randint(0, 3))))
    out.append(cmd("taskfactorytype", u(random.randint(0, 8))))
    out.append(cmd("taskpointfactorytype", u(random.randint(0, 19))))
    out.append(cmd("route", u(random.randint(0, 3)), u(random.randint(0, 2)),
                   u(random.randint(0, 1)), u(random.randint(0, 1)),
                   u(random.randint(0, 1)), h(random.uniform(0.0, 5000.0))))
    out.append(cmd("sectordefaults"))
    out.append(cmd("startmargins", h(random.uniform(-5.0, 30.0)),
                   u(random.randint(0, 500))))
    out.append(cmd("taskbehaviour", u(random.randint(0, 2)),
                   u(random.randint(0, 1)), u(random.randint(0, 1)),
                   u(random.randint(0, 1)), h(random.uniform(-100.0, 1000.0)),
                   h(random.uniform(0.0, 2.0)), h(random.uniform(0.0, 3.0)),
                   h(random.uniform(0.0, 1000.0)), u(random.randint(0, 8)),
                   u(random.randint(0, 2)), u(random.randint(0, 3))))
    out.append(cmd("taskevents", fp(rp())))
    out.append(cmd("taskinterface", u(random.randint(0, 3))))
    out.append(cmd("visitor", fp(rp())))
    out.append(cmd("waypoint", fp(p1), h(elev), u(random.randint(0, 1)),
                   u(wp_id), u(random.randint(0, 19)), u(random.randint(0, 31)),
                   u(random.randint(0, 1))))
    out.append(cmd("boundary", fp(c), h(radius), h(ang0), h(ang1)))
    out.append(cmd("ozpoint", fp(p1), fp(p2), u(random.randint(0, 11))))
    out.append(cmd("cylinder", fp(c), h(radius), fp(p3)))
    out.append(cmd("matcylinder", fp(c), fp(p3)))
    out.append(cmd("sector", fp(c), h(radius), h(ang0), h(ang1), fp(p3)))
    out.append(cmd("annular", fp(c), h(radius), h(ang0), h(ang1), h(inner), fp(p3)))
    out.append(cmd("symmetric", fp(c), h(radius), h(ang2), u(random.randint(0, 3)),
                   fp(p1), fp(p2), fp(p3)))
    out.append(cmd("faisector", fp(c), u(random.randint(0, 1)), fp(p3)))
    out.append(cmd("bgastart", fp(c), fp(p3)))
    out.append(cmd("keyhole", fp(c), h(radius), h(ang0), h(inner),
                   u(random.randint(0, 4)), fp(p3)))
    out.append(cmd("line", fp(c), h(length), fp(p3)))
    out.append(cmd("ozclient", fp(c), h(radius), fp(p3), fp(p1), fp(p2)))
    for kk in range(6):
        out.append(cmd("ozmore", u(kk), fp(c), h(zr.choice([500.0, 1000.0, 10000.0, 30000.0])), h(zr.uniform(0, TAU)),
                       h(zr.choice([TAU, zr.uniform(0, TAU), 0.0])), h(zr.choice([0.0, 200.0, 4000.0])),
                       h(zr.choice([100.0, 2500.0, 8000.0, 20000.0])), fp(p3), fp(p1)))
    out.append(cmd("faisettings", u(threshold)))
    out.append(cmd("fairules", h(d1), h(d2), h(d3), u(threshold),
                   u(int(d1)), u(int(d2)), u(int(d3)), fp(p1), fp(p2), fp(p3)))
    out.append(cmd("faiarea", fp(p1), fp(p2), u(random.randint(0, 1)), u(threshold)))
    out.append(cmd("faivalidator", u(random.randint(0, 1)), u(random.randint(1, 4)),
                   h(d1), h(d2), h(d3), u(threshold), u(wp_id), u(wp_id + 1),
                   u(wp_id + 2), u(wp_id + 3)))
    size = random.randint(1, 4)
    index = random.randint(0, size - 1)
    out.append(cmd("faipointvalidator", u(random.randint(0, 1)), u(size), u(index),
                   h(d1), h(d2), h(d3), u(threshold), u(wp_id), u(wp_id + 1),
                   u(wp_id + 2), u(wp_id + 3), fp(p1), fp(p2), fp(p3), fp(p4),
                   fp(rp()), u(wp_id + 4), u(random.randint(0, 1))))
    # echte FAI-Dreiecke (eigener Zufallsstrom): alle Zweige des Punktpruefers
    for _k in range(12):
        s_m = fz.choice([30000.0, 60000.0, 100000.0]) / 6371000.0
        sgn = fz.choice([1.0, -1.0])
        la0 = 0.2 + fz.uniform(-0.01, 0.01)
        lo0 = 0.1 + fz.uniform(-0.01, 0.01)
        pa = (lo0, la0)
        pb = (lo0, la0 + s_m)
        pc = (lo0 + sgn * 0.866 * s_m / math.cos(la0), la0 + 0.5 * s_m)
        tri = [pa, pb, pc, pa]
        size = fz.choice([1, 2, 3, 3, 4, 4])
        index = fz.randint(0, size - 1) if fz.random() < 0.9 else fz.randint(0, {1: 0, 2: 2}.get(size, 3))
        base = 3000 + 10 * _k
        ids = [base, base + 1, base + 2, base] if fz.random() < 0.7 else [base, base + 1, base + 2, base + 3]
        cl = tri[index] if index < 4 else pa
        if fz.random() < 0.3:
            cl = (cl[0] + 0.00001, cl[1] - 0.00001)
        cid = ids[index] if fz.random() < 0.7 else base + 9
        out.append(cmd("faipointvalidator", u(1), u(size), u(index), h(0.0), h(0.0), h(0.0),
                       u(fz.randint(0, 1)), u(ids[0]), u(ids[1]), u(ids[2]), u(ids[3]),
                       fp(tri[0]), fp(tri[1]), fp(tri[2]), fp(tri[3]), fp(cl), u(cid),
                       u(fz.randint(0, 1))))
    # cova2: Index ausserhalb 0..3 (fai_triangle_point_invalid -> false vor allen Pruefungen)
    for _idx in (4, 7):
        out.append(cmd("faipointvalidator", u(1), u(fz.choice([1, 3, 4])), u(_idx), h(0.0), h(0.0), h(0.0),
                       u(fz.randint(0, 1)), u(base), u(base + 1), u(base + 2), u(base),
                       fp(tri[0]), fp(tri[1]), fp(tri[2]), fp(tri[3]), fp(tri[1]), u(base), u(fz.randint(0, 1))))
    out.append(cmd("diststat", h(dist)))
    out.append(cmd("diststatcomputer", h(dist), h(t0), h(t1)))
    out.append(cmd("incspeed", h(dd0), h(t0), h(dd1), h(t1), h(dd2), h(t2)))
    for _k in range(6):
        n_s = iz.randint(8, 30)
        t_s = iz.uniform(100.0, 5000.0)
        d_s = iz.uniform(1000.0, 90000.0)
        toks = []
        for _i in range(n_s):
            r_s = iz.random()
            if r_s < 0.06:
                t_s += iz.choice([-30.0, 61.0, 200.0])      # Rueckwaerts / Luecke
            elif r_s < 0.12:
                pass                                        # gleicher Zeitstempel
            else:
                t_s += iz.choice([1.0, 1.0, 1.0, 2.0, 3.0])
            d_s = max(0.0, d_s - iz.uniform(0.0, 40.0))
            toks.append(h(-1.0 if iz.random() < 0.05 else d_s))
            toks.append(h(t_s))
        out.append(cmd("incspeed2", u(iz.randint(0, 1)), u(n_s), *toks))
    out.append(cmd("elementstat", fp(p1), h(t0), h(alt - elev), u(random.randint(0, 1))))
    out.append(cmd("elementstatcomputer", h(dd0), h(t0), h(dd1), h(t1),
                   h(alt - elev), u(random.randint(0, 1))))
    out.append(cmd("startstats", h(t0), h(alt), h(speed)))
    out.append(cmd("taskstats", u(random.randint(0, 1)), u(random.randint(0, 1)),
                   u(random.randint(0, 1)), u(random.randint(0, 1)),
                   h(random.uniform(-500.0, 2000.0)),
                   h(random.uniform(-500.0, 2000.0)), h(random.uniform(0.0, 3600.0))))
    planned = [random.uniform(1000.0, 50000.0) for _ in range(36)]
    remaining = [sum(planned[k:]) for k in range(36)]
    updated = [x + random.uniform(-100.0, 100.0) for x in planned]
    out.append(cmd("tasksummary", hs(planned + remaining + updated)))
    out.append(cmd("taskvario"))
    out.append(cmd("windowstats"))
    out.append(cmd("commonstats"))
    out.append(cmd("taskvariocomputer", h(alt), h(alt + 100.0), h(alt + 250.0)))
    out.append(cmd("windowstatscomputer", hs([x for pair in zip(ts, ds) for x in pair]),
                   u(random.randint(0, 1)), u(random.randint(0, 1)),
                   u(random.randint(0, 1))))
    out.append(cmd("taskstatscomputer", hs([x for pair in zip(ts, ds) for x in pair]),
                   u(random.randint(0, 1)), u(random.randint(0, 1)),
                   u(random.randint(0, 1))))
    out.append(cmd("taskpoint", u(tp_type), fp(p1), fp(p2)))
    out.append(cmd("taskwaypoint", u(tp_type), fp(p1), h(elev),
                   u(random.randint(0, 1)), u(wp_id)))
    out.append(cmd("sampled", fp(p1), u(random.randint(0, 1)), h(radius),
                   fp(c), fp(offset(c, ang0, radius * random.uniform(0.2, 1.2)))))
    out.append(cmd("scored", fp(p1), u(random.randint(0, 1)), h(radius), fp(c),
                   h(t1), h(t0), fp(offset(c, ang0, radius * 0.5)),
                   fp(offset(c, ang1, radius * 1.5))))
    out.append(cmd("taskleg", fp(p1), fp(p2), fp(p3), h(radius),
                   u(random.randint(0, 2)), u(random.randint(0, 2)),
                   u(random.randint(0, 2)), fp(c)))
    out.append(cmd("orderedpoint", fp(p1), h(radius), fp(p2), fp(p3),
                   u(state), u(random.randint(0, 1))))
    out.append(cmd("startconstraints", h(speed), u(random.randint(0, 1000)),
                   u(random.randint(0, 1)), u(random.randint(0, 1)), h(speed),
                   h(alt), h(elev), h(random.uniform(-10.0, 10.0)),
                   u(random.randint(0, 500))))
    out.append(cmd("finishconstraints", u(random.randint(0, 1000)),
                   u(random.randint(0, 1)), h(alt), h(elev)))
    out.append(cmd("orderedsettings"))

C = (0.1, 0.2)
P_N = (0.0, PI / 2.0)
P_S = (0.0, -PI / 2.0)
P_W = (-PI, 0.0)
P_E = (PI, 0.0)
EDGE = offset(C, 0.3, 1000.0)
LEFT = (C[0] - 0.005, C[1])
RIGHT = (C[0] + 0.005, C[1])

fixed = [
    cmd("tasktype", u(0)),
    cmd("tasktype", u(3)),
    cmd("taskfactorytype", u(0)),
    cmd("taskfactorytype", u(8)),
    cmd("taskpointfactorytype", u(0)),
    cmd("taskpointfactorytype", u(19)),
    cmd("route", u(0), u(0), u(0), u(0), u(0), h(0.0)),
    cmd("route", u(3), u(2), u(1), u(1), u(1), h(5000.0)),
    cmd("sectordefaults"),
    cmd("startmargins", h(0.0), u(0)),
    cmd("startmargins", h(10.0), u(500)),
    cmd("taskbehaviour", u(0), u(0), u(0), u(0), h(0.0), h(0.0), h(0.0),
        h(0.0), u(0), u(0), u(0)),
    cmd("taskbehaviour", u(2), u(1), u(1), u(1), h(300.0), h(0.5), h(0.5),
        h(1000.0), u(8), u(2), u(3)),
    cmd("taskevents", fp(P_N)),
    cmd("taskevents", fp(P_E)),
    cmd("taskinterface", u(0)),
    cmd("taskinterface", u(3)),
    cmd("visitor", fp(P_S)),
    cmd("waypoint", fp(C), h(500.0), u(1), u(42), u(0), u(0), u(0)),
    cmd("waypoint", fp(C), h(500.0), u(1), u(42), u(0), u(0), u(1)),
    cmd("waypoint", fp(C), h(500.0), u(1), u(43), u(1), u(31), u(0)),
    cmd("boundary", fp(P_N), h(1000.0), h(0.0), h(TAU)),
    cmd("boundary", fp(P_S), h(1000.0), h(-PI), h(PI)),
    cmd("boundary", fp(P_E), h(1500.0), h(0.0), h(0.0)),
    cmd("boundary", fp(P_W), h(1500.0), h(-TAU), h(TAU)),
    cmd("ozpoint", fp(C), fp(EDGE), u(0)),
    cmd("ozpoint", fp(C), fp(EDGE), u(11)),
    cmd("cylinder", fp(C), h(1000.0), fp(EDGE)),
    cmd("cylinder", fp(C), h(1000.0), fp(offset(C, 0.3, 1000.001))),
    cmd("cylinder", fp(P_N), h(1000.0), fp(offset(P_N, 0.0, 500.0))),
    cmd("cylinder", fp(P_S), h(1000.0), fp(offset(P_S, 1.0, 500.0))),
    cmd("cylinder", fp(P_E), h(2000.0), fp(offset(P_E, PI, 2000.0))),
    cmd("cylinder", fp(P_W), h(2000.0), fp(offset(P_W, 0.0, 2000.0))),
    cmd("matcylinder", fp(C), fp(EDGE)),
    cmd("matcylinder", fp(P_E), fp(offset(P_E, PI, 3000.0))),
    cmd("sector", fp(C), h(1000.0), h(0.0), h(0.0), fp(EDGE)),
    cmd("sector", fp(C), h(1000.0), h(0.0), h(TAU), fp(EDGE)),
    cmd("sector", fp(C), h(1000.0), h(0.0), h(PI / 2.0), fp(offset(C, PI / 4.0, 900.0))),
    cmd("sector", fp(C), h(1000.0), h(0.0), h(PI), fp(offset(C, PI / 2.0, 900.0))),
    cmd("sector", fp(C), h(1000.0), h(-PI), h(-0.1), fp(offset(C, -1.0, 900.0))),
    cmd("sector", fp(P_N), h(1000.0), h(0.0), h(PI), fp(offset(P_N, 0.0, 500.0))),
    cmd("sector", fp(P_W), h(1000.0), h(PI), h(TAU), fp(offset(P_W, PI, 500.0))),
    cmd("annular", fp(C), h(1000.0), h(0.0), h(TAU), h(500.0), fp(offset(C, 0.0, 999.0))),
    cmd("annular", fp(C), h(1000.0), h(0.0), h(TAU), h(2000.0), fp(EDGE)),
    cmd("annular", fp(C), h(1000.0), h(0.0), h(PI / 2.0), h(100.0), fp(offset(C, PI / 4.0, 1000.0))),
    cmd("annular", fp(C), h(1000.0), h(-PI), h(0.0), h(200.0), fp(offset(C, -PI / 2.0, 800.0))),
    cmd("symmetric", fp(C), h(1000.0), h(0.0), u(0), fp(LEFT), fp(RIGHT), fp(EDGE)),
    cmd("symmetric", fp(C), h(1000.0), h(0.5), u(1), fp(LEFT), fp(RIGHT), fp(EDGE)),
    cmd("symmetric", fp(C), h(1000.0), h(-0.5), u(2), fp(LEFT), fp(RIGHT), fp(EDGE)),
    cmd("symmetric", fp(C), h(1000.0), h(TAU), u(3), fp(LEFT), fp(RIGHT), fp(EDGE)),
    cmd("faisector", fp(C), u(0), fp(EDGE)),
    cmd("faisector", fp(C), u(1), fp(EDGE)),
    cmd("bgastart", fp(C), fp(offset(C, 0.0, 1000.0))),
    cmd("bgastart", fp(P_E), fp(offset(P_E, 0.0, 1000.0))),
    cmd("keyhole", fp(C), h(1000.0), h(0.0), h(500.0), u(0), fp(EDGE)),
    cmd("keyhole", fp(C), h(1000.0), h(PI / 2.0), h(500.0), u(1), fp(offset(C, PI / 4.0, 900.0))),
    cmd("keyhole", fp(C), h(1000.0), h(PI), h(500.0), u(2), fp(offset(C, PI, 900.0))),
    cmd("keyhole", fp(C), h(1000.0), h(-PI), h(500.0), u(3), fp(offset(C, -PI, 900.0))),
    cmd("keyhole", fp(C), h(1000.0), h(TAU), h(500.0), u(4), fp(EDGE)),
    cmd("line", fp(C), h(100.0), fp(offset(C, PI / 2.0, 50.0))),
    cmd("line", fp(C), h(50000.0), fp(offset(C, 0.0, 25000.0))),
    cmd("line", fp(P_E), h(5000.0), fp(offset(P_E, 0.0, 2500.0))),
    cmd("ozclient", fp(C), h(1000.0), fp(EDGE), fp(LEFT), fp(RIGHT)),
    cmd("ozclient", fp(P_N), h(1000.0), fp(offset(P_N, 0.0, 500.0)), fp(P_N), fp(P_S)),
    cmd("faisettings", u(0)),
    cmd("faisettings", u(1)),
    cmd("faisettings", u(2)),
    cmd("fairules", h(300000.0), h(300000.0), h(300000.0), u(0),
        u(300000), u(300000), u(300000), fp(C), fp(LEFT), fp(RIGHT)),
    cmd("fairules", h(260000.0), h(300000.0), h(340000.0), u(1),
        u(260000), u(300000), u(340000), fp(C), fp(LEFT), fp(RIGHT)),
    cmd("fairules", h(200000.0), h(300000.0), h(400000.0), u(2),
        u(200000), u(300000), u(400000), fp(C), fp(LEFT), fp(RIGHT)),
    cmd("faiarea", fp(C), fp(LEFT), u(0), u(0)),
    cmd("faiarea", fp(C), fp(RIGHT), u(1), u(1)),
    cmd("faiarea", fp(P_E), fp(P_W), u(0), u(2)),
    cmd("faivalidator", u(0), u(0), h(300000.0), h(300000.0), h(300000.0),
        u(0), u(1), u(2), u(3), u(4)),
    cmd("faivalidator", u(1), u(1), h(300000.0), h(300000.0), h(300000.0),
        u(1), u(1), u(1), u(3), u(4)),
    cmd("faivalidator", u(1), u(2), h(300000.0), h(300000.0), h(300000.0),
        u(2), u(1), u(2), u(3), u(4)),
    cmd("faivalidator", u(1), u(3), h(280000.0), h(300000.0), h(320000.0),
        u(2), u(1), u(2), u(3), u(1)),
    cmd("faivalidator", u(1), u(4), h(280000.0), h(290000.0), h(310000.0),
        u(2), u(1), u(2), u(3), u(1)),
    cmd("faipointvalidator", u(0), u(0), u(0), h(300000.0), h(300000.0),
        h(300000.0), u(0), u(1), u(2), u(3), u(4), fp(C), fp(LEFT),
        fp(RIGHT), fp(P_N), fp(EDGE), u(5), u(0)),
    cmd("faipointvalidator", u(1), u(3), u(0), h(300000.0), h(300000.0),
        h(300000.0), u(1), u(1), u(2), u(3), u(1), fp(C), fp(LEFT),
        fp(RIGHT), fp(P_N), fp(EDGE), u(1), u(0)),
    cmd("faipointvalidator", u(1), u(4), u(3), h(300000.0), h(300000.0),
        h(300000.0), u(2), u(1), u(2), u(3), u(1), fp(C), fp(LEFT),
        fp(RIGHT), fp(C), fp(EDGE), u(1), u(1)),
    cmd("faipointvalidator", u(1), u(0), u(100), h(300000.0), h(300000.0),
        h(300000.0), u(1), u(1), u(2), u(3), u(1), fp(C), fp(LEFT),
        fp(RIGHT), fp(P_N), fp(EDGE), u(1), u(1)),
    cmd("faipointvalidator", u(1), u(3), u(100), h(300000.0), h(300000.0),
        h(300000.0), u(1), u(1), u(2), u(3), u(1), fp(C), fp(LEFT),
        fp(RIGHT), fp(P_N), fp(EDGE), u(1), u(1)),
    cmd("faipointvalidator", u(1), u(4), u(101), h(300000.0), h(300000.0),
        h(300000.0), u(1), u(1), u(2), u(3), u(1), fp(C), fp(LEFT),
        fp(RIGHT), fp(P_N), fp(EDGE), u(1), u(1)),
    cmd("faipointvalidator", u(1), u(2), u(103), h(300000.0), h(300000.0),
        h(300000.0), u(1), u(1), u(2), u(3), u(1), fp(C), fp(LEFT),
        fp(RIGHT), fp(P_N), fp(EDGE), u(1), u(1)),
    cmd("faipointvalidator", u(1), u(4), u(102), h(300000.0), h(300000.0),
        h(300000.0), u(1), u(1), u(2), u(3), u(1), fp(C), fp(LEFT),
        fp(RIGHT), fp(P_N), fp(EDGE), u(1), u(1)),
    cmd("diststat", h(0.0)),
    cmd("diststat", h(1e6)),
    cmd("diststatcomputer", h(1000.0), h(0.0), h(60.0)),
    cmd("diststatcomputer", h(1000.0), h(60.0), h(0.0)),
    cmd("incspeed", h(0.0), h(0.0), h(1000.0), h(100.0), h(2000.0), h(200.0)),
    cmd("incspeed", h(1000.0), h(100.0), h(1500.0), h(90.0), h(1900.0), h(200.0)),
    cmd("incspeed", h(1000.0), h(100.0), h(1000.0), h(100.0), h(3000.0), h(50.0)),
    cmd("elementstat", fp(P_N), h(0.0), h(0.0), u(0)),
    cmd("elementstat", fp(P_E), h(3600.0), h(1500.0), u(1)),
    cmd("elementstatcomputer", h(0.0), h(0.0), h(1000.0), h(100.0),
        h(500.0), u(0)),
    cmd("elementstatcomputer", h(1000.0), h(100.0), h(1000.0), h(50.0),
        h(500.0), u(1)),
    cmd("startstats", h(0.0), h(0.0), h(0.0)),
    cmd("startstats", h(3600.0), h(3000.0), h(50.0)),
    cmd("taskstats", u(0), u(0), u(1), u(1), h(0.0), h(0.0), h(0.0)),
    cmd("taskstats", u(1), u(1), u(1), u(0), h(0.5), h(0.5), h(1800.0)),
    cmd("tasksummary", hs([1000.0] * 36 + [1000.0] * 36 + [1000.0] * 36)),
    # cova6: update mit d_planned <= 0 (frueher Ruecksprung, TaskSummary.hpp:45-52)
    cmd("tasksummary", hs([1000.0] * 36 + [500.0, 0.0])),
    cmd("tasksummary", hs([1000.0] * 36 + [500.0, -250.0])),
    cmd("tasksummary", hs([float(k + 1) * 1000.0 for k in range(40)] +
                          [float(40 - k) * 1000.0 for k in range(40)] +
                          [float(k + 1) * 1000.0 for k in range(40)])),
    cmd("taskvario"),
    cmd("windowstats"),
    cmd("commonstats"),
    cmd("taskvariocomputer", h(0.0), h(0.0), h(0.0)),
    cmd("taskvariocomputer", h(1000.0), h(1200.0), h(900.0)),
    cmd("windowstatscomputer", hs([0.0, 0.0, 10.0, 200.0, 20.0, 400.0,
                                   30.0, 600.0, 40.0, 800.0]), u(1), u(1), u(0)),
    cmd("windowstatscomputer", hs([0.0, 0.0, 10.0, 100.0, 20.0, 150.0,
                                   30.0, 190.0, 40.0, 220.0]), u(0), u(1), u(1)),
    cmd("taskstatscomputer", hs([0.0, 0.0, 10.0, 200.0, 20.0, 400.0,
                                 30.0, 600.0, 40.0, 800.0]), u(1), u(1), u(0)),
    cmd("taskstatscomputer", hs([0.0, 0.0, 10.0, 100.0, 20.0, 150.0,
                                 30.0, 190.0, 40.0, 220.0]), u(1), u(0), u(1)),
    # cova4: Fensterstatistik mit undefinierter Zeit, undefinierter Strecke und Zeitsprung rueckwaerts
    cmd("windowstatscomputer", hs([0.0, 0.0, 100.0, -1.0, 200.0, 400.0,
                                   300.0, 600.0, 400.0, 800.0]), u(1), u(1), u(0)),
    cmd("windowstatscomputer", hs([0.0, 0.0, -1.0, 100.0, 200.0, 400.0,
                                   300.0, 600.0, 400.0, 800.0]), u(1), u(1), u(0)),
    cmd("windowstatscomputer", hs([0.0, 0.0, 100.0, 100.0, 400.0, 400.0,
                                   50.0, 600.0, 600.0, 800.0]), u(1), u(1), u(0)),
    cmd("taskstatscomputer", hs([0.0, 0.0, 100.0, -1.0, 200.0, 400.0,
                                 300.0, 600.0, 400.0, 800.0]), u(1), u(1), u(0)),
    cmd("taskstatscomputer", hs([0.0, 0.0, -1.0, 100.0, 200.0, 400.0,
                                 300.0, 600.0, 400.0, 800.0]), u(1), u(1), u(0)),
    cmd("taskstatscomputer", hs([0.0, 0.0, 100.0, 100.0, 400.0, 400.0,
                                 50.0, 600.0, 600.0, 800.0]), u(1), u(1), u(0)),
    cmd("taskpoint", u(0), fp(P_N), fp(P_S)),
    cmd("taskpoint", u(4), fp(P_E), fp(P_W)),
    cmd("taskwaypoint", u(0), fp(P_S), h(0.0), u(0), u(7)),
    cmd("taskwaypoint", u(4), fp(P_E), h(2000.0), u(1), u(7)),
    cmd("sampled", fp(EDGE), u(0), h(1000.0), fp(C), fp(EDGE)),
    cmd("sampled", fp(C), u(1), h(1000.0), fp(P_E), fp(offset(P_E, 0.0, 1000.0))),
    cmd("scored", fp(EDGE), u(0), h(1000.0), fp(C), h(100.0), h(0.0), fp(EDGE), fp(C)),
    cmd("scored", fp(C), u(1), h(1000.0), fp(P_E), h(100.0), h(0.0), fp(C), fp(EDGE)),
    cmd("taskleg", fp(LEFT), fp(C), fp(RIGHT), h(2000.0), u(0), u(1), u(2), fp(C)),
    cmd("taskleg", fp(LEFT), fp(C), fp(RIGHT), h(2000.0), u(1), u(2), u(2), fp(C)),
    cmd("taskleg", fp(LEFT), fp(C), fp(RIGHT), h(2000.0), u(2), u(2), u(2), fp(C)),
    cmd("taskleg", fp(LEFT), fp(C), fp(RIGHT), h(2000.0), u(0), u(0), u(0), fp(C)),
    cmd("orderedpoint", fp(C), h(1000.0), fp(LEFT), fp(RIGHT), u(0), u(0)),
    cmd("orderedpoint", fp(EDGE), h(1000.0), fp(P_N), fp(P_S), u(1), u(1)),
    cmd("orderedpoint", fp(P_E), h(1000.0), fp(P_W), fp(C), u(2), u(0)),
    cmd("startconstraints", h(0.0), u(0), u(0), u(0), h(0.0), h(0.0),
        h(0.0), h(0.0), u(0)),
    cmd("startconstraints", h(30.0), u(1000), u(1), u(1), h(25.0),
        h(1500.0), h(500.0), h(5.0), u(200)),
    cmd("finishconstraints", u(0), u(0), h(0.0), h(0.0)),
    cmd("finishconstraints", u(1000), u(1), h(1500.0), h(500.0)),
    cmd("orderedsettings"),
]


# ---------------------------------------------------------------- w4b1
# Zufall und Grenzfaelle fuer die Neu-Befehle (Gleichstaende gezielt).
w4b1 = []


def w_cluster(scale, k):
    """k Punkte in einem kleinen Haufen (viele ganzzahlige Meter-Gleichstaende)."""
    clon = random.uniform(-1.0, 1.0)
    clat = random.uniform(-1.0, 1.0)
    return [(clon + random.uniform(-scale, scale), clat + random.uniform(-scale, scale))
            for _ in range(k)], (clon, clat)


def w_dijkstra_case(mode):
    n = random.randint(2, 6)
    is_min = random.randint(0, 1)
    scale = random.choice([1e-6, 1e-5, 1e-4, 2e-3])
    stages = []
    base, ctr = w_cluster(scale, 8)
    for i in range(n):
        k = random.randint(1, 8)
        if mode == 0:      # Zufallspunkte
            pts = [(ctr[0] + random.uniform(-scale, scale) * (i + 1),
                    ctr[1] + random.uniform(-scale, scale) * (i + 1)) for _ in range(k)]
        elif mode == 1:    # alle Punkte identisch
            q = (ctr[0] + random.uniform(-scale, scale), ctr[1] + random.uniform(-scale, scale))
            pts = [q] * k
        elif mode == 2:    # Wiederholung aus gemeinsamem Pool (viele gleiche Distanzen)
            pts = [random.choice(base) for _ in range(k)]
        else:              # gespiegelt um den Aequator (gleiche Abstaende)
            dl = random.uniform(1e-5, 1e-3)
            lo = ctr[0] + i * 1e-4
            pts = [(lo, dl if j % 2 == 0 else -dl) for j in range(k)]
        stages.append(pts)
    toks = [u(is_min), u(n)]
    for pts in stages:
        toks.append(u(len(pts)))
        toks.extend(fp(q) for q in pts)
    hasloc = random.randint(0, 1)
    loc = (ctr[0] + random.uniform(-scale, scale), ctr[1] + random.uniform(-scale, scale))
    toks += [u(hasloc), fp(loc)]
    return cmd("taskdijkstra", *toks)


for _ in range(max(60, N // 2)):
    w4b1.append(w_dijkstra_case(random.randint(0, 3)))
# Grenzfaelle: leere Stufe, eine Stufe, Stufe mit einem Punkt
w4b1.append(cmd("taskdijkstra", u(1), u(2), u(0), u(2), fp((0.1, 0.1)), fp((0.1, 0.2)),
                u(0), fp((0.1, 0.1))))
w4b1.append(cmd("taskdijkstra", u(0), u(1), u(3), fp((0.1, 0.1)), fp((0.1, 0.2)),
                fp((0.1, 0.3)), u(0), fp((0.1, 0.1))))
w4b1.append(cmd("taskdijkstra", u(1), u(2), u(1), fp((0.1, 0.1)), u(1), fp((0.1, 0.1)),
                u(1), fp((0.1, 0.1))))
# ---- Loeser (TaskMacCready*, BestMc, GlideRequired, EffectiveMC, CruiseEfficiency)
def w_task_tokens(tie=False, low_alt=False):
    """mc bugs ballast drift n active {lon lat radius ent}*n nst {time lon lat alt gs track windb winds}*nst"""
    n = random.randint(2, 6)
    mc = random.choice([0, 1, 2, 3, 4, 5, random.uniform(0, 5)])
    bugs = random.choice([1.0, 1.0, 0.95, 0.85])
    ballast = random.choice([0.0, 0.0, 0.0, 0.2, 0.4])
    drift = random.randint(0, 1)
    p0 = (random.uniform(-3.0, 3.0), random.uniform(-1.2, 1.2))
    pts = [p0]
    for _ in range(n - 1):
        if tie and random.random() < 0.4:
            d = random.choice([0.0, 0.0, 1.0])
        else:
            d = random.uniform(3e3, 1.2e5)
        pts.append(offset(pts[-1], random.uniform(0, TAU), d))
    k = random.choice([0, 0, 1, 2, n])
    k = min(k, n)
    active = random.randint(0, n - 1)
    if random.random() < 0.6:
        active = min(k, n - 1)
    toks = [h(mc), h(bugs), h(ballast), u(drift), u(n), u(active)]
    for i, q in enumerate(pts):
        r = random.choice([100.0, 500.0, 1000.0, 5000.0, random.uniform(300, 20000)])
        if i < k:
            e = 2 if (i < k - 1 and random.random() < 0.5) else 1
        else:
            e = 0
        if i == 0 and e == 1:
            # betreten, aber nicht verlassen: C++ liest dann GetExitedState() uninitialisiert (UB)
            e = 2
        toks += [fp(q), h(r), u(e)]
    nst = random.randint(1, 4)
    toks.append(u(nst))
    t0 = random.choice([100.0, 500.0, 3600.0, 12.0])
    for j in range(nst):
        base = random.choice(pts)
        pos = offset(base, random.uniform(0, TAU), random.choice([0.0, random.uniform(0, 8e4)]))
        alt = random.choice([random.uniform(300, 6000), random.uniform(0, 400), 20000.0])
        if low_alt:
            # time_error addiert time_virtual; SolveVertical setzt es bei sofortiger Loesung
            # nicht (C++ uninitialisiert, UB) -> Start-Hoehe unter Sicherheitshoehe 300 m
            alt = random.uniform(0.0, 299.0)
        gs = random.choice([random.uniform(15, 60), 0.0, 30.0])
        wn = random.choice([0.0, random.uniform(0, 25)])
        toks += [h(t0 + 400.0 * j + random.uniform(0, 100)), fp(pos), h(alt), h(gs),
                 h(random.uniform(0, TAU)), h(random.uniform(0, TAU)), h(wn)]
    return toks


def w_solver_cases(count):
    for _ in range(count):
        tie = random.random() < 0.3
        w4b1.append(cmd("tmcrem", u(random.randint(0, 1)), h(random.uniform(-3, 3)),
                        *w_task_tokens(tie)))
        w4b1.append(cmd("tmctrav", *w_task_tokens(tie)))
        w4b1.append(cmd("tmctot", h(random.choice([0.0, random.uniform(0, 20000)])),
                        *w_task_tokens(tie)))
        w4b1.append(cmd("taskbestmc", h(random.choice([0.0, 0.1, 0.5])),
                        h(random.choice([0.5, 1.0, 2.5])), u(random.randint(0, 1)),
                        *w_task_tokens(tie)))
        w4b1.append(cmd("taskglidereq", h(random.choice([0.0, 1.0, -1.0, 3.0])),
                        u(random.randint(0, 1)), *w_task_tokens(tie)))
        w4b1.append(cmd("taskeffmc", h(random.choice([1.0, 2.5, 5.0])), *w_task_tokens(tie, True)))
        w4b1.append(cmd("taskcruiseeff", h(random.choice([0.5, 1.0, 1.5])), *w_task_tokens(tie, True)))


w_solver_cases(max(40, N // 8))

out.extend(w4b1)


# ---------------------------------------------------------------- w4c
# AAT-Ziele, Isolinien, Zielloeser (erweiterter Kettenmodus: je Punkt kind mn mx).
w4c = []
wc_aat = []


def wc_ci():
    return random.choice(wc_aat) if wc_aat and random.random() < 0.9 else random.randint(0, 5)


def wc_task_tokens(min_n=3, tie=False, ext=False):
    """wie w_task_tokens, aber je Punkt zusaetzlich kind mn mx; Zwischenpunkte AAT (kind&1), Sektor (kind&2)."""
    del wc_aat[:]
    n = random.randint(min_n, 6)
    mc = random.choice([0, 1, 2, 3, random.uniform(0, 5)])
    bugs = random.choice([1.0, 1.0, 0.95])
    ballast = random.choice([0.0, 0.0, 0.3])
    drift = random.randint(0, 1)
    p0 = (random.uniform(-3.0, 3.0), random.uniform(-1.2, 1.2))
    pts = [p0]
    for _ in range(n - 1):
        if tie and random.random() < 0.3:
            d = random.choice([0.0, 1.0])
        else:
            d = random.uniform(2e4, 1.2e5)
        pts.append(offset(pts[-1], random.uniform(0, TAU), d))
    active = random.choice([0, 0, 1, min(2, n - 1), random.randint(0, n - 1)])
    k = random.choice([0, 0, 1, 2])
    k = min(k, n)
    toks = [h(mc), h(bugs), h(ballast), u(drift), u(n), u(active)]
    # Start-/Zielbedingungen (nur ext): max_speed max_height href fmin fref fai faih open_von open_bis
    if not ext:
        pass
    elif random.random() < 0.5:
        toks += [h(0.0), u(0), u(0), u(0), u(0), u(0), h(0.0), u(9999), u(0)]
    else:
        ov = random.choice([9999, 9999, random.randint(0, 600)])
        toks += [h(random.choice([0.0, 30.0, 60.0])), u(random.choice([0, 0, 500, 1500, 3000])),
                 u(random.randint(0, 1)), u(random.choice([0, 300, 800, 2000])), u(random.randint(0, 1)),
                 u(random.randint(0, 1)), h(random.choice([0.0, 200.0, 800.0])), u(ov),
                 u(random.randint(700, 1400))]
    for i, q in enumerate(pts):
        r = random.choice([2000.0, 5000.0, 10000.0, random.uniform(1000, 30000)])
        if i < k:
            e = 2 if (i < k - 1 and random.random() < 0.5) else 1
        else:
            e = 0
        if i == 0 and e == 1:
            e = 2
        kind = 0
        if 0 < i < n - 1:
            kind = random.choice([1, 1, 1, 1, 3, 3, 0, 2])
        elif random.random() < 0.3:
            kind = 2
        if kind & 1:
            wc_aat.append(i)
        toks += [fp(q), h(r), u(e), u(kind), u(random.randint(0, 40)), u(random.randint(0, 40))]
    nst = random.randint(1, 3)
    toks.append(u(nst))
    t0 = random.choice([100.0, 3600.0])
    for j in range(nst):
        base = random.choice(pts)
        pos = offset(base, random.uniform(0, TAU), random.choice([0.0, random.uniform(0, 4e4)]))
        alt = random.choice([random.uniform(1500, 6000), 20000.0])
        gs = random.choice([random.uniform(20, 60), 30.0])
        wn = random.choice([0.0, random.uniform(0, 15)])
        toks += [h(t0 + 400.0 * j + random.uniform(0, 100)), fp(pos), h(alt), h(gs),
                 h(random.uniform(0, TAU)), h(random.uniform(0, TAU)), h(wn)]
    return toks


def wc_cases(count):
    for _ in range(count):
        tie = random.random() < 0.15
        npar = random.randint(1, 4)
        prs = []
        for _ in range(npar):
            prs += [h(random.choice([-1.0, -0.5, 0.0, 0.3, 1.0, random.uniform(-1.2, 1.2)])),
                    u(random.randint(0, 1))]
        w4c.append(cmd("w4c_tmcrem", u(random.randint(0, 1)), u(npar), *prs, *wc_task_tokens(3, tie)))
        w4c.append(cmd("w4c_mintarget", h(random.choice([600.0, 3600.0, 7200.0, 20000.0, 1.0])),
                       h(random.choice([0.0, 0.3, 0.5, 1.0])), *wc_task_tokens(3, tie)))
        tk = wc_task_tokens(3, False)
        p0_, ci_ = h(random.choice([0.0, 0.3, 0.5])), u(wc_ci())
        w4c.append(cmd("w4c_opttarget", p0_, ci_, *tk))
        w4c.append(cmd("w4c_opttarget_lock", p0_, ci_, *tk))  # cova6: gesperrtes Ziel (TaskOptTarget.cpp:31), gleicher Zufallsstrom
        nops = random.randint(2, 8)
        ops = []
        for _ in range(nops):
            c = random.randint(0, 8)
            ops.append(u(c))
            if c == 0:
                ops += [fp((random.uniform(-3, 3), random.uniform(-1.2, 1.2))), u(random.randint(0, 1))]
            elif c == 1:
                ops += [u(random.randint(0, 1))]
            elif c == 2:
                ops += [h(random.choice([-1.0, 0.0, 0.4, 1.0, random.uniform(-1.1, 1.1)])), u(random.randint(0, 1))]
            elif c == 3:
                ops += [h(random.choice([0.0, 0.5, -0.5]))]
            elif c == 4:
                ops += [h(random.uniform(-1.0, 1.0)), h(random.uniform(0, TAU))]
            elif c == 5:
                ops += [u(random.randint(0, 3)), h(random.choice([0.0, 1000.0, 20000.0]))]
            else:
                ops += [u(random.randint(0, 5))]
        tk = wc_task_tokens(3, False)
        w4c.append(cmd("w4c_aat", u(wc_ci()), u(nops), *ops, *tk))
        # Bestehende Loeser auf Sektor-/AAT-Ketten (erweitertes Format)
        w4c.append(cmd("x_tmcrem", u(random.randint(0, 1)), h(random.uniform(-3, 3)), *wc_task_tokens(2, tie, True)))
        w4c.append(cmd("x_tmctrav", *wc_task_tokens(2, tie, True)))
        w4c.append(cmd("x_tmctot", h(random.choice([0.0, random.uniform(0, 20000)])), *wc_task_tokens(2, tie, True)))
        w4c.append(cmd("x_taskbestmc", h(random.choice([0.0, 0.1, 0.5])), h(random.choice([0.5, 1.0, 2.5])),
                       u(random.randint(0, 1)), *wc_task_tokens(2, tie, True)))
        w4c.append(cmd("x_taskglidereq", h(random.choice([0.0, 1.0, -1.0, 3.0])), u(random.randint(0, 1)),
                       *wc_task_tokens(2, tie, True)))
        nt = random.randint(1, 5)
        # Gleichstaende (Abstand 0/1 m) lassen FlatEllipse im C++ per assert abbrechen (a^2 >= c^2 verletzt)
        tk = wc_task_tokens(3, False)
        w4c.append(cmd("w4c_isoline", u(wc_ci()),
                       *[h(x) for x in random.choice([(0.0, 0.5), (-0.5, 0.0), (-0.5, 0.5), (0.0, 1.0)])],
                       h(random.choice([0.0, 0.25, -0.25, random.uniform(-0.5, 0.5)])), u(nt),
                       *[h(random.uniform(-0.5, 0.5)) for _ in range(nt)], *tk))
        # TaskAdvance/SmartTaskAdvance ueber Folgen: op tp st xe xx
        nop = random.randint(4, 14)
        aops = []
        for _ in range(nop):
            aops += [u(random.choice([0, 0, 0, 1, 2, 3, 4])), u(random.randint(0, 2)), u(random.choice([0, 0, 1])),
                     u(random.randint(0, 1)), u(random.randint(0, 1))]
        w4c.append(cmd("w4c_advance", u(random.randint(0, 1)), u(random.randint(0, 1)), u(random.randint(0, 1)),
                       u(nop), *aops, *wc_task_tokens(3, False)))


wc_cases(max(40, N // 8))

out.extend(w4c)


# ---- W4B2: OrderedTask aufbauen (ot_build) und befliegen (ot_flight) ----
w4b2 = []


def ot_header(n):
    ft = random.choice([4, 4, 5, 5, 7, 0, 2, 3, 6, 8])  # 1 (FAI_TRIANGLE) nicht: Validate liest vector_planned vor ScanDistancePlanned = uninitialisiert (UB)
    return [h(random.choice([0.0, 0.5, 1.0, 2.0])), h(random.choice([1.0, 0.95, 0.8])), h(random.choice([0.0, 0.2])),
            u(random.randint(0, 1)), u(ft), u(random.choice([0, 3600, 7200, 10800])),
            h(random.choice([0.0, 0.0, 55.0, 70.0])), u(random.choice([0, 0, 1500, 3000])),
            u(random.choice([0, 0, 200, 600]))]


def ot_points(n):
    lon, lat = random.uniform(-0.4, 0.4), random.uniform(0.7, 1.0)
    p = (lon, lat)
    pts = []
    for i in range(n):
        if i > 0:
            p = offset(p, random.uniform(0, TAU), random.choice([20000.0, 60000.0, 120000.0, random.uniform(5000, 200000)]))
        edge = i == 0 or i == n - 1
        if edge:
            kind = random.choice([0, 0, 2, 4, 4, 6])
            rad = random.choice([1000.0, 5000.0, 10000.0, 500.0])
        else:
            kind = random.choice([0, 0, 1, 1, 2, 3])
            rad = random.choice([500.0, 3000.0, 10000.0, 20000.0, random.uniform(300.0, 25000.0)])
        pts.append((p, rad, kind))
    return pts


def ot_state_tokens(t, pos, alt, gs, track, wb, ws, flying=1):
    return [h(t), fp(pos), h(alt), h(gs), h(track), h(wb), h(ws), u(flying)]


def ot_cases(cnt):
    for _ in range(cnt):
        n = random.randint(2, 6)
        pts = ot_points(n)
        hdr = ot_header(n)
        ptk = []
        for (p, rad, kind) in pts:
            ptk += [fp(p), h(rad), u(kind)]
        # Flug: je Wegpunkt davor, innen, dahinter; vorher am Start
        states = []
        t = 1000.0 * random.randint(1, 20)
        alt = random.uniform(1200, 3500)
        gs = random.uniform(25, 45)
        wb, ws = random.uniform(0, TAU), random.choice([0.0, 3.0, 8.0])
        path = []
        for i, (p, rad, kind) in enumerate(pts):
            ang = random.uniform(0, TAU)
            seq = [2.2, 0.4, 1.6] if (i == 0 or random.random() < 0.7) else random.sample([2.2, 1.4, 0.6, 0.1, 0.8, 1.3], random.randint(2, 4))
            if i == n - 1 and random.random() < 0.8:
                seq = [2.2, 0.5]
            for f in seq:
                path.append(offset(p, ang, max(2.0, f * rad)))
        if random.random() < 0.15:
            random.shuffle(path)
        path = path[:random.randint(2, 20)] if random.random() < 0.3 else path
        states = []
        for pos in path:
            t += random.uniform(5, 300)
            alt = max(100.0, alt + random.uniform(-250, 200))
            track = random.uniform(0, TAU)
            states.append(ot_state_tokens(t, pos, alt, gs + random.uniform(-3, 3), track, wb, ws,
                                          0 if random.random() < 0.05 else 1))
        nidle = random.choice([0, 0, 1, 2])
        act = random.randint(0, 1) * random.randint(0, n - 1)
        w4b2.append(cmd("ot_flight", *hdr, u(n), *ptk, u(nidle), u(act), u(len(states)),
                        *[x for st in states for x in st]))
        w4b2.append(cmd("ot_prot", *hdr, u(n), *ptk, u(random.choice([0, 0, 1])),
                        *ot_state_tokens(t, pts[0][0], alt, gs, 1.0, wb, ws, random.choice([0, 1]))))
        # Optional-Starts nahe Start / leere Aufgabe
        nopt = random.choice([0, 1, 2, 3])
        opts = []
        for _ in range(nopt):
            sp = offset(pts[0][0], random.uniform(0, TAU), random.choice([0.0, 1500.0, 8000.0, 40000.0]))
            opts += [fp(sp), h(random.choice([500.0, 3000.0, 10000.0])), u(random.choice([0, 2, 4, 6]))]
        w4b2.append(cmd("ot_flight2", *hdr, u(n), *ptk, u(nopt), *opts, u(random.choice([0, 0, 0, 1])),
                        u(nidle), u(act), u(len(states)), *[x for st in states for x in st]))
        # Bearbeitung
        nops = random.randint(1, 12)
        ops = []
        for _ in range(nops):
            op = random.choice([0, 0, 1, 1, 2, 3, 3, 4, 5, 6, 6, 7, 8, 9, 10, 10, 11, 12, 13])
            idx = random.randint(0, 7)
            kind = random.choice([0, 1, 2, 3, 8, 16, 0, 1, 24][:8 if random.random() < 0.9 else 9])
            p = (random.uniform(-0.4, 0.4), random.uniform(0.7, 1.0))
            ops += [u(op), u(idx), u(kind), fp(p), h(random.choice([500.0, 5000.0, 20000.0]))]
        w4b2.append(cmd("ot_build", *hdr, u(n), *ptk, u(nops), *ops))


ot_cases(max(40, N // 8))


def ot_cova9():
    # cova9: Op 14 (Update ohne UpdateGeometry), Op 7 auf leerer Aufgabe, AAT als letzter Punkt
    st = random.getstate()
    random.seed(90009)
    for _ in range(max(30, N // 40)):
        n = random.randint(2, 5)
        pts = ot_points(n)
        if random.random() < 0.5:
            pts[-1] = (pts[-1][0], pts[-1][1], random.choice([1, 3]))
        hdr = ot_header(n)
        ptk = []
        for (p, rad, kind) in pts:
            ptk += [fp(p), h(rad), u(kind)]
        ops = []

        def add_op(op, idx=0, kind=0):
            p = (random.uniform(-0.4, 0.4), random.uniform(0.7, 1.0))
            ops.extend([u(op), u(idx), u(kind), fp(p), h(random.choice([500.0, 2000.0, 5000.0]))])
        for _ in range(random.randint(0, 2)):
            add_op(random.choice([14, 6, 7, 0]), random.randint(0, 3), random.choice([0, 1]))
        for _ in range(n - 1):
            add_op(3, 0)
            if random.random() < 0.5:
                add_op(14, 0, random.choice([0, 1]))
        add_op(14, 0, 0)
        add_op(3, 0)
        for _ in range(random.randint(1, 4)):
            add_op(random.choice([14, 14, 7, 6, 8]), random.randint(0, 2), random.choice([1, 1, 0]))
        w4b2.append(cmd("ot_build", *hdr, u(n), *ptk, u(len(ops) // 5), *ops))
    # cova9: aktiver Punkt = AAT ohne Nachfolger (letzter Punkt) bei gueltigem Flugzustand:
    # CheckTransitions -> TaskAdvance AAT -> IsCloseToTarget mit !valid() (AATPoint.cpp:60-61)
    for _ in range(max(12, N // 100)):
        n = random.randint(2, 4)
        pts = ot_points(n)
        pts[-1] = (pts[-1][0], pts[-1][1], random.choice([1, 3]))
        hdr = ot_header(n)
        ptk = []
        for (p, rad, kind) in pts:
            ptk += [fp(p), h(rad), u(kind)]
        ops = []

        def add_op2(op, idx=0, kind=0):
            p = (random.uniform(-0.4, 0.4), random.uniform(0.7, 1.0))
            ops.extend([u(op), u(idx), u(kind), fp(p), h(random.choice([500.0, 2000.0, 5000.0]))])
        # letzter Punkt ist beim Aufbau immer FINISH: per Replace (Op 2, kind&1 = AAT) durch einen AAT-Punkt ersetzen
        ops.extend([u(2), u(n - 1), u(random.choice([1, 3])), fp(pts[-1][0]), h(pts[-1][1])])
        add_op2(4, n - 1)
        # Flugzustand genau im Sektor des letzten AAT-Punktes (Mittelpunkt), sonst wird CheckTargetInside nie erreicht
        for _ in range(random.randint(1, 3)):
            ops.extend([u(14), u(0), u(0), fp(pts[-1][0]), h(random.choice([500.0, 2000.0, 5000.0]))])
        w4b2.append(cmd("ot_build", *hdr, u(n), *ptk, u(len(ops) // 5), *ops))
    random.setstate(st)


ot_cova9()


def ot_cova13():
    # cova13: Remove(0) ohne UpdateGeometry (kind-Bit 32), dann Update: Punkt 0 bleibt AFTER_ACTIVE, taskpoint_start = null
    # (OrderedTask.cpp:460 -> ScanDistanceTravelled :427 -> TaskLeg.cpp:96-98, Rust task_leg.rs:173).
    st = random.getstate()
    random.seed(130013)
    for _ in range(max(12, N // 100)):
        n = random.randint(3, 4)
        pts = ot_points(n)
        hdr = ot_header(n)
        ptk = []
        for (p, rad, kind) in pts:
            ptk += [fp(p), h(rad), u(kind)]
        ops = []

        def add_op3(op, idx=0, kind=0):
            p = (random.uniform(-0.4, 0.4), random.uniform(0.7, 1.0))
            ops.extend([u(op), u(idx), u(kind), fp(p), h(random.choice([500.0, 2000.0, 5000.0]))])
        # Start per Replace durch AAT/AST ersetzen (Geometrie wird aktualisiert, taskpoint_start = null)
        add_op3(2, 0, random.choice([1, 0, 3]))
        if random.random() < 0.5:
            add_op3(2, 1, random.choice([1, 3, 0]))
        add_op3(3, 0, 32)          # Remove(0) ohne UpdateGeometry
        for _ in range(random.randint(1, 3)):
            add_op3(14, 0, random.choice([0, 0, 1]))
            if random.random() < 0.3:
                add_op3(4, random.randint(0, 2))
        w4b2.append(cmd("ot_build", *hdr, u(n), *ptk, u(len(ops) // 5), *ops))
    random.setstate(st)


ot_cova13()


def ot_cova7():
    # cova7: Zusatzstart entfernen, waehrend die Aufgabe nur noch 0/1 Punkt hat (ordered_task remove_optional_start)
    st = random.getstate()
    random.seed(70007)
    for _ in range(max(6, N // 100)):
        n = random.randint(2, 4)
        pts = ot_points(n)
        hdr = ot_header(n)
        ptk = []
        for (pp, rad, kind) in pts:
            ptk += [fp(pp), h(rad), u(kind)]
        ops = []

        def add(op, idx, kind=0):
            ops.extend([u(op), u(idx), u(kind), fp((0.1, 0.8)), h(3000.0)])
        add(6, 0)
        if random.random() < 0.5:
            add(6, 0, 2)
        for _k in range(n - random.choice([0, 1])):
            add(3, 0)
        add(8, 0)
        add(8, 0)
        w4b2.append(cmd("ot_build", *hdr, u(n), *ptk, u(len(ops) // 5), *ops))
    random.setstate(st)


ot_cova7()


# ---- W4B3: Factory-Folgen (factory) und TaskManager (taskmgr) ----
w4b3 = []


frnd = random.Random(7)


def fac_cases(cnt):
    for _ in range(cnt):
        ft = random.randint(0, 8)
        ops = []
        base = (random.uniform(-0.4, 0.4), random.uniform(0.7, 1.0))
        side = random.choice([20000.0, 50000.0, 100000.0, random.uniform(10000, 150000)])
        brg = random.uniform(0, TAU)
        tri = [base, offset(base, brg, side), offset(base, brg + random.choice([1.047, 1.2, 0.9, random.uniform(0.5, 1.8)]), side * random.choice([1.0, 1.0, 0.8, 1.3])), base]
        if random.random() < 0.7:
            k = random.choice([4, 4, 4, 3, 5])
            pos = tri if k == 4 else [base] + [offset(base, random.uniform(0, TAU), random.uniform(10000, 100000)) for _ in range(k - 1)]
            for i in range(k):
                pt = 0 if i == 0 else (2 if i == k - 1 else 1)
                p = pos[i] if i < len(pos) else tri[-1]
                ops += [u(8), u(0), u(pt), fp(p), u(1)]
        nops = random.randint(1, 7) if ops else random.randint(3, 10)
        n_ops_total = len(ops) // 5
        for _ in range(nops):
            op = random.choice([0, 0, 1, 1, 2, 3, 3, 4, 5, 5, 6, 7, 8, 8, 9, 10, 11, 12, 12, 12, 13, 13, 14, 15, 15, 16, 16, 17, 17, 18, 19])
            idx = random.randint(0, 6)
            if op == 7:
                idx = random.randint(0, 8)
            pt = random.randint(0, 18)
            if op == 6:
                pt = random.choice([0, 1, 2, 15, 3, 0, 1, 2])
            if op == 8:
                pt = random.randint(0, 2)
            if op in (12, 13):
                idx = random.choice([50000, 50001, 50002, 100000, 100001, 100002, 200000, 200001, 200002, random.randint(100, 3000000)])
            p = offset(base, random.uniform(0, TAU), random.choice([5000.0, 30000.0, 90000.0]))
            ops += [u(op), u(idx), u(pt), fp(p), u(random.choice([0, 1, 1]))]
        if frnd.random() < 0.6:
            # Fabrikwechsel mit Anpassung der Punkttypen (Mutationszweige): typisierte Punkte, dann SetFactory + Mutate + Regeln
            for _ in range(frnd.randint(0, 3)):
                op = frnd.choice([13, 16, 17, 6])
                p = offset(base, frnd.uniform(0, TAU), frnd.choice([5000.0, 30000.0, 90000.0]))
                ops += [u(op), u(frnd.choice([50000, 100000, 200000]) if op == 13 else frnd.choice([0, 1, 2])), u(frnd.randint(0, 18)), fp(p), u(frnd.choice([0, 1, 1]))]
            for _ in range(frnd.randint(1, 3)):
                p = base
                ops += [u(7), u(frnd.randint(0, 8)), u(0), fp(p), u(0)]
                for op in frnd.choice([[5], [5, 9], [5, 10], [5, 11], [10, 5], [11]]):
                    ops += [u(op), u(frnd.randint(0, 3)), u(0), fp(p), u(1)]
        w4b3.append(cmd("factory", u(ft), u(len(ops) // 5), *ops))


def tm_cases(cnt):
    for _ in range(cnt):
        n = 2 if random.random() < 0.25 else random.randint(2, 6)
        pts = ot_points(n)
        hdr = ot_header(n)
        ptk = []
        for (p, rad, kind) in pts:
            ptk += [fp(p), h(rad), u(kind)]
        t = 1000.0 * random.randint(1, 20)
        alt = random.uniform(1200, 3500)
        gs = random.uniform(25, 45)
        wb, ws = random.uniform(0, TAU), random.choice([0.0, 3.0, 8.0])
        path = []
        for i, (p, rad, kind) in enumerate(pts):
            ang = random.uniform(0, TAU)
            seq = [2.2, 0.4, 1.6] if (i == 0 or random.random() < 0.7) else random.sample([2.2, 1.4, 0.6, 0.1, 0.8, 1.3], random.randint(2, 4))
            if i == n - 1 and random.random() < 0.8:
                seq = [2.2, 0.5]
            for f in seq:
                path.append(offset(p, ang, max(2.0, f * rad)))
        opl = []
        nops = random.randint(3, 12)
        pi = 0

        def chunk_op(m, nidle):
            nonlocal pi, t, alt
            ch = path[pi:pi + m] if pi < len(path) else [offset(pts[-1][0], random.uniform(0, TAU), random.uniform(500, 40000))]
            pi += m
            sts = []
            for pos in ch:
                t += random.uniform(5, 300)
                alt = max(100.0, alt + random.uniform(-250, 200))
                sts.append(ot_state_tokens(t, pos, alt, gs + random.uniform(-3, 3), random.uniform(0, TAU), wb, ws, 1))
            return [u(0), u(len(sts)), u(nidle)] + [x for st in sts for x in st]

        flown = False  # nach Flug ersetzt Commit Punkte: neue Beine haben in C++ uninitialisiertes vector_planned (UB)
        sz = n  # untere Schaetzung der Aufgabengroesse (leere Aufgabe: C++-Ausgabe uninitialisiert)
        if random.random() < 0.25:
            # Moduswechsel Ordered->Abort->(Aufgabe kleiner)->Resume, auch auf Ein-Punkt-Aufgabe
            for _ in range(1):
                opl.append([u(1)])
                opl.append([u(9), u(random.randint(0, max(0, n - 2)))])
                sz -= 1
                opl.append([u(random.choice([2, 2, 1]))])
        elif random.random() < 0.5:
            flown = True
            # gefuehrter Anfang: Start ueberfliegen, dann Aktivpunkt/MC aendern, weiter fliegen
            opl.append(chunk_op(3, 2))
            opl.append(chunk_op(random.randint(1, 3), 2))
            for _ in range(1):
                opl.append([u(4), u(random.randint(0, min(n, 2)))])
                opl.append([u(11), h(random.choice([0.5, 1.0, 2.0, random.uniform(0.0, 4.0)]))])
                opl.append(chunk_op(random.randint(1, 3), random.choice([1, 2, 2])))
        for _ in range(nops):
            op = random.choice([0, 0, 0, 0, 0, 1, 1, 2, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 11])
            if op == 9 and (sz <= 1 or flown):
                op = 10
            if op == 0:
                flown = True
            if op == 7:
                sz += 1
            if op == 9:
                sz -= 1
            if op == 0:
                m = random.randint(1, 6)
                chunk = path[pi:pi + m] if pi < len(path) else [offset(pts[-1][0], random.uniform(0, TAU), random.uniform(500, 40000))]
                pi += m
                sts = []
                for pos in chunk:
                    t += random.uniform(5, 300)
                    alt = max(100.0, alt + random.uniform(-250, 200))
                    sts.append(ot_state_tokens(t, pos, alt, gs + random.uniform(-3, 3), random.uniform(0, TAU), wb, ws,
                                               0 if random.random() < 0.05 else 1))
                ops = [u(0), u(len(sts)), u(random.choice([0, 0, 1, 2]))] + [x for st in sts for x in st]
            elif op == 3:
                ops = [u(3), fp(offset(pts[random.randint(0, n - 1)][0], random.uniform(0, TAU), random.uniform(0, 30000))), u(500 + random.randint(0, 5))]
            elif op == 4:
                ops = [u(4), u(random.randint(0, n))]
            elif op == 5:
                ops = [u(5), str(random.choice([-2, -1, 1, 1, 2]))]
            elif op == 7:
                ops = [u(7), fp(offset(pts[-1][0], random.uniform(0, TAU), random.uniform(10000, 80000))), h(random.choice([500.0, 5000.0, 20000.0])),
                        u(random.choice([0, 1, 2, 3, 16, 8]))]
            elif op == 8:
                ops = [u(8), u(random.choice([4, 5, 6, 7, 8, 0, 2, 3]))]
            elif op == 9:
                ops = [u(9), u(random.randint(0, max(0, sz)))]
                if random.random() < 0.7:
                    opl.append(ops)
                    ops = [u(random.choice([1, 2, 2]))]
            elif op == 11:
                ops = [u(11), h(random.choice([0.0, 0.5, 1.0, 2.5, random.uniform(0.0, 4.0)]))]
            else:
                ops = [u(op)]
        opl.append(ops)
        w4b3.append(cmd("taskmgr", *hdr, u(n), *ptk, u(len(opl)), *[x for o_ in opl for x in o_]))


def tm_invalid_home():
    """cova6: Abort-Modus HOME mit Heimat-Wegpunkt an ungueltiger Position (GeoPoint::Invalid = (0, 2*pi)):
    TaskManager.cpp:263-275 -> SetTaskDestination(ungueltig) -> AlternateTask::ClientUpdate kehrt zurueck
    (AlternateTask.cpp:39). Eigener Zufallsstrom, aendert die uebrigen Folgen nicht."""
    saved = random.getstate()
    random.seed(60606)
    try:
        for rep in range(8):
            n = 2 + rep % 3
            pts = ot_points(n)
            hdr = ot_header(n)
            ptk = []
            for (p_, rad, kind) in pts:
                ptk += [fp(p_), h(rad), u(kind)]
            wl = []
            for k in range(3):
                wl += [fp(offset(pts[0][0], 0.5 + k, 8000.0 * (k + 1))), u(1), h(300.0)]
            wl += [fp((0.0, TAU)), u(1), h(300.0)]
            home = 4 if rep % 4 != 3 else 0
            sts = [ot_state_tokens(1000.0 + 20.0 * i, offset(pts[0][0], 1.0 + i, 4000.0 * (i + 1)), 2500.0, 35.0, 1.0, 0.5, 3.0, 1) for i in range(3)]
            opl = [[u(20), u(0), h(1.0), u(0), u(1), u(2)],
                   [u(0), u(3), u(1)] + [x for st in sts for x in st]]
            if rep >= 4:
                opl.append([u(1)])
                opl.append([u(0), u(2), u(1)] + [x for st in sts[:2] for x in st])
            w4b3.append(cmd("taskmgr2", *hdr, u(n), *ptk, u(4), *wl, u(home), u(len(opl)), *[x for o_ in opl for x in o_]))
    finally:
        random.setstate(saved)


tm_invalid_home()


def tm_remove_last_fly():
    """fix1 (Widerleger mut1, ordered_task.rs:1319 `i + 1 < n_task`): Ziel entfernen (Op 9, Commit), danach durch den Start
    in den neuen letzten Wendepunkt (AST) fliegen. Dann ist i + 1 == n_task: kein Weiterschalten.
    Eigener Zufallsstrom, aendert die uebrigen Folgen nicht."""
    saved = random.getstate()
    random.seed(71717)
    try:
        for rep in range(16):
            n = 3 + rep % 3
            pts = [(p_, rad_, 0) for (p_, rad_, k_) in ot_points(n)]  # nur Zylinder (andere Arten stuerzen in C++ nach Op 9 ab)
            hdr = ot_header(n)
            ptk = []
            for (p_, rad, kind) in pts:
                ptk += [fp(p_), h(rad), u(kind)]
            nrem = 1 if rep < 10 else 2
            if n - nrem < 2:
                nrem = 1
            opl = [[u(9), u(n - 1 - k)] for k in range(nrem)]
            keep = n - nrem
            t = 1000.0 * random.randint(1, 20)
            alt = random.uniform(1200, 3500)
            ang = random.uniform(0, TAU)
            sts = []
            for i in range(keep):
                p_, rad, kind = pts[i]
                for f in ([2.2, 0.4, 1.6] if i == 0 else [2.2, 0.4, 0.3, 1.6]):
                    t += random.uniform(5, 120)
                    sts.append(ot_state_tokens(t, offset(p_, ang, max(2.0, f * rad)), alt, 35.0, random.uniform(0, TAU), 0.5, 3.0, 1))
            if rep % 2:
                half = len(sts) // 2
                opl.append([u(0), u(half), u(1)] + [x for st in sts[:half] for x in st])
                opl.append([u(0), u(len(sts) - half), u(1)] + [x for st in sts[half:] for x in st])
            else:
                opl.append([u(0), u(len(sts)), u(1)] + [x for st in sts for x in st])
            w4b3.append(cmd("taskmgr", *hdr, u(n), *ptk, u(len(opl)), *[x for o_ in opl for x in o_]))
    finally:
        random.setstate(saved)


tm_remove_last_fly()


def tm_margin_null():
    """cova6: optimise_targets_margin = 0 und aat_min_time = 0 -> aat_time = 0 (TaskManager.cpp UpdateCommonStatsTimes, else-Zweig).
    Neue Operation 29 (setzt die Marge). Eigener Zufallsstrom."""
    saved = random.getstate()
    random.seed(70707)
    try:
        for rep in range(6):
            n = 2 + rep % 3
            pts = ot_points(n)
            hdr = ot_header(n)
            hdr[5] = u(0 if rep % 2 == 0 else 3600)   # aat_min_time
            ptk = []
            for (p_, rad, kind) in pts:
                ptk += [fp(p_), h(rad), u(kind)]
            sts = [ot_state_tokens(1000.0 + 20.0 * i, offset(pts[0][0], 1.0 + i, 4000.0 * (i + 1)), 2500.0, 35.0, 1.0, 0.5, 3.0, 1) for i in range(2)]
            opl = [[u(29), u(0)],
                   [u(0), u(2), u(1)] + [x for st in sts for x in st],
                   [u(29), u(300 if rep < 3 else 0)],
                   [u(0), u(1), u(1)] + sts[0]]
            w4b3.append(cmd("taskmgr2", *hdr, u(n), *ptk, u(0), u(0), u(len(opl)), *[x for o_ in opl for x in o_]))
    finally:
        random.setstate(saved)


tm_margin_null()


def tm_automc7():
    """cova7: AutoMC Endanflug-Modus, Aufgabe gestartet, Endanflug-Flag aus Vorlauf gesetzt, dann UpdateAutoMC mit tiefem Flugzeug:
    TaskBestMc::search liefert false (mc 0 nicht erreichbar) -> mc_best = 0 (AbstractTask.cpp UpdateAutoMC, else-Zweig).
    Eigener Zufallsstrom."""
    saved = random.getstate()
    random.seed(90909)
    try:
        for rep in range(12):
            n = 2
            lon, lat = random.uniform(-0.4, 0.4), random.uniform(0.7, 1.0)
            p0 = (lon, lat)
            brg = random.uniform(0, TAU)
            p1 = offset(p0, brg, 45000.0)
            pts = [(p0, 5000.0, 0), (p1, 5000.0, 0)]
            hdr = ot_header(n)
            hdr[0] = h(1.0)
            ptk = []
            for (p_, rad, kind) in pts:
                ptk += [fp(p_), h(rad), u(kind)]
            hi = [3000.0, 5000.0, 8000.0][rep % 3]
            lo = [50.0, 300.0][(rep // 3) % 2]
            mode = [0, 2][(rep // 6) % 2]
            sts = [ot_state_tokens(1000.0, offset(p0, brg, 1000.0), hi, 35.0, brg, 0.5, 0.0, 1),
                   ot_state_tokens(1030.0, offset(p0, brg, 6500.0), hi, 35.0, brg, 0.5, 0.0, 1),
                   ot_state_tokens(1060.0, offset(p0, brg, 20000.0), hi, 35.0, brg, 0.5, 0.0, 1),
                   ot_state_tokens(1090.0, offset(p0, brg, 36000.0), hi, 35.0, brg, 0.5, 0.0, 1)]
            low = ot_state_tokens(1120.0, offset(p0, brg, 36500.0), lo, 35.0, brg, 0.5, 0.0, 1)
            opl = [[u(20), u(mode), h(1.0), u(0), u(1), u(2)],
                   [u(0), u(4), u(2)] + [x for st in sts for x in st],
                   [u(19)] + low + [h(random.choice([0.0, 1.0]))],
                   [u(19)] + sts[3] + [h(1.0)],
                   [u(19)] + low + [h(0.0)]]
            w4b3.append(cmd("taskmgr", *hdr, u(n), *ptk, u(len(opl)), *[x for o_ in opl for x in o_]))
    finally:
        random.setstate(saved)


tm_automc7()


def tm_automc8():
    """mut2: AutoMC-Filter (mc_lpf) Neustart/Reset. Endanflug-Modus (0), Aufgabe gestartet: UpdateAutoMC erst ausserhalb des Endanflugs
    (Zweig 'task_started', Filter reset), danach im Endanflug (Filter update mit mc>0), wieder zurueck, mit Reset (auto_mc aus/an) dazwischen.
    Ausgegeben wird je Aufruf GetMC (= mc_best). Eigener Zufallsstrom."""
    saved = random.getstate()
    random.seed(80808)
    try:
        for rep in range(24):
            n = 2
            lon, lat = random.uniform(-0.4, 0.4), random.uniform(0.7, 1.0)
            p0 = (lon, lat)
            brg = random.uniform(0, TAU)
            p1 = offset(p0, brg, random.choice([30000.0, 45000.0, 60000.0]))
            pts = [(p0, 5000.0, 0), (p1, 5000.0, 0)]
            hdr = ot_header(n)
            hdr[0] = h(1.0)
            ptk = []
            for (p_, rad, kind) in pts:
                ptk += [fp(p_), h(rad), u(kind)]
            hi = [1500.0, 3000.0, 5000.0, 8000.0][rep % 4]
            dist = [1000.0, 6500.0, 12000.0, 20000.0, 28000.0, 36000.0, 40000.0]
            lo = [50.0, 300.0, 700.0][rep % 3]
            # ab Index 2 wechselt die Hoehe (tief: kein Endanflug -> Zweig "Aufgabe gestartet"; hoch: Endanflug mit mc>0)
            alts = [hi, hi] + [lo if (k + rep // 3) % 2 == 0 else hi for k in range(5)]
            sts = [ot_state_tokens(1000.0 + 30.0 * k, offset(p0, brg, d), alts[k], 35.0, brg, 0.5, 0.0, 1) for k, d in enumerate(dist)]
            mode = [0, 0, 2, 1][(rep // 4) % 4]
            fb = [0.0, 1.0, 2.5][rep % 3]
            opl = [[u(20), u(mode), h(1.0), u(0), u(1), u(2)]]
            for k in range(len(sts)):
                opl.append([u(0), u(1), u(2)] + sts[k])
                opl.append([u(19)] + sts[k] + [h(fb)])
                opl.append([u(19)] + sts[k] + [h(fb)])
                if k == 3 and rep % 2:
                    opl.append([u(20), u(mode), h(1.0), u(0), u(0), u(2)])
                    opl.append([u(19)] + sts[k] + [h(fb)])
                    opl.append([u(20), u(mode), h(1.0), u(0), u(1), u(2)])
                    opl.append([u(19)] + sts[k] + [h(fb)])
            opl.append([u(19)] + sts[0] + [h(fb)])
            opl.append([u(19)] + sts[-1] + [h(fb)])
            w4b3.append(cmd("taskmgr", *hdr, u(n), *ptk, u(len(opl)), *[x for o_ in opl for x in o_]))
    finally:
        random.setstate(saved)


tm_automc8()


def fac_cova7():
    """cova7: Factory-Folgen fuer Mutationszweige (eigener Zufallsstrom).
    (a) Zwischenpunkt unpruefbar (am=0) auf Position 0, dann MutateTPsToTaskType in MIXED/TOURING:
        is_valid_type false (Position 0 ist kein Zwischenpunkt), Typ aber gueltig -> GetMutatedPointType-Basis,
        AST/AAT-Zweig ohne Typwechsel (AbstractTaskFactory.cpp:61-65).
    (b) Neue Operation 20: AppendOptionalStart(Punkt beliebigen Typs, auto_mutate) -> bei ungueltigem Typ
        CreateStart-Umwandlung (AbstractTaskFactory.cpp:1091-1094)."""
    saved = random.getstate()
    random.seed(80808)
    try:
        base = (0.1, 0.9)
        for ft in (5, 7, 8):
            for pt in (8, 10, 3):
                for extra in range(3):
                    ops = [u(0), u(0), u(pt), fp(offset(base, 0.5, 20000.0)), u(0)]
                    for k in range(extra):
                        ops += [u(0), u(0), u(pt), fp(offset(base, 1.0 + k, 30000.0 * (k + 1))), u(0)]
                    ops += [u(5), u(0), u(0), fp(base), u(1)]
                    w4b3.append(cmd("factory", u(ft), u(len(ops) // 5), *ops))
        for ft in range(9):
            for pt in (0, 2, 8, 10, 14, 3, 15):
                for am in (0, 1):
                    for pre in (0, 1):
                        ops = []
                        if pre:
                            ops += [u(0), u(0), u(0), fp(base), u(1)]
                        ops += [u(20), u(0), u(pt), fp(offset(base, 0.7, 15000.0)), u(am)]
                        ops += [u(20), u(0), u(pt), fp(offset(base, 1.9, 25000.0)), u(am)]
                        w4b3.append(cmd("factory", u(ft), u(len(ops) // 5), *ops))
        # (c) MutateClosedFinish: geschlossene Fabrik, letzter Punkt (Finishposition) ist kein Finish
        #     (AbstractTaskFactory.cpp:1070ff, is_finish == false)
        for ft in (1, 2, 3, 0):
            for npts in (3, 4, 5):
                for lastpt in (3, 8, 12):
                    ops = [u(0), u(0), u(0), fp(base), u(0)]
                    for k in range(1, npts):
                        ops += [u(0), u(0), u(3 if k < npts - 1 else lastpt), fp(offset(base, 0.5 + k, 20000.0 * (1 + (k % 2)))), u(0)]
                    ops += [u(11), u(0), u(0), fp(base), u(1)]
                    w4b3.append(cmd("factory", u(ft), u(len(ops) // 5), *ops))
    finally:
        random.setstate(saved)


fac_cova7()


fac_cases(max(250, N // 8))


def fac_oz_edges():
    """Feste Randfaelle der OZ-Groessengrenzen in ValidateFAIOZs (1000.01/2000.01/500.01)."""
    b0 = (0.2, 0.9)
    pts = [b0, offset(b0, 1.0, 30000.0), offset(b0, 2.0, 30000.0)]
    for ft in (0, 1, 7):
        for which in range(4):
            base = [2000.0, 500.0, 2000.0, 1000.0][which]
            for dd in (0.0, 0.005, 0.01, 0.02, 0.3, 1.0):
                sz = int(round((base + dd) * 100))
                st = [u(13), u(sz if which == 3 else 100000), u(0), fp(pts[0]), u(1)] if which == 3 \
                    else [u(12), u(sz if which == 0 else 200000), u(1), fp(pts[0]), u(1)]
                tp = [u(12), u(sz if which == 1 else 50000), u(8), fp(pts[1]), u(1)]
                fi = [u(12), u(sz if which == 2 else 200000), u(13), fp(pts[2]), u(1)]
                ops = st + tp + fi
                w4b3.append(cmd("factory", u(ft), u(3), *ops))


fac_oz_edges()

def fac_sys():
    """cova2: systematische Factory-Folgen (alle 9 Fabriken, typisierte Punkte, Remove/Insert/Replace mit Auto-Mutation,
    Fabrikwechsel + Mutate). Eigener Zufallsstrom, aendert die uebrigen Folgen nicht."""
    rg = random.Random(4242)
    for ft in range(9):
        for rep in range(70):
            base = (rg.uniform(-0.4, 0.4), rg.uniform(0.7, 1.0))
            k = rg.choice([1, 2, 3, 3, 4, 4, 5, 6])
            ops = []

            def fo(op, idx, pt, am, p=None):
                return [u(op), u(idx), u(pt), fp(p or offset(base, rg.uniform(0, TAU), rg.choice([5000.0, 30000.0, 90000.0]))), u(am)]

            def legal(pos, last):
                if pos == 0:
                    return rg.choice([0, 1, 2, 15])
                if pos == last:
                    return rg.choice([12, 13, 14])
                return rg.choice([3, 4, 5, 6, 7, 8, 9, 10, 11, 16, 17, 18])

            for i in range(k):
                pt = legal(i, k - 1) if rg.random() < 0.6 else rg.randint(0, 18)
                ops += fo(0, 0, pt, rg.choice([0, 0, 1]))
            for _ in range(rg.randint(1, 4)):
                what = rg.randint(0, 9)
                if what == 0:
                    ops += fo(3, k - 1, 0, 1)          # letzten entfernen
                elif what == 1:
                    ops += fo(3, rg.randint(0, k), 0, 1)
                elif what == 2:
                    ops += fo(1, 0, rg.choice([0, 1, 2, 15, 3, 14]), 1)     # an Position 0 einfuegen
                elif what == 3:
                    ops += fo(1, rg.randint(1, k), rg.randint(0, 18), 1)
                elif what == 4:
                    ops += fo(2, k - 1, rg.choice([0, 1, 2, 15, 3, 12, 13, 14]), 1)   # letzten ersetzen
                elif what == 5:
                    ops += fo(2, rg.randint(0, k), rg.randint(0, 18), rg.randint(0, 1))
                elif what == 6:
                    ops += fo(7, rg.randint(0, 8), 0, 0) + fo(5, 0, 0, 1) + fo(rg.choice([10, 11, 9]), 0, 0, 1)
                elif what == 7:
                    ops += fo(6, 0, rg.choice([0, 1, 2, 15, 3]), rg.randint(0, 1))
                elif what == 8:
                    ops += fo(15, 0, 0, 1)
                else:
                    ops += fo(8, 0, rg.randint(0, 2), 1)
            w4b3.append(cmd("factory", u(ft), u(len(ops) // 5), *ops))


fac_sys()
tm_cases(max(250, N // 8))


def tm2_cases(cnt, extra=False, unreach=False, aat_vals=None, w18=False):
    """taskmgr2: echte Wegpunktmenge (Abort/Goto/Alternates), Ziele, AutoMC, Verhalten, Getter."""
    for _ in range(cnt):
        n = 2 if random.random() < 0.2 else random.randint(2, 5)
        pts = ot_points(n)
        hdr = ot_header(n)
        ptk = []
        for (p, rad, kind) in pts:
            ptk += [fp(p), h(rad), u(kind)]
        nw = random.randint(0, 12)
        wl = []
        for k in range(nw):
            r0 = random.random()
            if r0 < 0.3:
                # Nahe (<100 m) nur an Zwischenpunkten: `OrderedTask::Replace` laesst `taskpoint_start/finish` (rohe
                # Zeiger) auf den freigegebenen alten Punkt zeigen -> im Original UB, wenn Start/Ziel ersetzt wird
                d0 = random.choice([0.5, 20.0, 60.0, 90.0, 140.0, 4000.0, 15000.0, 40000.0])  # 0.0 m: GlideSolutionRemaining mit distance 0 -> MacCready::SolveVertical (MacCready.cpp:39-47) laesst time_virtual uninitialisiert (GlideResult.hpp:117, kein Initialisierer) -> Sortierschluessel in AbortTask::FillReachable (AbortTask.cpp:150) UB
                if d0 < 100.0 and n < 3:
                    d0 = 4000.0
                c = pts[random.randint(1, n - 2) if d0 < 100.0 else random.randint(0, n - 1)][0]
                loc = offset(c, random.uniform(0, TAU), d0)
            else:
                c = pts[random.randint(0, n - 1)][0]
                loc = offset(c, random.uniform(0, TAU), random.uniform(1000, 120000))
            ty = random.choice([1, 2, 2, 1, 0, 3])
            if random.random() < 0.3:
                ty |= 64
            wl += [fp(loc), u(ty), h(random.uniform(3500.0, 6000.0) if unreach else random.uniform(0.0, 1500.0))]
        home = random.randint(0, nw)
        t = 1000.0 * random.randint(1, 20)
        alt = random.uniform(300, 900) if unreach else random.uniform(1500, 3500)
        gs = random.uniform(25, 45)
        wb, ws = random.uniform(0, TAU), random.choice([0.0, 3.0, 8.0])

        def stt(pos, flying=1):
            nonlocal t, alt
            t += random.uniform(5, 300)
            alt = max(300.0, alt + random.uniform(-250, 200))
            if random.random() < 0.2 and not unreach:
                alt += random.uniform(2000, 9000)
            return ot_state_tokens(t, pos, alt, gs + random.uniform(-3, 3), random.uniform(0, TAU), wb, ws, flying)

        def rpos():
            c = pts[random.randint(0, n - 1)][0]
            return offset(c, random.uniform(0, TAU), random.choice([300.0, 3000.0, 15000.0, 50000.0]))

        opl = []
        flown = False
        for _ in range(random.randint(4, 14)):
            op = random.choice([0, 0, 0, 1, 1, 2, 3, 4, 5, 6, 11, 12, 12, 13, 13, 14, 15, 16, 17, 17, 18, 19, 19, 20, 21, 22, 22, 23, 23, 23, 24, 24, 10, 10, 25, 25, 25, 25, 19, 19, 20, 20, 0, 0])
            if extra:
                op = random.choice(([30, 30, 31, 31, 31, 31, 32, 32, 26, 26, 26, 12, 12, 13, 22, 19] if w18 else []) + [26, 26, 27, 27, 21, 21, 0, 0, 4, 11, 16, 14, 15, 23, 19, 22, 12, 3, 3, 1, 2, 5, 13, 13, 20, 20, 28, 28, 28, 3, 3])
            if os.environ.get("TM2_ONLY"):
                op = random.choice([int(x) for x in os.environ["TM2_ONLY"].split(",")])
            if op == 0:
                m = random.randint(1, 4)
                sts = [stt(rpos(), 0 if random.random() < 0.05 else 1) for _ in range(m)]
                if random.random() < 0.25:
                    # Startueberflug: erst im Startsektor, dann weit draussen, mit Geschwindigkeitsvorgabe
                    m = 2
                    gs_alt, gs = gs, random.choice([20.0, 38.0, 60.0])
                    sts = [stt(pts[0][0]), stt(offset(pts[0][0], random.uniform(0, TAU), random.choice([4000.0, 20000.0])))]
                    gs = gs_alt
                r_ = random.random()
                if r_ < 0.2:
                    # Flug durch alle Wendepunkte (Start verlassen, Zonen nacheinander betreten)
                    path = [pts[0][0], offset(pts[0][0], random.uniform(0, TAU), 3000.0)] + [pts[k][0] for k in range(1, n)]
                    sts = [stt(q) for q in path]
                    m = len(sts)
                elif r_ < 0.3:
                    # zwei fast gleiche Orte (Dijkstra-Wiederverwendung)
                    q = rpos()
                    sts = [stt(q), stt(offset(q, random.uniform(0, TAU), 5.0))]
                    m = 2
                if random.random() < 0.08:
                    sts.reverse()  # Zeitsprung rueckwaerts
                if random.random() < 0.05:
                    k_ = random.randrange(m)
                    sts[k_] = stt((0.0, TAU), 1)  # ungueltiger Ort
                flown = True
                opl.append([u(0), u(m), u(int(os.environ.get('TM2_NIDLE', random.choice([0, 1, 2]))))] + [x for st in sts for x in st])
            elif op == 3:
                opl.append([u(3), fp(rpos()), u(500 + random.randint(0, 5))])
            elif op == 4:
                opl.append([u(4), u(random.randint(0, n))])
            elif op == 5:
                opl.append([u(5), str(random.choice([-2, -1, 1, 1, 2]))])
            elif op == 11:
                opl.append([u(11), h(random.choice([0.0, 0.5, 1.0, 2.5, random.uniform(0.0, 4.0)]))])
            elif op == 30:
                opl.append([u(30), u(random.randint(0, 1))])
            elif op == 32:
                opl.append([u(32), u(random.randint(0, 2))])
            elif op == 31:
                opl.append([u(31)] + stt(rpos() if random.random() < 0.7 else (0.0, TAU), 1) + [fp(rpos())])
            elif op == 12:
                opl.append([u(12), u(random.randint(0, nw + 1))])
            elif op == 13:
                c = pts[random.randint(0, n - 1)][0]
                opl.append([u(13), fp(offset(c, random.uniform(0, TAU), random.choice([0.0, 100.0, 4900.0, 5100.0, 30000.0]))),
                            h(random.uniform(0.0, 800.0))])
            elif op == 14:
                opl.append([u(14), u(random.randint(0, n)), fp(rpos()), u(random.randint(0, 1))])
            elif op == 15:
                opl.append([u(15), u(random.randint(0, n)), h(random.uniform(-1.0, 1.0)), h(random.uniform(0, TAU))])
            elif op == 16:
                opl.append([u(16), u(random.randint(0, n)), u(random.randint(0, 1))])
            elif op == 17:
                opl.append([u(17), h(random.choice([1.0e10, random.uniform(-0.5, 0.5), -2.0, 2.0]))])
            elif op == 19:
                opl.append([u(19)] + stt(rpos() if random.random() < 0.85 else (0.0, TAU), 1) + [h(random.choice([0.0, 0.0, 1.0, 2.0]))])
            elif op == 20:
                opl.append([u(20), u(random.randint(0, 2)), h(random.choice([0.0, 0.5, 1.0, 2.0])), u(random.randint(0, 1)), u(1 if random.random() < 0.8 else 0), u(random.randint(0, 2))])
            elif op == 21:
                opl.append([u(21), h(random.choice([0.0, 30.0, 35.0, 40.0, 55.0, 70.0, 100.0])), u(random.choice(aat_vals or [0, 0, 1800, 7200])), u(random.randint(0, 1)), u(random.randint(0, 2))])
            elif op == 22:
                opl.append([u(22), u(random.randint(0, n))])
            elif op == 26:
                opl.append([u(26), u(random.randint(0, 3))])
            elif op == 27:
                opl.append([u(27)])
            elif op == 28:
                opl.append([u(28), u(random.randint(0, 1))])
            elif op == 25:
                opl.append([u(25), fp(rpos()), h(random.choice([500.0, 3000.0])), u(random.randint(0, 31)), u(random.randint(0, 4)), u(random.randint(0, 3))])
            elif op == 23:
                opl.append([u(23), u(random.randint(0, n + 1)), h(random.choice([0.0, 0.3, 1.0, random.uniform(0.0, 1.0)]))])
            elif op == 18 and (nw == 0 or flown):
                # leere Menge: Projektion ungueltig, C++ bricht bei ProjectInteger ab (Assert).
                # Nach einem Flug (Start betreten) liest das Original `TaskLeg::vector_planned` frisch ersetzter Punkte
                # uninitialisiert (UB, `ScanDistancePlanned` laeuft nur bei nicht betretenem Start) -> nur vor dem Flug
                continue
            else:
                opl.append([u(op)])
        if extra:
            # Modus-/Polar-Schwanz: nach SetMode bzw. ungueltigem Polar noch Fluege, Bedienung und Idle
            for _ in range(random.randint(1, 3)):
                if random.random() < 0.5:
                    opl.append([u(28), u(0)])
                    opl.append([u(3), fp(rpos()), u(500 + random.randint(0, 5))])
                opl.append([u(26), u(random.randint(0, 3))])
                if random.random() < 0.4:
                    opl.append([u(27)])
                opl.append([u(0), u(2), u(random.choice([0, 1, 2]))] + [x for st in (stt(rpos()), stt(rpos())) for x in st])
                if random.random() < 0.5:
                    opl.append([u(random.choice([1, 2, 6]))])
        if os.environ.get("DBGOPS"): sys.stderr.write("CASE " + " ".join(str(o_[0]) + ("(" + o_[1] + ")" if o_[0] in ("00000001", ) else "") for o_ in opl) + "\n")
        if os.environ.get("DBGCUT"):
            _dc = globals().setdefault("_dbg_cnt", [0])
            _dc[0] += 1
            if _dc[0] - 1 != int(os.environ["DBGCASE"]):
                continue
            opl = opl[:int(os.environ["DBGCUT"])]
            opl = [o_ for i_, o_ in enumerate(opl) if str(i_) not in os.environ.get("DBGDROP", "").split(",")]
        w4b3.append(cmd("taskmgr2", *hdr, u(n), *ptk, u(nw), *wl, u(home), u(len(opl)), *[x for o_ in opl for x in o_]))


tm2_cases(max(300, N // 6))
_st = random.getstate()
random.seed(2027)
tm2_cases(max(300, N // 6), True)
random.seed(2031)
tm2_cases(max(200, N // 10), True, True)
random.seed(2034)
tm2_cases(max(200, N // 10), True, False, [1, 2, 30, 300, 1800])
random.seed(2041)
tm2_cases(max(300, N // 6), True, False, None, True)
random.setstate(_st)

# cova5: task_factory.rs:214 (EXCEEDS_MAX_TURNPOINTS): viele Punkte in grosser Fabrik (RT/MAT max 30), dann Wechsel auf
# Fabrik mit kleinerem Maximum (Touring/Mixed 10, AAT/FAI 13) und Validate (Op 5); OrderedTask::Append kennt kein Maximum
_f5 = random.Random(5152)
for ft0 in (0, 3, 4, 7):
    for npts in (11, 12, 14, 16):
        for tgt in range(9):
            base5 = (_f5.uniform(-0.4, 0.4), _f5.uniform(0.7, 1.0))
            ops5 = []
            for i in range(npts):
                pt5 = 0 if i == 0 else (2 if i == npts - 1 else 1)
                p5 = offset(base5, _f5.uniform(0, TAU), _f5.choice([20000.0, 60000.0]))
                ops5 += [u(8), u(0), u(pt5), fp(p5), u(1)]
            ops5 += [u(7), u(tgt), u(0), fp(base5), u(0), u(5), u(0), u(0), fp(base5), u(1)]
            w4b3.append(cmd("factory", u(ft0), u(len(ops5) // 5), *ops5))

out.extend(w4b2)
out.extend(w4b3)


# ---------------------------------------------------------------- grz3
# Grenzwerte der Konfiguration (Auftrag grz3), eigener Zufallsstrom.
# Die neuen Zeilen haengen am Ende; die alte Ausgabe bleibt unveraendert.
_g3 = random.Random(70933)
_g = []

# StartConstraints: max_height + max_height_margin laeuft in C++ als unsigned
# ueber, bevor nach double gewandelt wird (StartConstraints.cpp:59/61).
for _mh in (4294967295, 4294967294, 4294967290, 2147483648):
    for _mr in (1, 2, 5, 4294967295):
        for _ref in (0, 1):
            _a = _g3.choice([-1.0e300, -1.0, 0.0, 1.0, 10.0, 1.0e300])
            _elev = _g3.choice([-1000.0, 0.0, 500.0, 1.0e300])
            _g.append(cmd("startconstraints", h(0.0), u(_mh), u(_ref), u(0),
                          h(0.0), h(_a), h(_elev), h(0.0), u(_mr)))
# max_speed / speed / margin_speed an den Grenzen (double, kein Ueberlauf)
for _ms in (-1.0e300, -1.0, 0.0, 1.0e-300, 1.0, 1.0e300):
    for _sp in (-1.0e300, 0.0, 1.0e-300, 1.0, 1.0e300):
        _g.append(cmd("startconstraints", h(_ms), u(0), u(_g3.randint(0, 1)), u(0),
                      h(_sp), h(0.0), h(0.0),
                      h(_g3.choice([-1.0e300, 0.0, 1.0e300])), u(0)))
# max_height == 0 (Sonderfall) und fai_finish
for _ref in (0, 1):
    for _fai in (0, 1):
        _g.append(cmd("startconstraints", h(0.0), u(0), u(_ref), u(_fai),
                      h(0.0), h(_g3.choice([-1.0, 0.0, 1.0, 1.0e300])),
                      h(0.0), h(0.0), u(0)))

# FinishConstraints: min_height + elevation (unsigned + double, kein Ueberlauf)
for _mh in (0, 1, 4294967295):
    for _ref in (0, 1):
        for _alt in (-1.0e300, 0.0, 1.0e300):
            for _elev in (-1.0e300, 0.0, 1.0e300):
                _g.append(cmd("finishconstraints", u(_mh), u(_ref), h(_alt), h(_elev)))

# TaskBehaviour: optimise_targets_margin (duration<unsigned>) an den Grenzen,
# dazu risk_gamma/safety_mc/safety_height_arrival als double.
for _om in (0, 1, 4294967294, 4294967295):
    for _rng in (0, 1, 2):
        _g.append(cmd("taskbehaviour", u(_rng), u(_g3.randint(0, 1)), u(_g3.randint(0, 1)),
                      u(_g3.randint(0, 1)), h(_om), h(0.0), h(0.0), h(0.0),
                      u(4), u(0), u(0)))
for _rg in (-1.0e300, -1.0, 0.0, 1.0e-300, 1.0e300):
    for _sm in (-1.0e300, 0.0, 1.0e300):
        for _sh in (-1.0e300, 0.0, 1.0e300):
            _g.append(cmd("taskbehaviour", u(0), u(0), u(0), u(0), h(0.0),
                          h(_rg), h(_sm), h(_sh), u(4), u(0), u(0)))

for _ in range(3):
    _g.append(cmd("orderedsettings"))

# taskmgr2: aat_min_time + optimise_targets_margin laeuft in C++ als
# duration<unsigned> ueber (OrderedTask.cpp:633, TaskManager.cpp:126/127).
_bor = math.radians(10.0)
_blat = math.radians(48.0)


def _bo(dx, dy):
    return (_bor + dx, _blat + dy)


def _grz_state(t, p, alt, gs=30.0, tr=0.0, wb=0.0, wn=0.0, fly=1):
    return [h(t), fp(p), h(alt), h(gs), h(tr), h(wb), h(wn), u(fly)]


_grz_tri = [(_bo(-0.02, -0.01), 3000.0, 0),
            (_bo(0.02, 0.005), 3000.0, 1),
            (_bo(-0.005, 0.02), 3000.0, 0)]


def _grz_tm2(aatmin, margin, pts, maxh=0, minfin=0, nidle=1, nst=2, alt=1500.0,
             tail=None):
    toks = [h(0.0), h(1.0), h(0.0), u(0), u(4), u(aatmin), h(0.0), u(maxh), u(minfin),
            u(len(pts))]
    for (p, rad, kind) in pts:
        toks += [fp(p), h(rad), u(kind)]
    toks += [u(0), u(0)]
    tail = tail or []
    toks += [u(2 + len(tail))]
    toks += [u(29), u(margin)]
    toks += [u(0), u(nst), u(nidle)]
    for j in range(nst):
        toks += _grz_state(1000.0 + 100.0 * j, _bo(0.0, 0.0), alt)
    toks += tail
    return cmd("taskmgr2", *toks)


for (_am, _mg) in ((4294967295, 1), (4294967295, 2), (4294967295, 4294967295),
                   (4294967294, 2), (4294967290, 10), (1, 4294967295),
                   (0, 4294967295), (2147483648, 2147483648), (0, 0), (1000, 300)):
    _g.append(_grz_tm2(_am, _mg, _grz_tri))

for _mh in (0, 4294967295, 2147483648):
    for _alt in (-1.0e300, 0.0, 1.0e300):
        _g.append(_grz_tm2(0, 0, _grz_tri, maxh=_mh, alt=_alt))
        _g.append(_grz_tm2(4294967295, 1, _grz_tri, maxh=_mh, alt=_alt))

# Aufgaben mit 1 bzw. 2 Punkten und identischen Punkten
_grz_id = [(_bo(0.0, 0.0), 3000.0, 0)] * 3
for _pts in ([(_bo(0.0, 0.0), 3000.0, 0)],
             [(_bo(0.0, 0.0), 3000.0, 0), (_bo(0.0, 0.0), 3000.0, 0)],
             _grz_id,
             [(_bo(0.0, 0.0), 3000.0, 0), (_bo(0.0, 0.0), 3000.0, 1)]):
    _g.append(_grz_tm2(0, 0, _pts))
    _g.append(_grz_tm2(4294967295, 1, _pts))

# Zylinder-/Sektorradien knapp ueber 0 (0 und -0.0 treffen assert(radius>0),
# CylinderZone.hpp:27/34/47 und werden daher nicht erzeugt).
_grz_o = _bo(0.0, 0.0)
for _r in (5e-324, 1e-300, 1e-12):
    _g.append(cmd("cylinder", fp(_grz_o), h(_r), fp(_grz_o)))
    _g.append(cmd("sector", fp(_grz_o), h(_r), h(0.0), h(math.pi), fp(_grz_o)))
    _g.append(cmd("annular", fp(_grz_o), h(2.0 * _r), h(0.0), h(math.pi), h(_r), fp(_grz_o)))
    _g.append(cmd("symmetric", fp(_grz_o), h(_r), h(1.0), u(0), fp(_grz_o), fp(_grz_o), fp(_grz_o)))
for _r in (1e-300, 1e-12):
    _g.append(cmd("line", fp(_grz_o), h(_r), fp(_grz_o)))

# Startfenster-Zeiten 0..1439 (1440 und mehr treffen assert(minutes<MAX),
# time/RoughTime.hpp:41; 9999 = ungueltiger Zeitraum).
_grz_xp = [(_bo(-0.02, -0.01), 0, 2), (_bo(0.02, 0.005), 0, 0), (_bo(-0.005, 0.02), 0, 0)]


def _grz_xw(ov, ob, maxh=0, href=0, fai=0, faih=0.0, maxspeed=0.0):
    toks = [h(0.0), h(1.0), h(0.0), u(0), u(3), u(0),
            h(maxspeed), u(maxh), u(href), u(0), u(0), u(fai), h(faih), u(ov), u(ob)]
    for (p, kind, ent) in _grz_xp:
        toks += [fp(p), h(2000.0), u(ent), u(kind), u(0), u(0)]
    toks += [u(1), h(1000.0), fp(_bo(0.0, 0.0)), h(1500.0), h(30.0), h(0.0), h(0.0), h(0.0)]
    return cmd("x_tmctrav", *toks)


for (_ov, _ob) in ((0, 0), (0, 1), (0, 1439), (1, 1439), (1439, 1439), (1439, 0), (9999, 0)):
    _g.append(_grz_xw(_ov, _ob))
for (_ov, _ob) in ((0, 1439), (1, 0), (9999, 0)):
    for _mh in (0, 4294967295):
        _g.append(_grz_xw(_ov, _ob, maxh=_mh, href=1, fai=1, faih=500.0))

# w21: reines AbortTask (taskmgr2-Op 33): Glue-Funktionen u_* der Basisklasse (abort_task.rs:332-350, NoClient 44/45)
def _w21_abort(cnt):
    _rs = random.getstate()
    random.seed(2121)
    for _ in range(cnt):
        n = random.randint(2, 4)
        pts = ot_points(n)
        hdr = ot_header(n)
        ptk = []
        for (p, rad, kind) in pts:
            ptk += [fp(p), h(rad), u(kind)]
        nw = random.randint(0, 12)
        wl = []
        for k in range(nw):
            c = pts[random.randint(0, n - 1)][0]
            loc = offset(c, random.uniform(0, TAU), random.uniform(1000, 120000))
            ty = random.choice([1, 2, 2, 1, 0, 3])
            if random.random() < 0.3:
                ty |= 64
            wl += [fp(loc), u(ty), h(random.uniform(0.0, 1500.0))]
        home = random.randint(0, nw)
        t = 1000.0 * random.randint(1, 20)
        sts = []
        m = random.randint(1, 4)
        for j in range(m):
            t += random.uniform(5, 300)
            alt = random.uniform(300.0, 4500.0)
            c = pts[random.randint(0, n - 1)][0]
            pos = offset(c, random.uniform(0, TAU), random.choice([300.0, 3000.0, 15000.0, 50000.0]))
            if random.random() < 0.08:
                pos = (0.0, TAU)
            sts += ot_state_tokens(t, pos, alt, random.uniform(25, 45), random.uniform(0, TAU), random.uniform(0, TAU), random.choice([0.0, 3.0, 8.0]), 1)
        opl = [[u(33), u(m), u(random.randint(0, 3))] + sts]
        out_.append(cmd("taskmgr2", *hdr, u(n), *ptk, u(nw), *wl, u(home), u(len(opl)), *[x for o_ in opl for x in o_]))
    random.setstate(_rs)


out_ = []
_w21_abort(max(200, N // 4))
_g.extend(out_)



# ---------------------------------------------------------------- w24
# Gezielte Faelle fuer bisher nicht getroffene Zeilen (Auftrag w24). Eigener Zufallsstrom, Ausgabe nur angehaengt.
def _w24_ot(cnt):
    _rs = random.getstate()
    random.seed(240024)
    res = []
    for i in range(cnt):
        n = random.randint(3, 4)
        pts = ot_points(n)
        hdr = ot_header(n)
        ptk = []
        for (p_, rad, kind) in pts:
            ptk += [fp(p_), h(rad), u(kind)]
        ops = []

        def add(op, idx=0, kind=0, loc=None, rad=3000.0):
            lc = loc if loc is not None else offset(pts[0][0], random.uniform(0, TAU), random.choice([500.0, 20000.0, 60000.0]))
            ops.extend([u(op), u(idx), u(kind), fp(lc), h(rad)])
        # a) Zielpunkt entfernen (mit Geometrie), neuen Endpunkt per Append OHNE Geometrie anhaengen (taskpoint_start/finish bleiben
        #    gueltig, kein Replace des Zielzeigers), dann Update mit gueltigem Ort -> leere Randpunkte (Dijkstra FAILED)
        add(3, n - 1, 0)
        add(0, 0, random.choice([32, 32 | 1, 32 | 2]))
        for _ in range(random.randint(1, 2)):
            add(14, 0, 0, pts[0][0], random.choice([1500.0, 3000.0]))
        res.append(cmd("ot_build", *hdr, u(n), *ptk, u(len(ops) // 5), *ops))
    random.setstate(_rs)
    return res


fixed.extend(_g)

_w24 = []
_w24.extend(_w24_ot(max(12, N // 100)))
if os.environ.get("W24_NUR"):
    sys.stdout.write("\n".join(_w24) + "\n")
    sys.exit(0)
fixed.extend(_w24)

sys.stdout.write("\n".join(out + fixed) + "\n")
