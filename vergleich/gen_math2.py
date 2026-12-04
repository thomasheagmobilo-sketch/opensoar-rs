#!/usr/bin/env python3
import random, struct, math, sys
random.seed(42); N=int(sys.argv[1]) if len(sys.argv)>1 else 2000
h=lambda x: struct.pack('>d',x).hex()
R=[0.0,-0.0,1e-300,-1e-300,math.pi,-math.pi,2*math.pi,-2*math.pi,math.pi/2,-math.pi/2,1e-9,7.0,-7.0,100.0,-100.0,300.0,-300.0]
def val(): return random.choice(R) if random.random()<0.15 else random.uniform(-100,100)
def coord(): return random.randrange(-1000000,1000001)
def delta(): return random.choice([-1,1])*random.choice([0,1,2,10,100,1000,100000,1000000])
zf_ranges=[(-5.0,5.0),(-3.0,3.0),(-4.0,4.0),(-1.0,5.0)]

out=[]
for _ in range(N):
    out.append(f"iround {h(random.uniform(-1e4,1e4))}")
    out.append(f"uround {h(random.uniform(0,1e4))}")
    out.append(f"square {h(val())}")
    out.append(f"cubic {h(val())}")
    out.append(f"cathetus {h(random.uniform(10,100))} {h(random.uniform(0,9))} ")
    out.append(f"spacediag {h(val())} {h(val())} {h(val())}")
    out.append(f"sigmoid {h(val())}")
    out.append(f"quadratic {h(val())} {h(val())}")
    out.append(f"line2d {h(val())} {h(val())} {h(val())} {h(val())} {h(val())} {h(val())}")
    out.append(f"point2d {h(val())} {h(val())} {h(val())} {h(val())}")
    out.append(f"shift {random.randrange(-10000,10000)} {random.randrange(1,16)}")
    out.append(f"isfinite {h(val())}")
    out.append(f"arange {h(val())} {h(val())} {h(val())} {h(val())} {h(val())}")
    
    n_pts = random.randint(2, 6)
    ls_parts = [str(n_pts)]
    for __ in range(n_pts):
        ls_parts.append(h(random.uniform(-50, 50)))
        ls_parts.append(h(random.uniform(-50, 50)))
    out.append("leastsquares " + " ".join(ls_parts))

    for kind, (a, b) in enumerate(zf_ranges):
        xstart = random.choice([a - 1.0, 0.0, b + 1.0, random.uniform(a, b)])
        out.append(f"zerofinder {kind} {h(a)} {h(b)} {h(1e-6)} {h(xstart)}")

    for mode in (0, 1):
        st_parts = [f"selftiming {mode} 0.0 4"]
        for __ in range(4):
            st_parts.append(f"{random.uniform(-100,100):.17g} {random.uniform(0.1,10):.17g}")
        out.append(" ".join(st_parts))

    out.append(f"kalman 1.0 {random.uniform(0,10)} 0.1 0.5 {random.uniform(0,10)} 0.1 0.5 {random.uniform(0,10)} 0.1 0.5")

    out.append(f"filter {random.uniform(10, 50)} " + " ".join([str(random.uniform(-10,10)) for _ in range(5)]))

    out.append(f"difffilter " + " ".join([str(random.uniform(-10,10)) for _ in range(8)]))

    out.append(f"lowpass {h(val())} {h(val())} {h(0.2)}")

    out.append(f"avfilter 5 " + " ".join([str(random.uniform(-10,10)) for _ in range(5)]))

    out.append(f"windowfilter 5 " + " ".join([str(random.uniform(-10,10)) for _ in range(8)]))

    dw_parts = []
    for __ in range(random.randint(1, 25)):
        dw_parts.append(str(random.uniform(0, 100)))
        dw_parts.append(str(random.uniform(-100, 100)))
    out.append("diffwindowfilter " + " ".join(dw_parts))

    cf_parts = []
    cx = 0.0
    for __ in range(6):
        cx += random.uniform(1, 5)
        cf_parts.append(str(cx))
        cf_parts.append(str(random.uniform(-10, 10)))
    out.append("convexfilter " + " ".join(cf_parts))

    out.append(f"histogram -10.0 10.0 0.5 " + " ".join([str(random.uniform(-10,10)) for _ in range(10)]))
    out.append(f"histogram 2.0 12.0 0.5 " + " ".join([str(random.uniform(2,12)) for _ in range(random.randint(1, 10))]))
    out.append(f"histogram -12.0 -2.0 0.5 " + " ".join([str(random.uniform(-12,-2)) for _ in range(random.randint(1, 10))]))

    out.append(f"sunephemeris 2026 6 21 12 0 48.0 11.0 120")

    xy1 = ["xydata"]
    for __ in range(6):
        xy1 += ["a", h(random.uniform(-100,100)), h(random.uniform(-100,100)), h(random.uniform(0.1,2.0))]
    xy1 += ["r", "2", "r", "0",
            "a", h(random.uniform(-100,100)), h(random.uniform(-100,100)), h(random.uniform(0.1,2.0)),
            "r", "1"]
    out.append(" ".join(xy1))

    xy2 = ["xydata", "z"]
    for __ in range(3):
        xy2 += ["a", h(random.uniform(-100,100)), h(random.uniform(-100,100)), h(random.uniform(0.1,2.0))]
    out.append(" ".join(xy2))

    # covh: Speicher voll (TrivialArray<Slot,1000>): Punkte jenseits 1000 werden gezaehlt, aber nicht gespeichert (XYDataStore.cpp:34)
    # nur jede 100. Runde, damit die Ausgabe klein bleibt (je Zustand bis ~1000 Slots)
    if _ % 100 == 7:
        xy3 = ["xydata", "b", str(random.choice([999, 1000, 1001, 1010])), h(random.uniform(-100,100)), h(random.uniform(-100,100)), h(random.uniform(0.1,2.0))]
        for __ in range(random.randint(1, 4)):
            xy3 += ["a", h(random.uniform(-100,100)), h(random.uniform(-100,100)), h(random.uniform(0.1,2.0))]
        if random.random() < 0.5:
            xy3 += ["r", str(random.randrange(0, 900)), "a", h(random.uniform(-100,100)), h(random.uniform(-100,100)), h(random.uniform(0.1,2.0))]
        out.append(" ".join(xy3))

    p1x, p1y = coord(), coord()
    p2x, p2y = p1x + delta(), p1y + delta()
    p3x, p3y = coord(), coord()
    out.append(f"screenclose {p1x} {p1y} {p2x} {p2y} {p3x} {p3y} {random.choice([0,1,5,100,10000])}")

    pts = " ".join(f"{random.randrange(-50,51)} {random.randrange(-50,51)}" for __ in range(5))
    out.append(f"rotshift 5 {random.randrange(-1000,1001)} {random.randrange(-1000,1001)} {h(random.uniform(-math.pi,math.pi))} {random.choice([25,50,100,200,500])} {pts}")

    out.append(f"quadrilateral {h(0.0)} {h(0.0)} {h(100.0)} {h(0.0)} {h(100.0)} {h(100.0)} {h(0.0)} {h(100.0)} {h(50.0)} {h(50.0)}")

    out.append(f"vector {h(val())} {h(random.uniform(0,50))}")

    # ---- Welle m17: vollstaendige Getter-Ausgabe, Grenzfaelle ----
    def lsx(): return random.choice([0.0,-0.0,1.0,-1.0,2.5,-7.0,100.0]) if random.random()<0.2 else random.uniform(-100,100)
    def lsw(): return random.choice([1.0,0.5,2.0,1e-3]) if random.random()<0.5 else random.uniform(0.1,3.0)
    kind = random.randrange(8)
    ops = ["lsfull"]
    if kind == 0:      # 0 Punkte: nur Reset / StoreReset
        ops += ["z", "s"]
    elif kind == 1:    # 1 Punkt
        ops += ["u", h(lsx()), h(lsx()), h(lsw())]
    elif kind == 2:    # 2 Punkte
        for __ in range(2): ops += ["u", h(lsx()), h(lsx()), h(lsw())]
    elif kind == 3:    # gleiche x (senkrechte Gerade) 2..4 Punkte
        xx = lsx()
        for __ in range(random.randint(2,4)): ops += ["u", h(xx), h(lsx()), h(lsw())]
    elif kind == 4:    # nur y (x = Zaehler+1), negative Werte
        for __ in range(random.randint(1,8)): ops += ["y", h(-abs(random.uniform(0,100)))]
    elif kind == 5:    # gemischt mit Reset und StoreReset mittendrin
        for __ in range(random.randint(3,6)): ops += ["u", h(lsx()), h(lsx()), h(lsw())]
        ops += [random.choice(["z","s"])]
        for __ in range(random.randint(0,3)): ops += ["u", h(lsx()), h(lsx()), h(lsw())]
    elif kind == 6:    # viele Punkte, aufsteigendes x
        xx = -50.0
        for __ in range(random.randint(10,40)):
            xx += random.uniform(0.01,3); ops += ["u", h(xx), h(random.uniform(-100,100)), h(lsw())]
    else:              # Gewicht 0 und gleiche Punkte
        pt = (lsx(), lsx())
        for __ in range(3): ops += ["u", h(pt[0]), h(pt[1]), h(random.choice([0.0,1.0]))]
    out.append(" ".join(ops))
    if _ % 400 == 0:   # Puffer genau voll (1000 Slots), Ueberlauf waere Assert/UB und wird nicht getestet
        ops = ["lsfull"]
        for i in range(1000): ops += ["u", h(float(i)*0.37-100), h(random.uniform(-50,50)), h(1.0)]
        out.append(" ".join(ops))

    cvk = random.randrange(6)
    ops = ["cvfull"]
    if cvk == 0:
        ops += ["z"]
    else:
        cx = random.choice([0.0,-20.0,5.0])
        for __ in range(random.randint(1, 12)):
            op = random.choice(["p","n"]) if cvk != 1 else "p"
            if cvk == 2: op = "n"
            # gelegentlich rueckwaerts / gleiche x (wird ignoriert)
            cx += random.choice([random.uniform(0.1,5), random.uniform(0.1,5), 0.0, -1.0])
            ops += [op, h(cx), h(random.uniform(-10,10))]
        if cvk == 5: ops += ["z", "p", h(1.0), h(2.0)]
    out.append(" ".join(ops))

    # covc: ConvexFilter Update(x,y,w) / Update(y) / StoreReset (public geerbt), gemischt mit UpdateConvex
    ops = ["cvfull"]
    cx = random.choice([0.0, -3.0])
    for __ in range(random.randint(2, 10)):
        c = random.choice(["p", "n", "u", "y", "s", "z"])
        cx += random.uniform(0.1, 4)
        if c in ("p", "n"): ops += [c, h(cx), h(random.uniform(-10, 10))]
        elif c == "u": ops += [c, h(cx), h(random.uniform(-10, 10)), h(random.choice([1.0, 0.5, 2.0]))]
        elif c == "y": ops += [c, h(random.uniform(-10, 10))]
        else: ops += [c]
    out.append(" ".join(ops))

    # covc: Kalman SetAccelerationVariance/Reset(x,v) und SelfTiming mit echter Uhr (var_accel=0)
    kn = random.randint(1, 5)
    out.append(f"kalmanv {h(random.choice([0.0,1.0,0.25]))} {h(random.choice([0.0,2.0,0.01,100.0]))} {h(random.uniform(-5,5))} {h(random.choice([0.0,1.0,-0.5]))} {kn} " + " ".join(f"{h(random.uniform(-50,50))} {h(random.uniform(0.1,10))} {h(random.choice([0.1,1.0,0.001,5.0]))}" for _ in range(kn)))
    for mode in (0, 1):
        kn = random.randint(1, 4)
        out.append(f"stre {mode} {h(random.choice([0.0,1.0,0.25]))} {h(random.uniform(-5,5))} {kn} " + " ".join(f"{h(random.uniform(-50,50))} {h(random.uniform(0.1,10))}" for _ in range(kn)))

    # covc: SunEphemeris day_length < 0.0001 -> 0 (Zweig sun_ephemeris.rs:149): Breite knapp hinter dem Polartag-Rand
    # (per Bisektion bestimmt, dort ist 0 < day_length_roh < 1e-4)
    for (yy, mm, dd2), la in [((2023, 12, 21), 67.39778417313447), ((2023, 12, 10), 67.92385880041145), ((2023, 1, 5), 68.22615656115269), ((2024, 12, 22), 67.40119767000392), ((2023, 11, 20), 71.14348286679837), ((2022, 12, 23), 67.40608009874492)]:
        out.append(f"mxsun {yy} {mm} {dd2} 12 0 0 {la!r} 0.0 0")

    # covc: compare_squared inkl. Gleichheit (pythagoreische Tripel)
    t = random.choice([(3,4,5),(5,12,13),(8,15,17),(20,21,29),(0,7,7),(0,0,0),(-3,4,-5),(12,5,13)])
    k = random.randint(1, 100)
    out.append(f"cmpsq {t[0]*k} {t[1]*k} {t[2]*k}")
    out.append(f"cmpsq {random.randrange(-300,300)} {random.randrange(-300,300)} {random.randrange(-300,300)}")

    # SelfTimingKalmanFilter1d mit Zeitstempel (ns). C++ ruft nicht Clock::now() sondern baut Update() nach
    for mode in (0, 1, 2):
        n = random.randint(1, 5)
        ts = random.choice([0, 1000, 5_000_000_000])
        st = [f"stat {mode} {h(random.choice([0.0, 1.0, 0.25]))} {n}"]
        for __ in range(n):
            ts += random.choice([0, 1, 500, 1000, 1_000_000, 500_000_000, 1_999_999_999, 2_000_000_000, 3_000_000_000])
            st.append(f"{h(random.uniform(-100,100))} {h(random.uniform(0.1,10))} {ts}")
        out.append(" ".join(st))

    # Point2D-Typen (kleine Wertebereiche, kein UB: kein Ueberlauf, kein Teilen durch 0)
    def zz(): return random.choice([0.5,-0.5,2.0,-3.0,1.5,7.25,0.1])
    ii = lambda: random.randrange(-1000,1001)
    uu = lambda: random.randrange(0,1001)
    ff = lambda: random.choice([0.0,-0.0,1.5,-2.25,100.0,-100.0]) if random.random()<0.3 else random.uniform(-100,100)
    zi = random.choice([1,2,3,-1,-3,7])
    out.append(f"pointx I {ii()} {ii()} {ii()} {ii()} {h(zz())} {zi}")
    out.append(f"pointx D {h(val())} {h(val())} {h(val())} {h(val())} {h(zz())} {zi}")
    f32 = lambda: h(struct.unpack('>f', struct.pack('>f', ff()))[0])
    out.append(f"pointx F {f32()} {f32()} {f32()} {f32()} {h(zz())} {abs(zi)}")
    out.append(f"pointx U {uu()} {uu()} {uu()} {uu()} {h(abs(zz()))} {abs(zi)}")

    # Angle::fdim, Quadratic(a,b,c), Konstanten, sin_cos, FastTrig-Helfer, DMS
    if random.random() < 0.2:
        nan = "7ff8000000000000"
        out.append(f"miscm {nan} {h(val())} {h(val())} {h(val())} 1 1 1 1 1 0")
        out.append(f"miscm {h(val())} {nan} {h(val())} {h(val())} 1 1 1 1 1 0")
    out.append(f"miscm {h(val())} {h(val())} {h(val())} {h(val())} {random.randrange(0,20000)} {random.randrange(0,20000)} {random.randrange(0,360)} {random.randrange(0,60)} {random.randrange(0,60)} {random.randrange(2)}")

    # ---- Welle covb: Abdeckungsluecken (covx) ----
    TP=2*math.pi
    def an(): return random.choice([0.0,math.pi/2,math.pi,3*math.pi/2,TP-1e-9,1e-9]) if random.random()<0.3 else random.uniform(0,TP)
    out.append(f"covx ang {h(val())} {h(val())} {h(random.choice([0.0,-0.0,1.0,-1.0,0.5,2.0,-3.5,7.25,random.uniform(-3,3)]))} {random.randrange(0,180)} {random.randrange(0,60)} {random.randrange(0,60)} {random.randrange(2)}")
    if _ % 10 == 0: out.append(f"covx fdimnan {h(val())}")
    for __ in range(3):
        out.append(f"covx rng {h(an())} {h(an())} {h(an())} {h(an())} {h(an())}")
    for __ in range(2):
        a_,b_=random.randrange(-60,61),random.randrange(-60,61)
        c_=random.choice([0,1,5,13,random.randrange(-90,91),int(math.isqrt(a_*a_+b_*b_)),int(math.isqrt(a_*a_+b_*b_))+1])
        out.append(f"covx cmp {a_} {b_} {c_}")
    out.append(f"covx rot {h(random.uniform(-math.pi,math.pi))} {random.randrange(-60,61)} {random.randrange(-60,61)}")
    nz=random.choice([1,2,3,5,9,10,11,12,17,25])
    pool=[0.0,-0.0]
    if random.random()<0.4: avs=[-0.0]*nz
    elif random.random()<0.3: avs=[random.choice(pool) for __ in range(nz)]
    else: avs=[random.choice(pool+[random.uniform(-10,10)]) for __ in range(nz)]
    out.append("covx avz " + " ".join(h(v) for v in avs))
    dw=["covx dwf"]; xx=random.uniform(0,10)
    for __ in range(random.randint(1,26)):
        if random.random()<0.12: dw.append("c")
        else:
            xx+=random.choice([0.0,random.uniform(0.01,5)]); dw += [h(xx), h(random.uniform(-50,50))]
    out.append(" ".join(dw))
    hs=["covx hist", h(-10.0), h(10.0)]
    for __ in range(random.randint(0,15)):
        hs.append("c" if random.random()<0.08 else h(random.choice([-30.0,-10.0,10.0,25.0,0.0,random.uniform(-15,15)])))
    out.append(" ".join(hs))
    out.append(f"covx kf {h(random.uniform(0,5))} {h(val())} {h(val())}")
    out.append("covx l2d " + " ".join(h(val()) for __ in range(8)))
    def qp(): return random.uniform(-10,10)
    qk=random.randrange(4)
    if qk==0: Q=[qp() for __ in range(10)]
    elif qk==1:  # Rechteck/Parallelogramm (k2~0)
        ax,ay=qp(),qp(); ex,ey=qp(),qp(); fx,fy=qp(),qp(); Q=[ax,ay,ax+ex,ay+ey,ax+ex+fx,ay+ey+fy,ax+fx,ay+fy,qp(),qp()]
    elif qk==2:  # senkrechte Seiten: e.x=0,g.x=0
        ax,ay=qp(),qp(); Q=[ax,ay,ax,ay+random.uniform(1,10),ax+random.uniform(1,8),ay+random.uniform(5,14),ax+0.0,ay-random.uniform(0,3),ax+random.uniform(0,1),ay+random.uniform(0,6)]
        Q[6]=Q[4]; Q[7]=ay
    else:  # Trapez mit p innen
        Q=[0.0,0.0,10.0,0.0,8.0,10.0,2.0,10.0,random.uniform(1,9),random.uniform(0.5,9.5)]
    out.append("covx quad " + " ".join(h(v) for v in Q))
    out.append(f"covx fdes {random.choice([0.1,0.3,0.5,1.0,2.0,5.0,20.0,random.uniform(0.2,30)])!r} {random.randrange(2)} {h(val())} " + " ".join(h(val()) for __ in range(3)))
    la=random.choice([-89.5,-80.0,-33.0,0.0,33.0,60.0,80.0,89.9,random.uniform(-85,85)])
    lo=random.choice([-170.0,-120.0,0.0,11.0,170.0,random.uniform(-180,180)])
    out.append(f"covx sun 2026 {random.randrange(1,13)} {random.randrange(1,29)} {random.randrange(0,24)} {random.randrange(0,60)} {la!r} {lo!r} {random.choice([0,60,120,-300,600,780,random.randrange(-720,841)])}")
    for kd in (0,1,2,3,8,9,10,11):  # covb-Funktionsformen (in master 4..7 belegt)
        a_=random.uniform(-6,-0.2); b_=random.uniform(0.3,6)
        xs=random.choice([a_,b_,0.0,random.uniform(a_,b_),random.uniform(a_,b_),a_-1,b_+1])
        out.append(f"zerofinder {kd} {h(a_)} {h(b_)} {h(10**random.uniform(-12,-2))} {h(xs)}")
    ops=["cvfull"]; cx=random.uniform(-5,5)
    for __ in range(random.randint(2,8)):
        o=random.choice(["u","y","p","n","s","z"])
        if o=="u": cx+=random.uniform(0.1,3); ops+=["u",h(cx),h(random.uniform(-9,9)),h(random.choice([1.0,0.5,2.0]))]
        elif o=="y": ops+=["y",h(random.uniform(-9,9))]
        elif o in("p","n"): cx+=random.uniform(0.1,3); ops+=[o,h(cx),h(random.uniform(-9,9))]
        else: ops+=[o]
    out.append(" ".join(ops))
    if _ % 20 == 0: out.append(f"covx zfnan {random.choice([0,1,2,3,8,9,10,11])} {h(-5.0)} {h(5.0)} {h(1e-6)}")
    # ---- covc: neue Befehle (Welle covc, Differenztest fuer bisher nicht aufgerufene Funktionen/Zweige) ----
    def angv():
        r = random.random()
        if r < 0.10: return random.choice([0.0, -0.0, 1e-310, math.inf, -math.inf, math.pi, -math.pi, 2*math.pi, -2*math.pi, 1.0])
        if r < 0.15: return random.choice([-1,1]) * random.uniform(0, 1e7)
        if r < 0.30: return random.choice([-1,1]) * random.uniform(0, 100)
        return random.uniform(-7, 7)
    kk = random.choice([1.0, -1.0, 0.5, -0.5, 0.0]) if random.random() < 0.3 else random.uniform(-1, 1)
    bb = angv()
    while bb == 0.0 or not math.isfinite(bb): bb = angv()
    if kk == 0.0: kk = 0.25
    out.append(f"mxang {h(angv())} {h(bb)} {h(kk)} {random.randrange(0,180)} {random.randrange(0,60)} {random.randrange(0,60)} {random.randrange(2)}")
    # Histogram: Bereich, Werte unter/ueber/in Bereich, Clear, Reset
    hs = random.choice([(0.0, 10.0), (-5.0, 5.0), (100.0, 400.0), (0.0, 1.0)])
    ops = [f"mxhist {hs[0]} {hs[1]} 0"]
    for __ in range(random.randint(1, 8)):
        r = random.random()
        if r < 0.15: ops += ["c"]
        elif r < 0.22:
            hs2 = random.choice([(0.0, 20.0), (-1.0, 1.0)]); ops += ["r", str(hs2[0]), str(hs2[1])]
        else:
            lo, hi = hs; sp = hi - lo
            x = random.choice([lo - random.uniform(0, sp), hi + random.uniform(0, sp), lo, hi, random.uniform(lo, hi)])
            ops += ["u", h(x)]
    out.append(" ".join(ops))
    ops = ["mxav"]
    for __ in range(random.randint(1, 28)):
        ops += ["r"] if random.random() < 0.08 else ["u", h(val())]
    out.append(" ".join(ops))
    cw = random.choice([0.5, 1.0, 3.0, 8.0, 20.0, 100.0, 1e-3, -1.0, 0.0, 2.0, 4.0, 5.0, 50.0])
    out.append(f"mxfilt {h(cw)} {random.randrange(2)} {h(val())} " + " ".join(h(val()) for __ in range(random.randint(0, 6))))
    out.append(f"mxrot {h(random.uniform(-7,7))} {h(val())} {h(val())} {random.randint(1,3)} {random.randint(1,3)} {ii()} {ii()} {ii()} {ii()}")
    out.append("mxline " + " ".join(h(val()) for __ in range(8)))
    out.append(f"mxvec {h(val())} {h(val())} {h(val())}")
    # Sonnenstand
    lat = random.choice([random.uniform(-89, 89), random.uniform(60, 89), random.uniform(-89, -60), 0.0, 66.5, -66.5])
    lon = random.uniform(-180, 180); tz = random.choice([0, 60, -60, 120, -300, 540, 840, -720, 330])
    out.append(f"mxsun {random.randint(1901,2099)} {random.randint(1,12)} {random.randint(1,28)} {random.randint(0,47)%24} {random.randrange(60)} {random.randrange(60)} {lat!r} {lon!r} {tz}")
    # AngleRange
    rv = lambda: random.choice([0.0, 1.0, 3.0, 5.0, 6.0, 2*math.pi - 0.1, -1.0]) if random.random() < 0.3 else random.uniform(-7, 7)
    out.append("mxar " + " ".join(h(rv()) for __ in range(5)))
    ops = ["mxdwf"]
    xx = random.uniform(-5, 5)
    for __ in range(random.randint(1, 16)):
        if random.random() < 0.12: ops += ["c"]
        else:
            xx += random.choice([0.0, 0.25, 1.0, 3.0]); ops += ["p", h(xx), h(val())]
    out.append(" ".join(ops))
    # Vierecke (Parallelogramm, Trapez, beliebig, Punkt innen/aussen/Rand)
    qk = random.randrange(5)
    qi = lambda: float(random.randrange(-6, 7))
    if qk == 0:
        a = (qi(), qi()); e1 = (qi(), qi()); f1 = (qi(), qi()); b = (a[0]+e1[0], a[1]+e1[1]); d = (a[0]+f1[0], a[1]+f1[1]); c = (b[0]+f1[0], b[1]+f1[1])
    elif qk == 1:
        a = (0.0, 0.0); b = (0.0, qi()); d = (qi(), qi()); c = (qi(), qi())
    elif qk == 2:
        a = (0.0, 0.0); b = (4.0, 0.0); c = (random.choice([3.0, 5.0, 4.0, 2.0]), 3.0); d = (random.choice([0.0, 1.0, -1.0, 1.5]), 3.0)
    else:
        a, b, c, d = [(qi(), qi()) for __ in range(4)]
    if random.random() < 0.5: pnt = (random.uniform(-4, 5), random.uniform(-4, 5))
    else: pnt = (qi() / 2, qi() / 2)
    out.append("quadrilateral " + " ".join(h(v) for v in (*a, *b, *c, *d, *pnt)))
    # ZeroFinder: weitere Funktionsformen und xmin>xmax (nur find_zero, Original nur ohne assert)
    for kind in (4, 5, 6, 7):
        a_, b_ = random.choice([(-5.0, 5.0), (-1.0, 3.0), (0.0, 1.0), (-2.0, 2.0)])
        xs_ = random.choice([a_ - 1.0, 0.0, b_ + 1.0, random.uniform(a_, b_)])
        out.append(f"zerofinder {kind} {h(a_)} {h(b_)} {h(random.choice([1e-6, 1e-3, 1e-9]))} {h(xs_)}")
    out.append(f"zfinv {random.choice([0, 6])} {h(5.0)} {h(-5.0)} {h(1e-6)} {h(random.choice([0.0, 1.0]))}")

# 02.12. Grenzwerte AngleRange::Extend: start_delta -0.0 gegen end_delta 0.0
for _s in [(-0.0,0.0,0.0,1.0,0.0),(0.0,0.0,0.0,1.0,-0.0),(-0.0,-0.0,0.0,1.0,0.0),(0.0,-0.0,1.0,2.0,0.0),(1.0,2.0,-0.0,0.0,1.0)]:
    out.append("mxar " + " ".join(h(x) for x in _s))
print("\n".join(out))
