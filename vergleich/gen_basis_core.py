#!/usr/bin/env python3
# Erzeugt Testeingaben (Zufall + Grenzfaelle) fuer drv_basis_core. Aufruf: gen_basis_core.py [anzahl] > eingaben.txt
import random, struct, sys
random.seed(42)
N = int(sys.argv[1]) if len(sys.argv) > 1 else 2000
h = lambda x: struct.pack('>d', x).hex()
i = lambda x: str(int(x))

def r(a, b):
    return random.uniform(a, b)

def ri(a, b):
    return random.randint(a, b)

def bdate():
    return (ri(1800, 2500), ri(1, 12), ri(1, 28))

def btime():
    return (ri(0, 23), ri(0, 59), ri(0, 59))

def dargs(*xs):
    return " ".join(h(x) for x in xs)

def shape_str():
    return f"{r(30,90):.3f},{-r(0.2,4):.3f},{r(60,130):.3f},{-r(0.3,6):.3f},{r(120,220):.3f},{-r(0.5,12):.3f}"

def polar_str():
    return f"{r(200,500):.1f},{r(0,200):.1f},{r(30,90):.3f},{-r(0.2,4):.3f},{r(60,130):.3f},{-r(0.3,6):.3f},{r(120,220):.3f},{-r(0.5,12):.3f},{r(8,16):.2f},{r(150,250):.1f}"

fixed = [
    "calendar 2024 2", "calendar 1900 2", "calendar 2000 12",
    "bdate 2024 2 29 2023 12 31", "bdate 1800 1 1 2500 12 31",
    "julian 2460000", "julian 2451545",
    "btime 0 0 0 86399 1439 200000 86400 -86400",
    "btime 23 59 59 0 0 0 -1 1",
    "bdt 2024 2 29 12 34 56 1709230000 2024 3 1 2 3",
    "timeraster 1709230000 60 0", "timeraster 0 1 0",
    "timestr 0", "timestr 2147483647",
    "stamp " + h(0.0), "stamp " + h(-1.0), "stamp " + h(86399.5),
    "delta " + dargs(1.0, 2.0) + " " + h(0.5) + " " + h(1.0),
    "gpsclock " + dargs(1.0, 10.0) + " " + h(5.0),
    "replayclock " + dargs(-1.0, 1.0, 1.0),
    "periodclock 1000000000 1500000000 200000000",
    "timeoutclock 1000000000 500000000",
    "roughtime 0 0 23 59 -1440 86400 1440 -1",
    "roughtimespan 0 0 23 59 12 0", "roughtimedelta 32767",
    "time_local " + h(0.0) + " -720",
    "wrapclock " + " ".join([
        h(86399.0), "2024", "2", "28", "23", "59", "0",
        h(1.0), "2024", "2", "29", "0", "0", "0",
        h(2.0), "2024", "2", "29", "0", "0", "1"]),
    "unit 1 " + h(1.0), "unit 27 " + h(100.0),
    "unitsettings 0", "unitstore 0", "unitsglue",
    "unitconvert 0 " + h(100.0), "unitconvert 2 " + h(100.0),
    "temperature " + h(273.15) + " " + h(0.0),
    "pressure " + h(0.0) + " " + h(1013.25) + " " + h(1013.25),
    "airdensity " + h(0.0), "dewpoint " + h(300.0) + " " + h(100.0),
    "cusondelevel " + h(300.0) + " " + h(50.0) + " " + h(0.0) + " " + h(298.15) + " 1",
    "cusondestore " + h(300.0) + " " + h(50.0) + " " + h(290.0) + " " + h(80.0) + " " + h(100.0) + " " + h(200.0) + " " + h(310.0),
    "cusondemeas " + h(0.0) + " " + h(100.0) + " " + h(300.0) + " " + h(50.0) + " " + h(200.0) + " " + h(200.0) + " " + h(290.0) + " " + h(80.0) + " 1 1 1",
    "coeff " + dargs(20.0, 30.0, 40.0, -1.0, -2.0, -3.0, 25.0, -2.0),
    "polarshape " + dargs(80.0, 115.0, 173.0, -0.59, -0.76, -2.0, 346.0),
    "polarinfo " + dargs(346.0, 185.0, 80.0, -0.59, 115.0, -0.76, 173.0, -2.0, 10.5, 190.0),
    "polarparse " + polar_str(), "polarparse 1,2,3", "polarparse *bad",
    "polarstore 0", "polarstore 157",
    "polarglue " + polar_str(), "polarglue *bad",
    "polarfileglue " + polar_str() + " " + polar_str(),
    "roughaltitude 1000 -500 " + h(1234.5) + " " + h(2.0),
    "roughangle " + h(0.0) + " " + h(3.141592653589793),
    "roughdistance " + h(0.0) + " " + h(100000.0),
    "roughspeed " + h(0.0) + " " + h(50.0),
    "roughvspeed " + h(-10.0) + " " + h(10.0),
]

