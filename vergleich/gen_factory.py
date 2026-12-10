#!/usr/bin/env python3
# -*- coding: utf-8 -*-
# Generator fuer drv_factory (w10a): Fabriken je Aufgabentyp (Constraints, Typmengen, Standardgroessen, Settings,
# Punkterzeugung, Mutation, Operationsfolgen mit Validierung). Je Fabrik und Befehl mindestens 250 Faelle.
import math
import random
import struct
import sys

random.seed(1010)
N = int(sys.argv[1]) if len(sys.argv) > 1 else 2000
h = lambda x: struct.pack('>d', float(x)).hex()
u = lambda x: str(int(x))
PI = math.pi
TAU = 2.0 * PI
R_E = 6378137.0
F = 1.0 / 298.257223563
R_P = R_E * (1.0 - F)
PER = max(250, N // 8)   # Faelle je Fabrik und Befehl


def fp(p):
    return h(p[0]) + " " + h(p[1])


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


RADII = [-1.0, -1.0, 1.0, 500.0, 1000.0, 10000.0, 2500.0, 40000.0]


def rr():
    return random.choice(RADII + [random.uniform(1, 80000)])   # >0 oder -1: Radius 0 loest im Original ein assert (UB) aus


def rr_any():
    return random.choice(RADII + [random.uniform(-5, 80000)])


def base_pt():
    return (random.uniform(-0.4, 0.4), random.uniform(0.7, 1.0))


def settings():
    return [u(random.choice([0, 1, 3600, 10800, 14400, 86400])),
            h(random.choice([0.0, 50.0, 80.0, 1e9, random.uniform(0, 200)])),
            u(random.choice([0, 1000, 2000, 5000, 100000])),
            u(random.randint(0, 2)),
            u(random.randint(0, 1)), u(random.randint(0, 1)), u(random.randint(0, 1)),
            u(random.choice([0, 100, 300, 1500])),
            u(random.randint(0, 2)),
            u(random.randint(0, 1))]


def sector_defaults():
    return [u(random.choice([0, 1, 2, 15, 3, 8, 12])), u(random.randint(0, 18)), u(random.choice([8, 10, 12, 13, 14, 0]))]


def ctor_cases():
    out = []
    for ft in range(9):
        for i in range(PER):
            ft2 = (i + ft) % 9 if i < 90 else random.randint(0, 8)
            out.append(cmd("ctor", u(ft), u(ft2), *sector_defaults(), h(rr_any()), h(rr_any()), h(rr_any()), *settings()))
    return out


def point_cases():
    out = []
    for ft2 in range(9):
        for i in range(PER):
            pt = i % 19 if i < 190 else random.randint(0, 18)
            ft = random.randint(0, 8)
            out.append(cmd("point", u(ft), u(ft2), *sector_defaults(), u(pt), h(rr()), h(rr()), h(rr()), fp(base_pt())))
    return out


def mutate_cases():
    out = []
    for ft2 in range(9):
        for i in range(PER):
            pt = i % 19 if i < 190 else random.randint(0, 18)
            ft = random.randint(0, 8) if i >= 81 else (i // 9) % 9
            out.append(cmd("mutate", u(ft), u(ft2), u(pt), h(rr()), h(rr()), h(rr()), fp(base_pt())))
    return out


def ops_cases():
    out = []
    for ft in range(9):
        for i in range(PER):
            ops = []
            base = base_pt()
            side = random.choice([20000.0, 50000.0, 100000.0, random.uniform(10000, 150000)])
            brg = random.uniform(0, TAU)
            tri = [base, offset(base, brg, side), offset(base, brg + random.choice([1.047, 1.2, 0.9, random.uniform(0.5, 1.8)]), side * random.choice([1.0, 1.0, 0.8, 1.3])), base]
            mode = random.random()
            if mode < 0.7:
                k = random.choice([4, 4, 4, 3, 5, 2, 6, 1])
                if mode < 0.05:
                    k = random.randint(9, 34)   # Obergrenzen (10/13/30 Punkte)
                pos = tri if k == 4 else [base] + [offset(base, random.uniform(0, TAU), random.uniform(10000, 100000)) for _ in range(k - 1)]
                for j in range(k):
                    pt = 0 if j == 0 else (2 if j == k - 1 else 1)
                    p = pos[j] if j < len(pos) else tri[-1]
                    ops += [u(8), u(0), u(pt), fp(p), u(1)]
            nops = random.randint(1, 7) if ops else random.randint(3, 10)
            for _ in range(nops):
                op = random.choice([0, 0, 1, 1, 2, 3, 3, 4, 5, 5, 6, 7, 8, 8, 9, 10, 11, 12, 12, 12, 13, 13, 14, 15, 15, 16, 16, 17, 17, 18, 19, 20])
                idx = random.randint(0, 6)
                if op == 7:
                    idx = random.randint(0, 8)
                pt = random.randint(0, 18)
                if op == 6:
                    pt = random.choice([0, 1, 2, 15, 3, 0, 1, 2])
                if op == 8:
                    pt = random.randint(0, 2)
                if op == 20:
                    pt = random.choice([0, 1, 2, 15, 3, 4, 8, 10, 11, 16, 17, 18])   # Zielpunkte als Zusatzstart loesen ein assert im Original aus (UB)
                if op in (12, 13):
                    idx = random.choice([50000, 50001, 100000, 100001, 200000, 200001, random.randint(100, 3000000)])
                p = offset(base, random.uniform(0, TAU), random.choice([5000.0, 30000.0, 90000.0]))
                ops += [u(op), u(idx), u(pt), fp(p), u(random.choice([0, 1, 1]))]
            if random.random() < 0.6:
                # Fabrikwechsel mit Punkttyp-Anpassung (Mutationszweige)
                for _ in range(random.randint(0, 3)):
                    op = random.choice([13, 16, 17, 6])
                    p = offset(base, random.uniform(0, TAU), random.choice([5000.0, 30000.0, 90000.0]))
                    ops += [u(op), u(random.choice([50000, 100000, 200000]) if op == 13 else random.choice([0, 1, 2])), u(random.randint(0, 18)), fp(p), u(random.choice([0, 1, 1]))]
                for _ in range(random.randint(1, 3)):
                    ops += [u(7), u(random.randint(0, 8)), u(0), fp(base), u(0)]
                    for op in random.choice([[5], [5, 9], [5, 10], [5, 11], [10, 5], [11]]):
                        ops += [u(op), u(random.randint(0, 3)), u(0), fp(base), u(1)]
            out.append(cmd("ops", u(ft), u(len(ops) // 5), *ops))
    return out


for line in ctor_cases() + point_cases() + mutate_cases() + ops_cases():
    print(line)
