# Gemeinsamer Simulator der k1-Generatoren: erzeugt Schrittfolgen (siehe k1_common.hpp fuer das Zeilenformat).
import random, struct, math

def h(x):
    if x != x:
        return "nan"
    return '%016x' % struct.unpack('>Q', struct.pack('>d', x))[0]

# Szenarien
SCEN = ["gerade", "kreis_l", "kreis_r", "einaus", "steigen", "sinken", "welle", "boden", "wechsel2s",
        "zeitsprung", "dt0", "luecke", "teilgueltig", "kurs359", "v0", "teleport", "kurz"]

BITS = 19
ALLF = (1 << BITS) - 1

class Sim:
    def __init__(self, rnd, scen):
        self.r = rnd
        self.scen = scen
        self.t = rnd.choice([0.0, 3600.0, 43200.0, 86399.0 - 400, rnd.uniform(0, 80000)])
        self.clock = self.t + rnd.choice([0.0, 0.0, 5.0, 1000.0])
        self.lat = rnd.uniform(-60, 70)
        self.lon = rnd.uniform(-170, 170)
        self.alt = rnd.uniform(0, 4000)
        self.track = rnd.uniform(0, 360)
        self.gs = rnd.choice([0.0, rnd.uniform(15, 50), rnd.uniform(20, 40)])
        self.vz = rnd.uniform(-3, 4)
        self.wind_b = rnd.uniform(0, 360)
        self.wind_v = rnd.uniform(0, 15)
        self.circ_dir = 0
        if scen == "kreis_l": self.circ_dir = -1
        if scen == "kreis_r": self.circ_dir = 1
        if scen == "kurs359": self.track = rnd.choice([358.0, 359.0, 359.9, 0.5, 1.0])
        if scen == "v0": self.gs = 0.0
        if scen == "steigen": self.vz = rnd.uniform(1, 5)
        if scen == "sinken": self.vz = rnd.uniform(-6, -0.5)
        self.n = 0
        self.press0 = rnd.uniform(900, 1030)
        self.temp0 = rnd.uniform(255, 310)
        self.hum = rnd.uniform(0.1, 0.95)
        self.flying = scen != "boden"
        self.circling = self.circ_dir != 0
        self.last_circling = self.circling
        self.bank = 0.0

    def step(self):
        r = self.r
        sc = self.scen
        n = self.n
        self.n += 1
        dt = 1.0
        if sc == "dt0" and r.random() < 0.5: dt = 0.0
        if sc == "luecke" and r.random() < 0.15: dt = r.choice([60.0, 3600.0, 61.0, 7200.0])
        if sc == "zeitsprung" and r.random() < 0.15: dt = r.choice([-1.0, -30.0, -3600.0, -0.5])
        if sc == "kurz": dt = r.choice([1.0, 2.0])
        if r.random() < 0.02: dt = r.choice([0.0, 2.0, 5.0, 0.2])
        self.last_circling = self.circling
        if sc in ("kreis_l", "kreis_r"):
            self.circling = True
        elif sc == "einaus":
            if n % 40 == 10: self.circ_dir = r.choice([-1, 1])
            if n % 40 == 30: self.circ_dir = 0
            self.circling = self.circ_dir != 0
        elif sc == "wechsel2s":
            self.circling = (n // 2) % 2 == 1
            self.circ_dir = (1 if (n // 4) % 2 else -1) if self.circling else 0
        elif sc == "welle":
            self.circling = False
        else:
            self.circling = r.random() < 0.1 if sc not in ("gerade", "boden", "v0") else False
            self.circ_dir = r.choice([-1, 1]) if self.circling else 0
        if sc == "boden":
            self.flying = r.random() < 0.1 if n < 5 else (n > 15)
        # Bewegung
        if self.circling:
            self.track = (self.track + self.circ_dir * r.uniform(2, 6) * (1 if dt > 0 else 0)) % 360.0
            self.bank = self.circ_dir * r.uniform(20, 45)
        else:
            self.track = (self.track + r.uniform(-1, 1)) % 360.0
            self.bank = r.uniform(-8, 8)
        if sc == "kurs359": self.track = r.choice([359.0, 1.0, 0.0, 359.5, 0.5, 359.99])
        if sc == "welle": self.vz = 1.5 * math.sin(n / 10.0)
        if sc in ("steigen", "sinken", "gerade"): self.vz += r.uniform(-0.3, 0.3)
        if sc == "v0": self.gs = r.choice([0.0, 0.0, 0.001, 5.0])
        elif sc == "boden": self.gs = r.choice([0.0, 0.0, 2.0, 25.0 if n > 10 else 0.0])
        else: self.gs = max(0.0, self.gs + r.uniform(-1.5, 1.5))
        self.t = max(0.0, self.t + dt)
        self.clock = max(0.0, self.clock + dt)
        # Wind: Bodengeschwindigkeit = TAS-Vektor + Wind (vereinfacht) -> Position
        d = self.gs * dt
        br = math.radians(self.track)
        self.lat += d * math.cos(br) / 111320.0
        self.lon += d * math.sin(br) / (111320.0 * max(0.05, math.cos(math.radians(self.lat))))
        if sc == "teleport" and r.random() < 0.15:
            self.lat = r.uniform(-60, 70); self.lon = r.uniform(-170, 170)
        self.lat = max(-89.9, min(89.9, self.lat))
        if self.lon > 180: self.lon -= 360
        if self.lon < -180: self.lon += 360
        self.alt += self.vz * dt
        if sc == "boden": self.alt = 300.0 + r.uniform(-0.5, 0.5)
        self.alt = max(-400.0, self.alt)
        tas = self.gs + r.uniform(-3, 3)
        c = [self.t, self.clock, self.lat, self.lon, self.alt + r.uniform(-2, 2), self.alt + r.uniform(-1, 1),
             self.vz + r.uniform(-.2, .2), self.vz + r.uniform(-1, 1), self.vz + r.uniform(-.2, .2),
             self.gs, self.track, max(0.0, tas), max(0.0, tas * .9), (self.track + r.uniform(-20, 20)) % 360.0,
             self.bank, self.press0 * math.exp(-self.alt / 8400.0), self.temp0 - 0.0065 * self.alt + r.uniform(-1, 1),
             min(1.0, max(0.0, self.hum + r.uniform(-.05, .05))), self.alt + r.uniform(-1, 1)]
        f = ALLF
        if sc == "teilgueltig" or r.random() < 0.05:
            for _ in range(r.randint(1, 4)):
                f &= ~(1 << r.randrange(BITS))
        if sc == "teilgueltig" and r.random() < 0.1:
            f = r.randrange(1 << BITS)
        if r.random() < 0.01: f = 0
        if sc in ("boden",) or r.random() < 0.03:
            f &= ~(1 << 16)
        f |= (1 << 17) if r.random() < 0.5 else 0
        e = [r.choice([15.0, 30.0, 60.0, 90.0, 0.0, 10.0]), r.choice([10.0, 30.0, 61.0, 300.0]),
             r.uniform(-100, 4500), r.choice([r.uniform(-1, 5), 0.0, 2.0]), r.uniform(0, 360), r.uniform(0, 20),
             r.uniform(0, 2500), r.uniform(-50, 3000)]
        f2 = 0
        f2 |= 1 if self.flying else 0
        f2 |= 2 if (sc == "boden" and not self.flying) or r.random() < 0.02 else 0
        f2 |= 4 if self.circling else 0
        f2 |= 8 if self.last_circling else 0
        f2 |= 16 if r.random() < 0.5 else 0
        f2 |= 32 if r.random() < 0.02 else 0
        f2 |= 64 if r.random() < 0.01 else 0
        f2 |= 128 if r.random() < 0.15 else 0
        f2 |= 256 if r.random() < 0.02 else 0
        f2 |= 512 if r.random() < 0.05 else 0
        f2 |= r.randrange(16) << 10
        return c, f, e, f2

def fmt_step(c, f, e, f2):
    return " ".join([h(x) for x in c] + [str(f)] + [h(x) for x in e] + [str(f2)])

def nsteps(rnd, N_i):
    x = rnd.random()
    if x < 0.04: return rnd.randint(150, 400)
    if x < 0.15: return rnd.randint(1, 2)
    return rnd.randint(3, 40)
