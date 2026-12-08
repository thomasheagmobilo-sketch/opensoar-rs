#!/usr/bin/env python3
# Erzeugt Testeingaben fuer drv_k24_misc (BallastDumpManager + Markers, Welle k24).
# Aufruf: gen_k24_misc.py [anzahl] > eingaben.txt
# Zeilen:  bal <mc> <bugs> <ballast_l> <refmass> <ratio> <wing> {A,t | B | E,0|1,t | U,t,dump}*     (alle double als 16-stellige Hex-Bits)
#          mark <jahr> <monat> <tag> <std> <min> <sek> <lon_bits> <lat_bits> [<Anzahl Aufrufe 1..3>]   (Anhaengen pruefen)
# Erzwungen: dump_time 0 und 1, Wasser genau leer (dt = Restzeit +-1 ns), Uhr undefiniert (A bei t=0 -> dt = -1 ns), mehrfaches
# Starten/Stoppen, Ballast 0 am Anfang; Marken: Feldbreiten 2/4 (Werte 0..255, Jahr bis 65535), negative und grosse Grad-Werte,
# Rundung der 6. Nachkommastelle (x.xxxxxx5), -0.0. Keine NaN/Inf. double ist ueberall IEEE (Android/Mac/Linux gleich).
import os, sys, random, struct
random.seed(int(os.environ.get("SEED", "24")))
N = int(sys.argv[1]) if len(sys.argv) > 1 else 2000
ri = random.randint; rr = random.random; ch = random.choice
def hb(d): return "%016x" % struct.unpack("<Q", struct.pack("<d", d))[0]

def bal_line():
    mc = ch([0.0, 0.5, 1.0, 2.5, rr() * 5])
    bugs = ch([1.0, 0.9, 0.5, 0.5 + rr() * 0.5])
    mass = ch([300.0, 250.0, 600.0, 200 + rr() * 600])
    ratio = ch([0.3, 0.1, 0.5, 0.05 + rr() * 0.6])
    litres = ch([0.0, 100.0, 1.0, 0.001, rr() * 0.8 * ratio * mass, ratio * mass, ratio * mass * 1.0000001])
    wing = ch([0.0, 10.5, 16.0])
    ops = []
    on = False
    t = ch([0, 1, 1000, 10**9, ri(1, 10**10)])
    dump = ch([0, 1, 60, 120, 300, 600, ri(1, 3600)])
    for _ in range(ri(1, 14)):
        r = rr()
        if not on:
            if r < 0.5:
                ops.append(f"A,{t}"); on = True
            elif r < 0.85:
                ops.append(f"E,1,{t}"); on = True
            elif r < 0.9:
                ops.append("B")
            else:
                ops.append(f"E,0,{t}")
        else:
            if rr() < 0.5:
                t += ch([1, 1000, 1_000_000, ri(1, 10**9)])   # Zeit laeuft auch zwischen Schalteraufrufen (E,1 bei laufender Uhr)
            if r < 0.7:
                dt = ch([0, 1, 1_000_000_000, ri(1, 10**9), ri(1, 60 * 10**9), 10**12])
                t += dt
                if rr() < 0.2:
                    # genau leer: dt = Restzeit (+-1 ns)
                    rest = litres / (ratio * mass) * dump * 1e9 if ratio * mass else 0
                    t += int(rest) + ch([-1, 0, 1])
                d = ch([dump, dump, 0, 1, 60, ri(1, 1000)])
                ops.append(f"U,{t},{d}")
            elif r < 0.8:
                ops.append("B"); on = False
            elif r < 0.9:
                ops.append(f"E,0,{t}"); on = False
            else:
                ops.append(f"E,1,{t}")
        # nach einem U kann das Wasser leer sein; der Treiber meldet den Zustand selbst
    return f"bal {hb(mc)} {hb(bugs)} {hb(litres)} {hb(mass)} {hb(ratio)} {hb(wing)} " + " ".join(ops)

def deg():
    r = rr()
    if r < 0.1: return ch([0.0, -0.0, 180.0, -180.0, 90.0, -90.0, 360.0, 1e-7, -1e-7, 5e-7, 1.0000005, 8.5e-1])
    if r < 0.2: return ch([1e10, -1e10, 1e15, 1234567.890123456, -999999.9999995, 720.5])
    if r < 0.4: return round(rr() * 360 - 180, 6) + ch([0, 5e-7, -5e-7, 4.9999e-7])
    return rr() * 360 - 180

def mark_line():
    def f(m): return ri(0, m) if rr() < 0.7 else ch([0, 1, 9, 10, 99, 100, 255, m])
    year = ch([2026, 1970, 0, 9999, 65535, 12345, ri(0, 65535)])
    return f"mark {year} {f(255)} {f(255)} {f(255)} {f(255)} {f(255)} {hb(deg())} {hb(deg())}" + ch(["", "", " 1", " 2", " 3"])

for _ in range(N):
    print(bal_line() if rr() < 0.6 else mark_line())
