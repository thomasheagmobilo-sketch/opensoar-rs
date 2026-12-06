#!/usr/bin/env python3
# Erzeugt Eingaben fuer drv_k1_wind. Zeile: TYP circ zig ext polar_kind bugs ballast nsteps Schritte
# Eigene Physik: Boden-Vektor = Eigen-Vektor (TAS, Kurs) + Wind; Kreisen mit 10-24 Grad/s. e/f2 siehe drv_k1_wind.cpp
import random, os, sys, math
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from k1_gen_common import h, fmt_step, ALLF, BITS
rnd = random.Random(int(os.environ.get("SEED", "43")))
N = int(sys.argv[1]) if len(sys.argv) > 1 else 2000
SC = ["gerade", "kreis_l", "kreis_r", "einaus", "wechsel2s", "zeitsprung", "dt0", "luecke", "teilgueltig",
      "kurs359", "v0", "teleport", "kurz", "viele", "boden", "stark", "lang", "klemm"]

def sim(r, sc):
    t = r.choice([0.0, 3600.0, 43200.0, r.uniform(0, 80000)])
    clock = t + r.choice([0.0, 0.0, 5.0, 1000.0])
    lat = r.uniform(-60, 70); lon = r.uniform(-170, 170)
    alt = r.uniform(0, 4000)
    hd = r.uniform(0, 360)
    tas = r.choice([r.uniform(20, 45), r.uniform(0.0, 15), r.uniform(25, 35)])
    wb = r.uniform(0, 360); wv = r.choice([r.uniform(0, 12), r.uniform(0, 25), 0.0])
    if sc == "stark": wv = r.uniform(25, 45)
    if sc == "kurs359": hd = r.choice([358.0, 359.5, 0.5, 1.0])
    rate = r.uniform(10, 24)
    dirn = -1 if sc == "kreis_l" else (1 if sc == "kreis_r" else 0)
    flying = sc != "boden"
    n = 0
    n_steps = r.choice([r.randint(60, 140), r.randint(150, 400), r.randint(3, 60), r.randint(1, 2)]) if sc not in ("viele", "lang") else r.randint(300, 400)
    if sc == "lang": n_steps = r.randint(2600, 3200)
    steps = []
    kfac = r.choice([3.0, 0.2, 2.0, 0.4, 5.0])
    if sc == "klemm":   # k1c: Klemmfaelle des EKF-Faktors (untere Klemme 0.5: TAS-Faktor 0.45; obere 1.5: 3.0/5.0); Kreisflug 15/19 Grad/s, Wind 8 m/s, TAS 30
        kfac = r.choice([0.45, 0.45, 0.45, 0.4, 0.3, 0.55, 3.0, 5.0, 2.0])
        dirn = r.choice([-1, 1]); rate = r.choice([15.0, 19.0, 15.0]); wv = r.choice([8.0, 8.0, 12.0]); tas = 30.0
        n_steps = r.randint(500, 900)
        ruhig = r.random() < 0.7   # ungestoert: kein Sprung in Zeit/Flags/g-Last, sonst sperrt das Blackout den EKF (WindEKFGlue::Update)
    circ = dirn != 0
    for n in range(n_steps):
        dt = 1.0
        if sc == "dt0" and r.random() < 0.5: dt = 0.0
        if sc == "luecke" and r.random() < 0.08: dt = r.choice([60.0, 3600.0, 31.0, 29.0, 300.0])
        if sc == "zeitsprung" and r.random() < 0.08: dt = r.choice([-1.0, -30.0, -3600.0, -0.5, -400.0])
        if sc == "kurz": dt = r.choice([1.0, 2.0])
        if r.random() < 0.02 and not (sc == "klemm" and ruhig): dt = r.choice([0.0, 2.0, 5.0, 0.2, 2.5])
        if sc == "einaus":
            if n % 70 == 10: dirn = r.choice([-1, 1])
            if n % 70 == 50: dirn = 0
        elif sc == "wechsel2s":
            dirn = (1 if (n // 4) % 2 else -1) if (n // 2) % 2 == 1 else 0
        elif sc == "klemm":
            pass   # Kreisrichtung bleibt konstant
        elif sc in ("gerade", "boden", "v0"):
            dirn = 0
        elif sc not in ("kreis_l", "kreis_r"):
            if r.random() < 0.03: dirn = r.choice([-1, 0, 1])
        circ = dirn != 0
        trate = dirn * rate * (1 if dt > 0 else 0)
        hd = (hd + trate * dt) % 360.0 if dt != 0 else hd
        if not circ: hd = (hd + r.uniform(-1, 1)) % 360.0
        if sc == "kurs359": hd = r.choice([359.0, 1.0, 0.0, 359.5, 0.5, 359.99])
        tas_n = max(0.0, tas + r.uniform(-0.6, 0.6)) if sc != "v0" else r.choice([0.0, 0.5, 0.0])
        if r.random() < 0.01 and not (sc == "klemm" and ruhig): tas_n = r.choice([0.0, 0.9999, 1.0, 1.0001, 3.0])
        hr = math.radians(hd); wr = math.radians(wb + 180.0)
        gx = tas_n * math.sin(hr) + wv * math.sin(wr); gy = tas_n * math.cos(hr) + wv * math.cos(wr)
        gs = math.hypot(gx, gy)
        track = math.degrees(math.atan2(gx, gy)) % 360.0
        if sc == "boden": gs = r.choice([0.0, 0.0, 2.0])
        if sc == "teleport" and r.random() < 0.05:
            lat = r.uniform(-60, 70); lon = r.uniform(-170, 170)
        t = max(0.0, t + dt); clock = max(0.0, clock + dt)
        lat = max(-89.9, min(89.9, lat + gs * dt * math.cos(math.radians(track)) / 111320.0))
        lon += gs * dt * math.sin(math.radians(track)) / (111320.0 * max(0.05, math.cos(math.radians(lat))))
        alt = max(-400.0, alt + r.uniform(-3, 4) * dt)
        c = [t, clock, lat, lon, alt, alt, 0.0, 0.0, 0.0, gs, track, tas_n * (kfac if sc == "klemm" else 1.0), tas_n * 0.9, hd, 0.0, 900.0, 280.0, 0.5, alt]
        f = ALLF
        if sc == "teilgueltig" or (r.random() < 0.03 and not (sc == "klemm" and ruhig)):
            for _ in range(r.randint(1, 3)): f &= ~(1 << r.randrange(BITS))
        if r.random() < 0.01 and not (sc == "klemm" and ruhig): f = 0
        # Bit 17 airspeed_real; ueberwiegend gesetzt, Bit 5 track, 4 gs, 6 airspeed
        f = (f | (1 << 17)) if (r.random() < 0.93 or (sc == "klemm" and ruhig)) else (f & ~(1 << 17))
        trn = trate if circ else r.choice([0.0, 0.5, -0.5, 3.0])
        if r.random() < 0.03 and not (sc == "klemm" and ruhig): trn = r.choice([21.0, -21.0, 20.0, 19.999, 30.0])
        g = r.choice([1.0, 1.0, 1.1, 1.29, 1.31, 0.69, 0.71, 1.0 + 0.3])
        if sc == "klemm" and ruhig: g = 1.0
        e = [trn, g, r.uniform(0, 360), r.uniform(0, 15), r.uniform(0, 360), r.uniform(0, 15), 0.0, 0.0]
        f2 = 0
        fl = flying if sc != "boden" else (r.random() < 0.3)
        f2 |= 1 if fl else 0
        f2 |= 4 if circ else 0
        f2 |= 8 if (r.random() < 0.15 and not (sc == "klemm" and ruhig)) else 0
        f2 |= 16 if (r.random() < 0.7 or (sc == "klemm" and ruhig)) else 0
        f2 |= 32 if r.random() < 0.15 else 0
        f2 |= 64 if (r.random() < (0.5 if n > n_steps // 2 else 0.05)) else 0
        f2 |= 128 if r.random() < 0.008 else 0
        steps.append(fmt_step(c, f, e, f2))
    return steps

def liste(r):
    """WindMeasurementList direkt: 200..420 Messwerte (Ueberlauf bei 200), Gleichstaende, Qualitaet 0..6, Hoehen.
    Zeiten nie rueckwaerts (Score-Summe bliebe sonst negativ = UB bei Umwandlung nach unsigned)."""
    mode = r.choice(["gleich", "gemischt", "q6", "dicht", "weit"])
    n = r.randint(210, 420)
    t = float(r.choice([0, 1000, 43200, r.randint(0, 80000)]))
    ops = []
    nadd = 0
    for _ in range(n):
        if mode == "gleich": t += r.choice([0.0, 600.0, 600.0, 1200.0, 300.0, 0.0])
        elif mode == "dicht": t += r.choice([0.0, 0.5, 1.0, 2.0])
        elif mode == "weit": t += r.choice([0.0, 60.0, 600.0, 3000.0, 7200.0])
        else: t += r.choice([0.0, 1.0, 10.0, 60.0, 600.0, 0.25])
        q = r.randint(0, 6)
        if mode == "q6": q = r.choice([6, 6, 5, 6, 0, 3])
        if mode == "gleich": q = r.choice([0, 1, 2, 3, 4, 5, 6, 6])
        alt = r.choice([500.0, 1000.0, 1500.0, r.uniform(0, 3000), 1500.5])
        vb = r.uniform(0, 360); vn = r.choice([r.uniform(0, 30), 0.0, 5.0])
        ops.append("A %s %s %s %s %d" % (h(t), h(vb), h(vn), h(alt), q)); nadd += 1
        u = r.random()
        if u < 0.15:
            ops.append("L %s" % h(t + r.choice([0.0, 1.0, 600.0, 30000.0])))   # nach R wird sofort wieder gefuellt (L auf leerer Liste ist im Original UB)
        elif u < 0.30:
            ops.append("G %s %s" % (h(t + r.choice([0.0, 5.0, 100.0, 3000.0, 3599.0, 3601.0, 9000.0, -50.0])),
                                    h(r.choice([500.0, 1000.0, 1500.0, 2400.0, 3000.0, 1499.0]))))
        elif u < 0.305:
            ops.append("R"); t += 1.0
            ops.append("A %s %s %s %s %d" % (h(t), h(r.uniform(0, 360)), h(r.uniform(0, 30)), h(1500.0), r.randint(0, 6)))
    ops.append("L %s" % h(t)); ops.append("G %s %s" % (h(t), h(1500.0)))
    return "liste %d %s" % (len(ops), " ".join(ops))

# k1c: feste Grenzfaelle getWind (Widerleger): altdiff genau 1 (q6 juengster) bzw. timediff genau 1
INF = float("inf")
GRENZ = [
 [("A",1000.0,90.0,10.0,1500.0,3),("A",1100.0,180.0,8.0,500.0,6),("G",1200.0,1500.0)],
 [("A",1000.0,90.0,10.0,1500.0,6),("A",1100.0,180.0,8.0,2500.0,6),("G",1200.0,1500.0)],
 [("A",1000.0,90.0,10.0,1500.0,3),("A",1000.0,180.0,8.0,1500.0,6),("G",4600.0,1500.0),("G",4599.0,1500.0)],
 [("A",1000.0,90.0,10.0,1500.0,6),("A",1100.0,180.0,8.0,1500.0,3),("A",1200.0,0.0,8.0,2500.0,2),("G",1300.0,1500.0)],
 # k1d (Widerleger M1): timediff genau 1 (4600 - 1000 = 3600) mit unendlichem Windbetrag: Messung muss uebersprungen werden, sonst inf*0 = NaN
 [("A",1000.0,90.0,INF,1500.0,3),("A",4500.0,180.0,8.0,1500.0,3),("G",4600.0,1500.0)],
 [("A",1000.0,90.0,INF,1500.0,6),("A",4500.0,180.0,8.0,1500.0,3),("G",4600.0,1500.0)],
 [("A",4500.0,180.0,8.0,1500.0,3),("A",1000.0,45.0,INF,1500.0,2),("G",4600.0,1500.0)],
 [("A",1000.0,90.0,10.0,1500.0,3),("A",4500.0,180.0,8.0,1500.0,3),("G",4600.0,1500.0)],
]
def ekf600(r, case):
    """k1d (Widerleger X2): ungestoerter Geradeausflug ohne Reset, EKF-Zaehler laeuft bis 599 / 600 / 601 bzw. darueber
    (Qualitaet 4 ab Zaehler 600; je ungestoertem Schritt zaehlt der EKF um 1)."""
    n_steps = [599, 600, 601, 640, 700, 1250][case % 6]
    t = r.choice([0.0, 3600.0, 43200.0]); clock = t + 5.0
    lat = r.uniform(-50, 60); lon = r.uniform(-100, 100); alt = r.uniform(500, 3000)
    hd = r.uniform(0, 360); tas = r.uniform(25, 40); wb = r.uniform(0, 360); wv = r.uniform(0, 20)
    steps = []
    for n in range(n_steps):
        hd = (hd + r.uniform(-1, 1)) % 360.0
        if case % 3 == 1 and n % 200 == 199: hd = (hd + 90.0) % 360.0   # Kurswechsel ohne Kreisflug-Merker
        tas_n = tas + r.uniform(-0.6, 0.6)
        hr = math.radians(hd); wr = math.radians(wb + 180.0)
        gx = tas_n * math.sin(hr) + wv * math.sin(wr); gy = tas_n * math.cos(hr) + wv * math.cos(wr)
        gs = math.hypot(gx, gy); track = math.degrees(math.atan2(gx, gy)) % 360.0
        t += 1.0; clock += 1.0
        lat = max(-89.9, min(89.9, lat + gs * math.cos(math.radians(track)) / 111320.0))
        lon += gs * math.sin(math.radians(track)) / (111320.0 * max(0.05, math.cos(math.radians(lat))))
        alt = max(-400.0, alt + r.uniform(-3, 4))
        c = [t, clock, lat, lon, alt, alt, 0.0, 0.0, 0.0, gs, track, tas_n, tas_n * 0.9, hd, 0.0, 900.0, 280.0, 0.5, alt]
        e = [r.choice([0.0, 0.5, -0.5, 3.0]), 1.0, r.uniform(0, 360), r.uniform(0, 15), r.uniform(0, 360), r.uniform(0, 15), 0.0, 0.0]
        f2 = 1 | 16 | (64 if (case % 4 == 3 and n > n_steps // 2) else 0)
        steps.append(fmt_step(c, ALLF | (1 << 17), e, f2))
    return "ekf600 %d 1 %d %d %s %s %d %s" % (case % 2, (case // 2) % 2, case % 3, h(0.9), h(0.0), n_steps, " ".join(steps))

def alt100(r, case):
    """k1d (Widerleger X4): WindStore::SlotAltitude, Hoehendifferenz zur letzten Neuberechnung genau 100 (exakte Werte).
    zig_zag aus, damit der Store nicht uebersprungen wird; Kreiswind in jedem zweiten Fall an (ohne Kreisflug)."""
    n_steps = r.randint(30, 60)
    t = r.choice([0.0, 3600.0, 43200.0]); clock = t + 5.0
    lat = r.uniform(-50, 60); lon = r.uniform(-100, 100); alt = float(r.randint(2, 12) * 250)
    hd = r.uniform(0, 360); gs = r.uniform(20, 40)
    steps = []
    for n in range(n_steps):
        t += 1.0; clock += 1.0
        lat += gs * math.cos(math.radians(hd)) / 111320.0
        if n > 0: alt += r.choice([0.0, 0.0, 50.0, 100.0, 100.0, -100.0, -50.0, 25.0, 200.0, 99.5, 100.5, -99.5])
        c = [t, clock, lat, lon, alt, alt, 0.0, 0.0, 0.0, gs, hd, gs, gs * 0.9, hd, 0.0, 900.0, 280.0, 0.5, alt]
        e = [0.0, 1.0, r.uniform(0, 360), r.uniform(0, 15), r.uniform(0, 360), r.uniform(0, 15), 0.0, 0.0]
        steps.append(fmt_step(c, ALLF | (1 << 17), e, 1 | 16))
    return "alt100 %d 0 %d %d %s %s %d %s" % (case % 2, (case // 2) % 2, case % 3, h(0.9), h(0.0), n_steps, " ".join(steps))

def liste_fest(c):
    ops = []
    for o in c:
        if o[0] == "A": ops.append("A %s %s %s %s %d" % (h(o[1]), h(o[2]), h(o[3]), h(o[4]), o[5]))
        else: ops.append("G %s %s" % (h(o[1]), h(o[2])))
    return "liste %d %s" % (len(ops), " ".join(ops))

# k1d: Sonderfaelle mit eigenem Zufallsstrom (der Hauptstrom bleibt unveraendert); sie ersetzen je 160 Zeilen eine
# gewoehnliche Zeile (nie Listen-, klemm- oder lang-Zeilen): ekf600 ab Zeile 5, alt100 ab Zeile 85
rnd2 = random.Random(int(os.environ.get("SEED", "43")) + 600001)
offen = []; n_ekf = 0; n_alt = 0
for i in range(N):
    sc = SC[i % len(SC)]
    if i % 160 == 5: offen.append("ekf600")
    if i % 160 == 85: offen.append("alt100")
    if i % 8 == 7:
        if i // 8 < len(GRENZ):
            if i // 8 >= 4: liste(rnd)   # k1d: Zufallszeile verwerfen, damit der Hauptstrom gegenueber k1c unveraendert bleibt
            print(liste_fest(GRENZ[i // 8])); continue
        print(liste(rnd)); continue
    if sc == "lang" and (i // len(SC)) % 10 != 0:
        sc = "gerade"
    st = sim(rnd, sc)
    pk = rnd.choice([1, 1, 1, 0])
    circ = rnd.choice([1, 1, 1, 0]); zig = rnd.choice([1, 1, 1, 0]); ext = rnd.choice([1, 1, 0])
    if sc == "klemm" and rnd.random() < 0.85: circ, zig, ext, pk = 1, 1, 0, 1   # Klemmfaelle: Kreis- und EKF-Wind an
    bugs = rnd.choice([1.0, 0.9, 0.7]); ballast = rnd.choice([0.0, 0.3, 1.0])
    if offen and sc not in ("klemm", "lang"):
        if offen.pop(0) == "ekf600": print(ekf600(rnd2, n_ekf)); n_ekf += 1
        else: print(alt100(rnd2, n_alt)); n_alt += 1
        continue
    print(" ".join([sc, str(circ), str(zig), str(ext), str(pk), h(bugs), h(ballast), str(len(st))] + st))