out = []
for _ in range(N):
    d1, m1, y1 = bdate()
    d2, m2, y2 = bdate()
    hh, mm, ss = btime()
    sod, mod, checked = ri(0, 86399), ri(0, 1439), ri(0, 200000)
    plus, minus = ri(-100000, 100000), ri(-100000, 100000)
    t1, t2, t3 = r(0.0, 86400.0), r(0.0, 86400.0), r(0.0, 86400.0)
    out.append(f"calendar {ri(1800,2500)} {ri(1,12)}")
    out.append(f"bdate {d1} {m1} {y1} {d2} {m2} {y2}")
    out.append(f"julian {ri(2400000,2500000)}")
    out.append(f"btime {hh} {mm} {ss} {sod} {mod} {checked} {plus} {minus}")
    out.append(f"bdt {d1} {m1} {y1} {hh} {mm} {ss} {ri(0,2000000000)} {d2} {m2} {y2}")
    out.append(f"timeraster {ri(0,2000000000)} {ri(1,3600)} {ri(0,59)}")
    out.append(f"timestr {ri(0,2000000000)}")
    out.append("stamp " + h(t1))
    out.append("delta " + dargs(t1, t2) + " " + h(r(0.01, 5.0)) + " " + h(r(0.1, 10.0)))
    out.append("gpsclock " + dargs(t1, t2) + " " + h(r(0.0, 30.0)))
    out.append("replayclock " + dargs(t1, t2, t3))
    now1 = ri(1000000000, 2000000000); now2 = now1 + ri(-1000000000, 1000000000)
    dur = ri(1, 1000000000)
    out.append(f"periodclock {now1} {now2} {dur}")
    out.append(f"timeoutclock {now1} {dur}")
    oh, om = ri(0, 23), ri(0, 59)
    out.append(f"roughtime {hh} {mm} {oh} {om} {ri(-1440,1440)} {ri(0,200000)} {ri(-2000,2000)} {ri(-2000,2000)}")
    out.append(f"roughtimespan {hh} {mm} {oh} {om} {ri(0,23)} {ri(0,59)}")
    out.append(f"roughtimedelta {ri(-30000,30000)}")
    out.append("time_local " + h(t1) + " " + str(ri(-720, 720)))
    wrap = []
    for _ in range(3):
        wrap.extend([h(r(0.0, 86400.0))] + [str(x) for x in bdate()] + [str(x) for x in btime()])
    out.append("wrapclock " + " ".join(wrap))
    out.append(f"unit {ri(1,27)} " + h(r(-1000.0, 1000.0)))
    out.append(f"unitsettings {ri(0,11)}")
    out.append(f"unitstore {ri(0,3)}")
    out.append("unitsglue")
    out.append("unitconvert " + str(ri(0, 3)) + " " + h(r(0.0, 1000.0)))
    out.append("temperature " + h(r(200.0, 400.0)) + " " + h(r(-50.0, 50.0)))
    out.append("pressure " + h(r(-500.0, 12000.0)) + " " + h(r(700.0, 1100.0)) + " " + h(r(950.0, 1050.0)))
    out.append("airdensity " + h(r(-500.0, 15000.0)))
    out.append("dewpoint " + h(r(240.0, 330.0)) + " " + h(r(1.0, 100.0)))
    out.append("cusondelevel " + h(r(250.0, 320.0)) + " " + h(r(1.0, 100.0)) + " " + h(r(0.0, 5000.0)) + " " + h(r(290.0, 320.0)) + " " + str(ri(0, 1)))
    out.append("cusondestore " + " ".join(h(x) for x in [r(250.0,320.0), r(1.0,100.0), r(250.0,320.0), r(1.0,100.0), r(0.0,1000.0), r(100.0,2000.0), r(290.0,330.0)]))
    out.append("cusondemeas " + " ".join(h(x) for x in [r(0.0,2000.0), r(0.0,2000.0), r(250.0,320.0), r(1.0,100.0), r(0.0,2000.0), r(0.0,2000.0), r(250.0,320.0), r(1.0,100.0)]) + " 1 1 1")
    out.append("coeff " + dargs(r(15.0,40.0), r(50.0,100.0), r(100.0,200.0), -r(0.1,5.0), -r(0.2,6.0), -r(0.5,12.0), r(20.0,50.0), -r(0.5,6.0)))
    out.append("polarshape " + dargs(r(30.0,90.0), r(60.0,130.0), r(120.0,220.0), -r(0.2,4.0), -r(0.3,6.0), -r(0.5,12.0), r(200.0,500.0)))
    out.append("polarinfo " + dargs(r(200.0,500.0), r(0.0,200.0), r(30.0,90.0), -r(0.2,4.0), r(60.0,130.0), -r(0.3,6.0), r(120.0,220.0), -r(0.5,12.0), r(8.0,16.0), r(150.0,250.0)))
    out.append("polarparse " + polar_str())
    out.append("polarstore " + str(ri(0, 170)))
    out.append("polarglue " + polar_str())
    out.append("polarfileglue " + polar_str() + " " + polar_str())
    a = ri(-30000, 30000); bb = ri(-30000, 30000)
    if bb == 0: bb = 1
    out.append(f"roughaltitude {a} {bb} " + h(r(-30000.0, 30000.0)) + " " + h(r(0.5, 2.5)))
    out.append("roughangle " + h(r(-3.14, 3.14)) + " " + h(r(-3.14, 3.14)))
    out.append("roughdistance " + h(r(0.0, 100000.0)) + " " + h(r(0.0, 100000.0)))
    out.append("roughspeed " + h(r(0.0, 100.0)) + " " + h(r(0.0, 100.0)))
    out.append("roughvspeed " + h(r(-10.0, 10.0)) + " " + h(r(-10.0, 10.0)))

