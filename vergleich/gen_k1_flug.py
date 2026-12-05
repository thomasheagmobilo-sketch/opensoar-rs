#!/usr/bin/env python3
# Erzeugt Eingaben fuer drv_k1_flug. Zeile: TYP takeoff_speed(hex) wave_en cruise_thr(hex) circ_thr(hex) nsteps Schritte
# e: 0 agl 1 gps_vario 2 energy_height 3 noise 4 flight_mode 5 wind_bearing 6 wind_norm ; f2: siehe drv_k1_flug.cpp
import random, os, sys, math
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from k1_gen_common import h, fmt_step, ALLF, BITS
import k1_turn_grenz
TG = k1_turn_grenz.tracks()
rnd = random.Random(int(os.environ.get("SEED", "47")))
N = int(sys.argv[1]) if len(sys.argv) > 1 else 2000
SC = ["gerade", "kreis_l", "kreis_r", "einaus", "steigen", "sinken", "welle", "boden", "start_landung", "wechsel2s",
      "zeitsprung", "dt0", "luecke", "teilgueltig", "kurs359", "v0", "teleport", "kurz", "thermik", "viele",
      "welle_gerade", "welle_hinher", "turn_grenz", "hoehe"]
WV = ("welle", "welle_gerade", "welle_hinher")

