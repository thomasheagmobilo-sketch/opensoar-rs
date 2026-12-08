#!/usr/bin/env python3
# Erzeugt Testeingaben fuer drv_k24_ui (UIUtil Gesten + Kinetik, Welle k24).
# Aufruf: gen_k24_ui.py [anzahl] > eingaben.txt
# Zeilen:  ui g|t {S,x,y,thr | U,x,y | F}*      und      kin <stopping_ms> {D,x,t | M,x,t | U,x,t | P,t}*
# Erzwungen: Abstand genau thr, thr+-1 (Quadrate), Richtungsgrenze dy = 2|dx| (+-1), gleiche Richtung wiederholt, Gesten mit 10/11/12
# Zeichen (Kapazitaet 10), Start ohne Finish zweimal, thr 0 und negativ, Koordinaten bis +-15000 (Quadratsumme bleibt in int).
# Kinetik: Zeitabstand 15 ms +-1 ns, 200 ms +-1 ns, Dauer genau stopping +-1 ns, D bei t=0 (Uhr undefiniert), v=0 (x == end),
# stopping 100..3000 ms. Zeiten in ns; x bis +-1e6. Gilt fuer jede Zielplattform: int ist 32 Bit, double IEEE.
import os, sys, random
random.seed(int(os.environ.get("SEED", "24")))
N = int(sys.argv[1]) if len(sys.argv) > 1 else 2000
ri = random.randint; rr = random.random; ch = random.choice
LIM = 15000

def clamp(v): return max(-LIM, min(LIM, v))

def ui_line():
    kind = ch("gt")
    thr = ch([0, 1, 2, 3, 5, 10, 20, 50, 100, 1000, -3, ri(-5, 200), ri(1, 5000)])
    x, y = ri(-1000, 1000), ri(-1000, 1000)
    ops = [f"S,{x},{y},{thr}"]
    cx, cy = x, y
    after_f = False   # Tracking: nach F ist die Punktliste leer, Update ohne neues Start ist im Original ein Zugriff auf leeren Vektor
    for _ in range(ri(1, 30)):
        r = rr()
        if after_f:
            r = 0.06
            after_f = False
        if r < 0.05:
            ops.append("F"); after_f = (kind == "t")
        elif r < 0.09:
            cx, cy = ri(-1000, 1000), ri(-1000, 1000)
            ops.append(f"S,{cx},{cy},{ch([thr, 10, 0, ri(1, 300)])}")
        else:
            t = max(abs(thr), 1)
            m = rr()
            if m < 0.25:
                # genau auf der Schwelle: dx^2+dy^2 == thr^2 (3-4-5), +-1
                k = ch([(t, 0), (0, t), (-t, 0), (0, -t)])
                d = ch([0, 0, 1, -1])
                dx, dy = k[0] + (d if k[0] else 0), k[1] + (d if k[1] else 0)
            elif m < 0.5:
                # Richtungsgrenze: dy = 2|dx| (+-1)
                a = ri(1, max(1, t)) if t > 1 else ri(1, 20)
                s = ch([1, -1]); e = ch([-1, 0, 1])
                if rr() < 0.5: dx, dy = s * a, ch([1, -1]) * (2 * a + e)
                else: dy, dx = s * a, ch([1, -1]) * (2 * a + e)
            elif m < 0.75:
                # lange Zuege in wechselnde Hauptrichtungen
                dd = ri(t, t + 30) + 1
                dx, dy = ch([(dd, 0), (-dd, 0), (0, dd), (0, -dd)])
            else:
                dx, dy = ri(-3 * t - 5, 3 * t + 5), ri(-3 * t - 5, 3 * t + 5)
            if rr() < 0.03: dx, dy = ri(-LIM, LIM) // 2, ri(-LIM, LIM) // 2
            cx, cy = clamp(cx + dx), clamp(cy + dy)
            if rr() < 0.04: cx, cy = ri(-LIM, LIM), ri(-LIM, LIM)
            ops.append(f"U,{cx},{cy}")
    return f"ui {kind} " + " ".join(ops)

def kin_line():
    stop = ch([1000, 1000, 100, 200, 500, 2000, 3000, ri(100, 3000)])
    t = ch([0, 1, 1000, 123456789, ri(1, 10**9)])
    x = ri(-10000, 10000)
    ops = [f"D,{x},{t}"]
    up = False
    for _ in range(ri(1, 14)):
        r = rr()
        if r < 0.45:
            dt = ch([15_000_000, 14_999_999, 15_000_001, 16_000_000, ri(1, 40_000_000), ri(1, 300_000_000), 0, -5_000_000])
            t = max(0, t + dt)
            x = max(-10**6, min(10**6, x + ch([0, ri(-50, 50), ri(-5000, 5000), ri(-500000, 500000)])))
            ops.append(f"M,{x},{t}")
        elif r < 0.7:
            dt = ch([200_000_000, 199_999_999, 200_000_001, 0, ri(0, 100_000_000), ri(0, 400_000_000), 1])
            t = max(0, t + dt)
            x = max(-10**6, min(10**6, x + ch([0, 7, ri(-5000, 5000)])))
            ops.append(f"U,{x},{t}")
            up = True
        elif up and r < 0.78:
            # neues D nach einem Ende: v wird zurueckgesetzt, steady neu
            t = max(0, t + ch([0, 1, 5_000_000, ri(1, 500_000_000)]))
            ops.append(f"D,{x},{t}")
        elif up:
            dt = ch([0, 1, stop * 1_000_000 - 1, stop * 1_000_000, stop * 1_000_000 + 1, ri(0, stop * 1_000_000), ri(0, 4_000_000_000), -ri(0, 50_000_000)])
            ops.append(f"P,{max(0, t + dt)}")
        else:
            ops.append(f"U,{x},{t}"); up = True
    if not up: ops.append(f"U,{x},{t}")
    ops.append(f"P,{t + ch([0, 100_000_000, stop * 1_000_000, ri(0, 3_000_000_000)])}")
    return f"kin {stop} " + " ".join(ops)

for _ in range(N):
    print(ui_line() if rr() < 0.55 else kin_line())