hx = lambda t: t.encode().hex()
_X = random.Random(777)
def xr(a, b): return _X.uniform(a, b)
def xi(a, b): return _X.randint(a, b)
xt_fixed = []
# Kalender/Datum: Monats-/Jahreswechsel, Wochentag-Umbruch
for (y, m, dd) in [(2024,12,31),(2025,1,1),(2024,2,29),(2023,2,28),(2024,3,1),(2024,1,1),(2023,12,31),(2024,6,15),(2024,6,16),(2024,6,17)]:
    xt_fixed.append(f"bdate {y} {m} {dd} 2024 6 15")
    xt_fixed.append(f"bdate 2024 6 15 {y} {m} {dd}")
# Wrap-Clock: Tageswechsel, innerhalb 2 s, Rueckschritt >12 h, Reset
D0 = "2024 3 10 23 59 0"
xt_fixed += [
 "wrapclock " + " ".join([h(86390.0),"2024","3","10","23","59","50", h(10.0),"2024","3","11","0","0","10", h(20.0),"2024","3","11","0","0","20"]),
 "wrapclock " + " ".join([h(1000.0),"2024","3","10","0","16","40", h(999.0),"2024","3","10","0","16","39", h(1001.0),"2024","3","10","0","16","41"]),
 "wrapclock " + " ".join([h(80000.0),"2024","3","10","22","13","20", h(10000.0),"2024","3","10","2","46","40", h(10001.0),"2024","3","10","2","46","41"]),
 "wrapclock " + " ".join([h(86399.0),"2024","3","10","23","59","59", h(0.5),"2024","3","11","0","0","0", h(86399.0),"2024","3","11","23","59","59"]),
 "wrapclock " + " ".join([h(0.0),"2024","3","10","0","0","0", h(0.0),"2024","3","10","0","0","0", h(0.0),"1","1","1","0","0","0"]),
 "wrapclock " + " ".join([h(86390.0),"1","1","1","23","59","50", h(10.0),"2024","3","11","0","0","10", h(20.0),"2024","3","11","0","0","20"]),
 "wrapclock " + " ".join([h(86390.0),"2024","3","10","23","59","50", h(10.0),"1","1","1","0","0","10", h(20.0),"2024","3","11","0","0","20"]),
]
xt_fixed += ["coeff " + dargs(20.0, 20.0, 20.0, -1.0, -2.0, -3.0, 25.0, -2.0),
             "coeff " + dargs(20.0, 20.0, 40.0, -1.0, -2.0, -3.0, 20.0, -2.0),
             "coeff " + dargs(20.0, 30.0, 30.0, -1.0, -2.0, -3.0, 20.0, -2.0)]