def sim(r, sc):
    t = r.choice([0.0, 3600.0, 43200.0, r.uniform(0, 80000)])
    clock = t + r.choice([0.0, 0.0, 5.0, 1000.0])
    lat = r.uniform(-60, 70); lon = r.uniform(-170, 170)
    alt = r.uniform(0, 4000)
    hd = r.uniform(0, 360)
    tas = r.choice([r.uniform(20, 45), r.uniform(0.0, 15), r.uniform(25, 35)])
    wb = r.uniform(0, 360); wv = r.choice([r.uniform(0, 12), r.uniform(0, 25), 0.0])
    if sc == "kurs359": hd = r.choice([358.0, 359.5, 0.5, 1.0])
    if sc in WV: wv = r.uniform(8, 20); tas = r.uniform(25, 35)
    per = r.uniform(70.0, 130.0) if sc in WV else r.uniform(30.0, 90.0); bias = r.uniform(0.3, 1.2); flip = r.randint(120, 220)
    rate = r.uniform(10, 24)
    dirn = -1 if sc == "kreis_l" else (1 if sc == "kreis_r" else 0)
    vz = r.uniform(-3, 4)
    if sc == "steigen": vz = r.uniform(1, 5)
    if sc == "sinken": vz = r.uniform(-6, -0.5)
    if sc == "thermik": vz = 0.0
    n_steps = r.choice([r.randint(60, 140), r.randint(150, 400), r.randint(3, 60), r.randint(1, 2)])
    if sc in ("viele", "welle", "thermik", "start_landung", "welle_gerade", "welle_hinher"): n_steps = r.randint(300, 500)
    if sc == "kurz": n_steps = r.randint(1, 12)
    if sc == "turn_grenz": n_steps = len(TG); t = float(int(t)); clock = float(int(clock)); tas = 30.0
    steps = []
    wave_on = 1 if (sc in WV or r.random() < 0.7) else 0
    base_alt = alt
    for n in range(n_steps):
        dt = 1.0
        if sc == "dt0" and r.random() < 0.5: dt = 0.0
        if sc == "luecke" and r.random() < 0.08: dt = r.choice([60.0, 3600.0, 31.0, 29.0, 300.0, 61.0])
        if sc == "zeitsprung" and r.random() < 0.08: dt = r.choice([-1.0, -30.0, -3600.0, -0.5, -400.0])
        if sc == "kurz": dt = r.choice([1.0, 2.0])
        if r.random() < 0.02 and sc != "turn_grenz": dt = r.choice([0.0, 2.0, 5.0, 0.2, 2.5])
        if sc == "einaus":
            if n % 70 == 10: dirn = r.choice([-1, 1])
            if n % 70 == 50: dirn = 0
        elif sc == "wechsel2s":
            dirn = (1 if (n // 4) % 2 else -1) if (n // 2) % 2 == 1 else 0
        elif sc == "thermik":
            ph = n % 90
            dirn = (1 if (n // 90) % 2 else -1) if 20 <= ph < 70 else 0
        elif sc in ("gerade", "boden", "v0", "start_landung") or sc in WV:
            dirn = 0
        elif sc not in ("kreis_l", "kreis_r"):
            if r.random() < 0.03: dirn = r.choice([-1, 0, 1])
        circ = dirn != 0
        trate = dirn * rate * (1 if dt > 0 else 0)
        if dt != 0: hd = (hd + trate * dt) % 360.0
        if not circ: hd = (hd + r.uniform(-1, 1)) % 360.0
        if sc == "welle": hd = (wb + 180.0 + r.uniform(-4, 4)) % 360.0  # gegen den Wind
        if sc in ("welle_gerade", "welle_hinher"):
            back = 180.0 if (sc == "welle_hinher" and (n // flip) % 2 == 1) else 0.0
            hd = (wb + 180.0 + back + r.uniform(-1.5, 1.5)) % 360.0
        if sc == "kurs359": hd = r.choice([359.0, 1.0, 0.0, 359.5, 0.5, 359.99])
        tas_n = max(0.0, tas + r.uniform(-0.6, 0.6))
        if sc == "v0": tas_n = r.choice([0.0, 0.5, 0.0])
        if r.random() < 0.01: tas_n = r.choice([0.0, 0.9999, 1.0, 1.0001, 3.0])
        hr = math.radians(hd); wr = math.radians(wb + 180.0)
        gx = tas_n * math.sin(hr) + wv * math.sin(wr); gy = tas_n * math.cos(hr) + wv * math.cos(wr)
        gs = math.hypot(gx, gy)
        track = math.degrees(math.atan2(gx, gy)) % 360.0
        if sc == "boden": gs = r.choice([0.0, 0.0, 2.0, 0.5])
        if sc == "turn_grenz": gs = 30.0; track = TG[n]
        if sc == "start_landung":
            k = n % 120
            if k < 15: gs = 0.0
            elif k < 40: gs = (k - 15) * 1.4            # Rollen/Start
            elif k < 90: pass
            elif k < 110: gs = max(0.0, gs - (k - 90) * 1.5)  # Landung
            else: gs = 0.0
        if sc == "v0": gs = r.choice([0.0, 0.0, 0.001, 5.0])
        if sc == "teleport" and r.random() < 0.05:
            lat = r.uniform(-60, 70); lon = r.uniform(-170, 170)
        t = max(0.0, t + dt); clock = max(0.0, clock + dt)
        lat = max(-89.9, min(89.9, lat + gs * dt * math.cos(math.radians(track)) / 111320.0))
        lon += gs * dt * math.sin(math.radians(track)) / (111320.0 * max(0.05, math.cos(math.radians(lat))))
        if lon > 180: lon -= 360
        if lon < -180: lon += 360
        # Steigen/Sinken
        if sc == "welle":
            vz_n = 2.5 * math.sin(n / 40.0) + r.uniform(-0.2, 0.2)
        elif sc in ("welle_gerade", "welle_hinher"):
            vz_n = bias + 2.5 * math.sin(2 * math.pi * n / per) + r.uniform(-0.2, 0.2)
        elif sc == "thermik":
            vz_n = (2.0 + r.uniform(-0.4, 0.4)) if circ else (-1.0 + r.uniform(-0.3, 0.3))
        elif sc in ("steigen", "sinken", "gerade"):
            vz = vz + r.uniform(-0.3, 0.3); vz_n = vz
        elif sc == "start_landung":
            k = n % 120
            vz_n = 1.5 if 25 <= k < 60 else (-2.0 if 90 <= k < 110 else 0.0)
        else:
            vz_n = vz + r.uniform(-0.5, 0.5)
        alt = max(-400.0, alt + vz_n * dt)
        if sc == "boden": alt = 300.0 + r.uniform(-0.5, 0.5)
        netto = vz_n + r.uniform(-0.3, 0.3) + (0.8 if sc == "welle" else 0.0) * math.sin(n / 40.0)
        if sc in ("welle_gerade", "welle_hinher"): netto = vz_n + r.uniform(-0.1, 0.1)
        c = [t, clock, lat, lon, alt + r.uniform(-1, 1), alt, vz_n + r.uniform(-.2, .2), netto, vz_n,
             gs, track, tas_n, tas_n * 0.9, hd, 0.0, 900.0, 280.0, 0.5, alt]
        c[14] = dirn * r.uniform(20, 45) if circ else r.uniform(-8, 8)
        f = ALLF
        if sc == "teilgueltig" or r.random() < 0.03:
            for _ in range(r.randint(1, 3)): f &= ~(1 << r.randrange(BITS))
        if sc == "teilgueltig" and r.random() < 0.1: f = r.randrange(1 << BITS)
        if r.random() < 0.01: f = 0
        f = (f | (1 << 17)) if r.random() < 0.93 else (f & ~(1 << 17))
        f &= ~(1 << 16) if (sc == "boden" or r.random() < 0.03) else ~0
        if sc == "turn_grenz": f = ALLF | (1 << 17)
        agl = r.choice([alt - 300.0, r.uniform(-5, 2000), 0.0, 5.0, 40.0])
        mode = 0
        if r.random() < 0.3: mode = r.choice([1, 2])
        e = [agl, vz_n + r.uniform(-.3, .3), r.uniform(-50, 200) if r.random() < 0.9 else 0.0,
             r.choice([0.0, 0.0, 2.0, 30.0, 100.0, 1000.0]), float(mode), r.uniform(0, 360), r.uniform(0, 20), 0.0]
        f2 = 0
        f2 |= 1 if r.random() < 0.85 else 0
        f2 |= 2 if r.random() < 0.15 else 0
        f2 |= 4 if r.random() < 0.03 else 0
        f2 |= 8 if r.random() < 0.15 else 0
        f2 |= 16 if r.random() < 0.006 else 0
        f2 |= 32 if r.random() < 0.01 else 0
        if sc in WV: e[5] = wb; e[6] = wv
        steps.append(fmt_step(c, f, e, f2))
    return steps, wave_on

def sim_hoehe(r):
    """Start vom Boden ohne Fahrtmesser (airspeed ungueltig) und ohne AGL; Hoehengewinn dh ueber der Starthoehe
    treibt den Takeoff-Schwellwert (dh>1000: /4, >500: /2, >250: *2/3). Geschwindigkeit pendelt um die Schwellen."""
    tos = r.choice([10.0, 15.0, 20.0, 25.0, 35.0, 12.5])
    t = float(r.randint(1000, 50000)); clock = t
    lat = r.uniform(-60, 70); lon = r.uniform(-170, 170)
    A = r.choice([0.0, 300.0, 1200.0, r.uniform(0, 2000)])
    dh = r.choice([200.0, 260.0, 400.0, 520.0, 700.0, 1010.0, 1500.0, 2500.0])
    steps = []
    n_ground = r.randint(40, 90); n_hold = r.randint(80, 200); n_end = r.randint(60, 120)
    alt = A; gs = 0.0; fac = 1.0
    for n in range(n_ground + 40 + n_hold + n_end):
        dt = 1.0
        if r.random() < 0.02: dt = r.choice([0.0, 2.0, 5.0])
        if n < n_ground: gs = 0.0
        elif n < n_ground + 40:
            gs = tos * 1.6 * (n - n_ground) / 40.0; alt = A + (dh) * (n - n_ground) / 40.0
        elif n < n_ground + 40 + n_hold:
            if n % 15 == 0: fac = r.choice([0.15, 0.2, 0.3, 0.45, 0.55, 0.65, 0.8, 1.2])
            gs = tos * fac if n % 15 else gs
            if n % 15 == 0: gs = tos * fac
            alt = A + dh + r.uniform(-3, 3)
        else:
            gs = 0.0; alt = max(A, alt - 1.0)
        t += dt; clock += dt
        track = 90.0
        lon += gs * dt / (111320.0 * max(0.05, math.cos(math.radians(lat))))
        c = [t, clock, lat, lon, alt, alt, 0.0, 0.0, 0.0, gs, track, 0.0, 0.0, 90.0, 0.0, 900.0, 280.0, 0.5, alt]
        f = ALLF & ~(1 << 6) & ~(1 << 17)
        e = [0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]
        steps.append(fmt_step(c, f, e, 0))
    return steps, tos

def extra_tbase(r):
    cases = []
    for _ in range(r.randint(30, 60)):
        seed = r.randrange(1 << 32); has = 0 if r.random() < 0.15 else 1
        lat = r.uniform(-60, 70); lon = r.uniform(-170, 170)
        alt = r.choice([0.0, -5.0, 50.0, 100.0, r.uniform(100, 4000), r.uniform(1000, 3000), 4000.0])
        avg = r.choice([0.0, -1.0, 0.3, 0.5, 1.0, r.uniform(0.2, 5), 3.0])
        wb = r.uniform(0, 360); wn = r.choice([0.0, r.uniform(0, 20), r.uniform(0, 40), 5.0])
        cases.append("%d %d %s %s %s %s %s %s" % (seed, has, h(lat), h(lon), h(alt), h(avg), h(wb), h(wn)))
    return "tbase %d %s" % (len(cases), " ".join(cases))

def extra_fstate(r):
    tos = r.choice([5.0, 10.0, 15.0, 0.0, 25.0])
    t = float(r.randint(0, 80000)); lat = r.uniform(-60, 70); lon = r.uniform(-170, 170); alt = r.uniform(0, 3000)
    ops = []
    mode = r.choice(["fliegen", "wechsel", "zufall"])
    for n in range(r.randint(100, 260)):
        dt = r.choice([1.0, 1.0, 1.0, 0.5, 2.0, 0.0, 20.0, 100.0]) if mode != "fliegen" else 1.0
        t += max(dt, 0.0)
        if mode == "fliegen": gs = (tos * 2.0 if n < 90 else 0.0) + (r.uniform(0, 1) if n < 90 else 0.0)
        elif mode == "wechsel": gs = tos * 2.0 if (n // 40) % 2 == 0 else 0.0
        else: gs = r.choice([0.0, 0.0, tos * 0.5, tos, tos + 0.001, tos * 3.0, 40.0])
        lon += gs * 1e-5
        ops.append("S %s %s %s %s %s %s" % (h(t), h(lat), h(lon), h(alt), h(gs), h(dt)))
        u = r.random()
        if u < 0.12: ops.append("F %s" % h(t + r.choice([0.0, 1.0, 5.0, 100.0])))
        elif u < 0.125: ops.append("X")
    ops.append("F %s" % h(t + 10.0))
    return "fstate %s %d %s" % (h(tos), len(ops), " ".join(ops))


for i in range(N):
    if i % 10 == 9:
        print(extra_tbase(rnd) if (i // 10) % 2 == 0 else extra_fstate(rnd)); continue
    sc = SC[i % len(SC)]
    if sc == "hoehe":
        st, tos = sim_hoehe(rnd)
        print(" ".join([sc, h(tos), "0", h(15.0), h(10.0), str(len(st))] + st)); continue
    st, wave_on = sim(rnd, sc)
    tos = rnd.choice([10.0, 15.0, 5.0, 20.0, 0.0, 25.0, 35.0, 12.5])
    if sc in WV: tos = rnd.choice([5.0, 10.0, 15.0])
    cth = rnd.choice([15.0, 15.0, 0.0, 5.0, 30.0]); rth = rnd.choice([10.0, 10.0, 0.0, 3.0, 20.0])
    print(" ".join([sc, h(tos), str(wave_on), h(cth), h(rth), str(len(st))] + st))