xt_fixed += ["xt uidx 0", "xt uidx 28", "xt uidx 13"]
xt_fixed += ["gpsclock " + dargs(100.0, 101.0) + " " + h(5.0), "gpsclock " + dargs(100.0, 104.9) + " " + h(5.0),
             "gpsclock " + dargs(100.0, 99.0) + " " + h(5.0)]
# CuSonde: Randfaelle der Messung
def meas(alt1, agl1, t1, h1, alt2, agl2, t2, h2, fl, ta, ha):
    return "cusondemeas " + " ".join(h(x) for x in [alt1,agl1,t1,h1,alt2,agl2,t2,h2]) + f" {fl} {ta} {ha}"
xt_fixed += [meas(500,100,290,50,600,200,288,60,0,1,1), meas(500,100,290,50,600,200,288,60,1,0,1),
             meas(500,100,290,50,-1,200,288,60,1,1,1), meas(1e6,100,290,50,2e6,200,288,60,1,1,1),
             meas(500,100,290,50,5000,200,288,60,1,1,0), meas(500,100,290,50,2e5,200,288,60,1,1,1)]
for f0 in (0,1):
  for f1 in (0,1):
    for d0 in (0,1):
      for d1 in (0,1):
        for fc in (298.15, 301.0, 320.0):
          xt_fixed.append(f"xt cus3 {f0} {f1} {d0} {d1} " + dargs(285.0, 284.5, 60.0, fc))
          xt_fixed.append(f"xt cus3 {f0} {f1} {d0} {d1} " + dargs(285.0, 285.0 - 0.98 - 0.0001, 60.0, fc))
          xt_fixed.append(f"xt cus3 {f0} {f1} {d0} {d1} " + dargs(290.0, 280.0, 90.0, fc))
          xt_fixed.append(f"xt cus3 {f0} {f1} {d0} {d1} " + dargs(280.0, 290.0, 20.0, fc))
xt_fixed.append("xt cus3 1 1 1 1 " + dargs(298.15, 297.17, 50.0, 310.0))
# Polar-Parser: Abbruch bei jedem Feld, Sonderwerte
PP = ["", "1", "1,", "1,2", "1,2,3", "1,2,3,4,5", "1,2,3,4,5,6", "1,2,3,4,5,6,7", "1,2,3,4,5,6,7,8", "1,2,3,4,5,6,7,8,9",
      "1,2,3,4,5,6,7,8,9,10", "1,2,3,4,5,6,7,8,9,10,11", "1,2,3,4,5,6,7,8,9,10x", "*1,2,3,4,5,6,7,8,9,10",
      "inf,2,3,4,5,6,7,8,9,10", "-inf,2,3,4,5,6,7,8,9,10", "infinity,2,3,4,5,6,7,8,9,10", "INF,nan,-nan,+nan,1,2,3,4,5,6",
      "nan,2,3,4,5,6,7,8,9,10", "nan(abc),2,3,4,5,6,7,8,9,10", "nan(abc,2,3", "nan(,2,3", "nan(1_a),2,3,4,5,6,7,8,9,10",
      "1e5,1e-3,1E+2,1e,1e+,1e-,.5,5.,-.,+.5e1,3,4", "abc,2,3", "in,2,3", "infx,2,3", "-,2,3", "+,2,3", ".,2,3,4,5,6",
      "  1 ,2,3,4,5,6,7,8,9,10", "\t1,\n2,\r3,\x0b4,\x0c5,6,7,8,9,10", " 250.0 , 100 , 80 , -0.7 , 100 , -0.9 , 160 , -2.1 , 10 , 200",
      "1e400,2,3,4,5,6,7,8,9,10", "1e-400,2,3,4,5,6,7,8,9,10", "123456789012345678901234567890,2,3,4,5,6,7,8,9,10",
      "0.0000000000000000000000000001,2,3,4,5,6,7,8,9,10", "1,2,3,4,5,6,7,8,9,10,", "1,2,3,4,5,6,7,8,9,10 ",
      "300,100,80,-0.7,100,-0.9,160,-2.1,10,200", "0,0,0,0,0,0,0,0,0,0", "1,2,3,4,5,6,7,8,9,", "1,2,3,4,5,6,7,,9,10",
      "-1.5e3,+2,3,4,5,6,7,8,9,10", "1.e2,2,3,4,5,6,7,8,9,10", "1e2e3,2,3,4,5,6,7,8,9,10"]
for t_ in PP:
    xt_fixed.append("polarparsex " + (hx(t_) if t_ else "00")) if False else None
    xt_fixed.append("polarparsex " + (hx(t_) if t_ else "20"))
    xt_fixed.append("polargluex " + (hx(t_) if t_ else "20"))
# Polar-Profil und Datei
GOOD = "346,185,80,-0.59,115,-0.76,173,-2.0,10.5,190"
BAD = "1,2,3,4,5,6,7,8,9,10"
for pol, ex, exid, some in [(GOOD,1,1,1),(BAD,1,0,1),(BAD,0,1,1),(BAD,0,0,1),("",1,1,1),("",0,0,1),(GOOD,0,0,0),("*x",1,0,1),(GOOD,0,0,1)]:
    xt_fixed.append(f"xt profile {hx(pol) if pol else '20'} {ex} {exid} {some}")
for content in [GOOD, "*kommentar\n" + GOOD + "\n", "# x\r\n" + BAD + "\r\n" + GOOD, "", "nix\nnoch nix", GOOD + "\n" + BAD, BAD + "\n"]:
    xt_fixed.append("xt polfile " + (hx(content) if content else "20"))
# Zeitformate
for fmt in ["%Y-%m-%d", "%y%%", "%w", "%H%M%S", "%d.%m.%y %H:%M", "100%%", "%%%Y", "ab"]:
    for t_ in [0, 1709230000, 2147483647, 951782400, 86399]:
        xt_fixed.append(f"xt tsf {hx(fmt)} {t_}")
xt_fixed.append("xt clk"); xt_fixed.append("xt pc 1000")
xt_fixed += ["xt ug " + str(g) for g in range(12)]
xt_rand = []
for _ in range(max(50, N // 4)):
    l = xi(-200000, 200000)
    xt_rand.append(f"xt btsm {l}")
    xt_rand.append(f"xt rtsm {l} {xi(0,1439)} " + h(xr(-200000.0, 200000.0)))
    def nd(): return (xi(1975, 2035), xi(1, 12), xi(1, 28))
    xt_rand.append(f"xt bdtx {' '.join(map(str, nd()))} " + " ".join(str(x) for x in list(nd()) + list(btime())) + " " + " ".join(str(x) for x in list(nd()) + list(btime())))
    xt_rand.append("xt temp2 " + h(xr(200.0, 400.0)) + " " + h(xr(100.0, 400.0)))
    xt_rand.append("xt pres2 " + h(xr(900.0, 1100.0)) + " " + h(xr(900.0, 1100.0)))
    xt_rand.append("xt pres2 " + h(1013.25) + " " + h(1013.25))
    xt_rand.append("xt pc " + str(xi(1, 1000000000)))

# Rest-Luecken (covb): Wochentag, Sprachdetektor, Systemuhr vor 1970, Unix-Zeit negativ, wrapclock-Sonderfolgen, CuSonde-Folgen
for (y, m, dd) in [(2024,12,31),(2024,2,29),(2023,3,1),(2024,6,15),(2025,1,1)]:
    for dow in [0, 3, 5, 6]:
        xt_fixed.append(f"xt incd {y} {m} {dd} {dow}")
xt_fixed.append("xt ug2")
for us in [0, 1500000, -1500000, -1, 1709230000123456, -86400000000, -2000000000000000]:
    xt_fixed.append(f"xt sysclk {us}")
for t_ in [-1, -86400, -62167219200, -62167219201, -62200000000, -63000000000, 253402300800]:
    xt_fixed.append(f"xt fut {t_}")
for fmt in ["%q", "ab%", "%Q%Y", "%5", "%-"]:
    for t_ in [0, 1709230000]:
        xt_fixed.append(f"xt tsf {hx(fmt)} {t_}")
fixed += [
 "wrapclock " + " ".join([h(86350.0),"2024","3","10","23","59","10", h(86380.0),"2024","3","11","23","59","40", h(86390.0),"2024","3","11","23","59","50"]),
 "wrapclock " + " ".join([h(5000.0),"2024","3","10","1","23","20", h(5001.0),"0","0","0","1","23","21", h(5002.0),"2024","3","9","1","23","22"]),
 "wrapclock " + " ".join([h(5000.0),"2024","3","10","1","23","20", h(5001.0),"0","0","0","1","23","21", h(5002.0),"2024","3","11","1","23","22"]),
]
for _l in ['xt cusseq 3 406f400000000000 4059000000000000 4072200000000000 404e000000000000 1 1 1 4075e00000000000 4059000000000000 4072200000000000 404e000000000000 1 1 1 407c200000000000 4059000000000000 4072106a7ef9db23 404de155f68d0d40 1 1 1', 'xt cusseq 3 406f400000000000 4059000000000000 4072200000000000 404e000000000000 1 1 0 4075e00000000000 4059000000000000 4072200000000000 404e000000000000 1 1 0 407c200000000000 4059000000000000 4072106a7ef9db23 404e000000000000 1 1 0']:
    xt_fixed.append(_l)
fixed.append("wrapclock " + " ".join([h(5000.0),"2024","3","10","1","23","20", h(4000.0),"2024","3","10","1","6","40", h(4001.0),"2024","3","10","1","6","41"]))

def cusseq(n):
    alt = xi(0, 6) * 100 + 50
    toks = [str(n)]
    for _ in range(n):
        alt = max(0, alt + _X.choice([100, 100, 100, -100, -100, 0, 200, -200, 300, 50]))
        t = 288.0 - 0.0065 * alt + xr(-3.0, 3.0)
        toks += [h(float(alt)), h(xr(0.0, 800.0)), h(t), h(xr(5.0, 100.0)),
                 str(_X.choice([1,1,1,1,0])), str(_X.choice([1,1,1,1,0])), str(_X.choice([1,1,0]))]
    return "xt cusseq " + " ".join(toks)
for _ in range(max(300, N // 2)):
    xt_rand.append(cusseq(xi(2, 14)))

print("\n".join(fixed + xt_fixed + out + xt_rand))
