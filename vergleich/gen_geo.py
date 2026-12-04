#!/usr/bin/env python3
# Erzeugt Testeingaben (Zufall + Grenzfaelle) fuer drv_geo. Aufruf: gen_geo.py [anzahl] > eingaben.txt
import random, struct, math, sys
random.seed(42); N=int(sys.argv[1]) if len(sys.argv)>1 else 2000
h=lambda x: struct.pack('>d',x).hex()
i=lambda x: str(x)

def pt():
    lat = random.uniform(-math.pi/2+0.1, math.pi/2-0.1)
    lon = random.uniform(-math.pi+0.1, math.pi-0.1)
    return lon, lat

def fpt():
    return random.randint(-20000, 20000), random.randint(-20000, 20000)

def dist():
    return random.choice([1.0, 1000.0, 100000.0, 5000000.0, 10000000.0]) if random.random()<0.2 else random.uniform(10.0, 2000000.0)

def bounds():
    la = random.uniform(-1.0, 1.0); dl = random.uniform(0.01, 0.5)
    lo = random.uniform(-2.5, 2.5); dn = random.uniform(0.01, 0.5)
    return la+dl, lo+dn, la-dl, lo-dn

def poly(n):
    return [(random.uniform(-0.8,0.8), random.uniform(-0.8,0.8)) for _ in range(n)]

def flatpoly(n):
    return [(random.randint(-5000,5000), random.randint(-5000,5000)) for _ in range(n)]

def nearanti(a, b):
    # fast antipodal: Vincenty konvergiert im Original nicht (assert / uninitialisiert)
    c = math.sin(a[1])*math.sin(b[1]) + math.cos(a[1])*math.cos(b[1])*math.cos(b[0]-a[0])
    return c < -0.95

def ptargs(p):
    return f"{h(p[0])} {h(p[1])}"

def fptargs(p):
    return f"{i(p[0])} {i(p[1])}"

def bargs(b):
    return " ".join(h(x) for x in b)

out=[]

for _ in range(N):
    lon1, lat1 = pt()
    lon2, lat2 = pt()
    while abs(lon1 - lon2) < 1e-4 and abs(lat1 - lat2) < 1e-4:
        lon2, lat2 = pt()
    while abs(abs(lon2 - lon1) - math.pi) < 0.1 and abs(lat1 + lat2) < 0.1:
        lon2, lat2 = pt()
    lon3, lat3 = pt()
    d = dist()
    ang = random.uniform(-math.pi, math.pi)

    out.append(f"distance {h(lon1)} {h(lat1)} {h(lon2)} {h(lat2)}")
    out.append(f"bearing {h(lon1)} {h(lat1)} {h(lon2)} {h(lat2)}")
    out.append(f"distancebearing {h(lon1)} {h(lat1)} {h(lon2)} {h(lat2)}")
    out.append(f"distances {h(lon1)} {h(lat1)} {h(lon2)} {h(lat2)}")
    out.append(f"bearings {h(lon1)} {h(lat1)} {h(lon2)} {h(lat2)}")
    out.append(f"intermediatepoint {h(lon1)} {h(lat1)} {h(lon2)} {h(lat2)} {h(d)}")
    out.append(f"middle {h(lon1)} {h(lat1)} {h(lon2)} {h(lat2)}")
    out.append(f"findlatlong {h(lon1)} {h(lat1)} {h(ang)} {h(d)}")
    out.append(f"projecteddistance {h(lon1)} {h(lat1)} {h(lon2)} {h(lat2)} {h(lon3)} {h(lat3)}")
    out.append(f"doubledistance {h(lon1)} {h(lat1)} {h(lon2)} {h(lat2)} {h(lon3)} {h(lat3)}")
    out.append(f"faisphere_dist_to_angle {h(d)}")
    out.append(f"faisphere_angle_to_dist {h(ang)}")

    b = bounds(); b2 = bounds(); p = pt(); p2 = pt()
    while nearanti(p, p2): p2 = pt()
    p3g = pt()
    while nearanti(p, p3g) or nearanti(p2, p3g): p3g = pt()
    out.append(f"geoid {ptargs(p)}")
    out.append(f"utmfromgeo {ptargs(p)}")
    out.append("utmto " + " ".join([i(random.randint(1,60)), i(random.choice(range(67,89))), h(random.uniform(0,1000000)), h(random.uniform(0,10000000))]))
    out.append(f"geovector {ptargs(p)} {ptargs(p2)}")
    out.append(f"speedvector {h(ang)} {h(random.uniform(-100.0,100.0))}")
    out.append(f"speedvectorbn {h(ang)} {h(random.uniform(0.0,100.0))}")
    out.append(f"geobounds {bargs(b)}")
    out.append(f"geoboundsextend {bargs(b)} {ptargs(p)} {bargs(b2)}")
    out.append(f"quadbounds {ptargs(p)} {ptargs(p2)} {ptargs(pt())} {ptargs(pt())}")
    out.append(f"geoclipline {bargs(b)} {ptargs(p)} {ptargs(p2)}")
    pp = poly(4)
    out.append(f"geoclippoly {bargs(b)} 4 " + " ".join(ptargs(q) for q in pp))
    f1, f2, ep = pt(), pt(), pt()
    out.append(f"geoellipse {ptargs(f1)} {ptargs(f2)} {ptargs(ep)} {h(random.uniform(0,1))} {ptargs(p)}")
    a, c = fpt(), fpt(); t = random.uniform(-1.0, 2.0)
    out.append(f"flatgeopoint {fptargs(a)} {fptargs(c)} {h(t)}")
    out.append(f"aflatgeopoint {i(a[0])} {i(a[1])} 120 {i(c[0])} {i(c[1])} 90")
    out.append(f"flatpoint {fptargs(a)} {fptargs(c)} {h(ang)}")
    out.append(f"flatline {fptargs(a)} {fptargs(c)} {h(random.uniform(1,1000))} {fptargs(a)} {h(ang)}")
    ray2 = fpt()
    out.append(f"flatray {fptargs(a)} {fptargs(c)} {h(t)} {fptargs(ray2)} {fptargs(fpt())}")
    ef1, ef2, eap = fpt(), fpt(), fpt()
    out.append(f"flatellipse {fptargs(ef1)} {fptargs(ef2)} {fptargs(eap)} {h(random.uniform(0,1))} {fptargs(ray2)}")
    bb2 = fpt(); off = fpt(); ray3 = fpt()
    out.append("flatbbox " + fptargs((min(a[0],c[0]), min(a[1],c[1]))) + " " + fptargs((max(a[0],c[0]), max(a[1],c[1]))) + " " + fptargs(ray2) + " " + fptargs(off) + " " + fptargs(ray3) + " " + fptargs((a[0],c[1])) + " " + fptargs((c[0],a[1])) + " " + fptargs(bb2))
    out.append(f"flatprojection {ptargs(p)} {ptargs(p2)} {h(dist())} {h(0.01)} {h(0.01)}")
    out.append(f"taskprojection {bargs(b)} {ptargs(p)} {ptargs(p2)}")
    gp = poly(6)
    out.append("graham 6 " + " ".join(ptargs(q) for q in gp) + " " + h(-1.0))
    out.append("polygongeo 4 " + " ".join(ptargs(q) for q in pp) + " " + ptargs(p))
    fpoly = flatpoly(4)
    out.append("polygonflat 4 " + " ".join(fptargs(q) for q in fpoly) + " " + fptargs(a))
    center = (random.uniform(-0.05, 0.05), random.uniform(-0.05, 0.05))
    loc = (center[0] + random.uniform(-0.01, 0.01), center[1] + random.uniform(-0.01, 0.01))
    out.append(f"searchpoint {ptargs(center)} {ptargs(loc)} {fptargs(a)}")
    sv = [(center[0] + random.uniform(-0.01, 0.01), center[1] + random.uniform(-0.01, 0.01)) for _ in range(5)]
    gq = (center[0] + random.uniform(-0.01, 0.01), center[1] + random.uniform(-0.01, 0.01))
    out.append("searchpointvector " + ptargs(center) + " 5 " + " ".join(ptargs(q) for q in sv) + " " + fptargs(a) + " " + ptargs(gq) + " " + fptargs(c) + " " + fptargs(ray2))
    out.append(f"distancememento {ptargs(p)} {ptargs(p2)} {ptargs(p3g)}")
    out.append(f"geovectormemento {ptargs(p)} {ptargs(p2)} {ptargs(p3g)}")

    # --- covc: neue Befehle gx* ---
    pa, pb, pc = pt(), pt(), pt()
    out.append(f"gxs {ptargs(pa)} {ptargs(pb)} {h(ang)} {h(d)} {ptargs(pc)}")
    out.append(f"gxs {ptargs(pa)} {ptargs(pa)} {h(ang)} 0 {ptargs(pb)}")
    out.append(f"gxs {ptargs(pa)} {ptargs(pb)} {h(ang)} {h(d)} {ptargs(pa)}")
    out.append(f"gxs {ptargs(pa)} {ptargs(pb)} {h(ang)} {h(d)} {ptargs(pb)}")
    out.append(f"gxgp {ptargs(pa)} {ptargs(pb)} {h(random.uniform(-1.5,2.5))} {ptargs(pc)} {ptargs(pt())}")
    out.append(f"gxgp {ptargs(pa)} {ptargs(pb)} {h(random.uniform(0,1))} {ptargs(pc)} {h(random.uniform(-7,7))} {h(random.uniform(-4,4))}")
    fa = fpt(); fb = fpt(); fc = fpt(); fd = fpt(); fe = fpt(); ff = fpt(); fg = fpt()
    out.append(f"gxflat {fa[0]} {fa[1]} {fb[0]} {fb[1]} {h(random.choice([0.0,0.5,-2.0,3.0]))} {fc[0]} {fc[1]} {fd[0]} {fd[1]} {fe[0]} {fe[1]} {ff[0]} {ff[1]} {fg[0]} {fg[1]} {random.randint(0,500)} {random.randint(0,500)}")
    fp1 = fpt()
    out.append(f"gxflat {fa[0]} {fa[1]} {fa[0]} {fa[1]} {h(1.0)} {fp1[0]} {fp1[1]} {fp1[0]} {fp1[1]} {fp1[0]} {fp1[1]} {fp1[0]} {fp1[1]} {fp1[0]} {fp1[1]} {fp1[0]} {fp1[1]} {random.randint(0,5)} {random.randint(0,5)}")
    nb = random.randint(1,6); bp = [fpt() for _ in range(nb)]
    out.append(f"gxbbox {nb} " + " ".join(fptargs(q) for q in bp) + f" {fptargs(fpt())} {fptargs(fpt())}")
    out.append(f"gxbbox {nb} " + " ".join(fptargs(q) for q in bp) + f" {bp[0][0]-5} {bp[0][1]-5} {bp[0][0]+5} {bp[0][1]-5}")
    out.append(f"gxbbox {nb} " + " ".join(fptargs(q) for q in bp) + f" {bp[0][0]-5} {bp[0][1]-5} {bp[0][0]-5} {bp[0][1]+5}")
    out.append(f"gxbbox {nb} " + " ".join(fptargs(q) for q in bp) + f" {bp[0][0]+30000} {bp[0][1]} {bp[0][0]+30000} {bp[0][1]+1}")
    out.append(f"gxproj {ptargs(pa)} {ptargs(pb)}")
    out.append(f"gxtp {ptargs(pa)} {ptargs(pb)}")
    ns = random.randint(0,7)
    c0 = (random.uniform(-2.5,2.5), random.uniform(-1.0,1.0))
    polyp = [(c0[0]+random.uniform(-0.01,0.01), c0[1]+random.uniform(-0.01,0.01)) for _ in range(ns)]
    sm = lambda: (random.randint(-6000,6000), random.randint(-6000,6000))
    gq = (c0[0]+random.uniform(-0.01,0.01), c0[1]+random.uniform(-0.01,0.01))
    out.append(f"gxspv {ptargs(c0)} {ns} " + " ".join(ptargs(q) for q in polyp) + f" {fptargs(sm())} {ptargs(gq)} {fptargs(sm())} {fptargs(sm())} {random.randint(3,8)} {random.randint(0,20)}")
    out.append(f"gxsp {ptargs(pa)} {ptargs(pb)}")
    out.append(f"gxgv {h(random.uniform(-7,7))} {h(random.choice([0.0,1.0,25.0]))}")
    out.append(f"gxmem {ptargs(pa)} {ptargs(pb)}")
    b1 = bounds(); b2 = bounds()
    out.append(f"gxbounds {bargs(b1)} {bargs(b2)}")
    out.append(f"gxbounds {bargs((b1[2],b1[1],b1[0],b1[3]))} {bargs(b2)}")
    out.append(f"gxbounds {bargs((b1[0],b1[3],b1[2],b1[1]))} {bargs(b2)}")
    out.append(f"gxbounds {bargs((0.5,math.pi,-0.5,-math.pi))} {bargs(b2)}")
    out.append(f"gxbounds {bargs((0.5,-3.0,-0.5,3.0))} {bargs(b2)}")

    ov1 = [fpt() for _ in range(random.randint(1,3))]
    ov2 = [(q[0]+random.randint(-30000,30000), q[1]+random.randint(-30000,30000)) for q in ov1]
    out.append(f"gxover {len(ov1)} " + " ".join(fptargs(q) for q in ov1) + f" {len(ov2)} " + " ".join(fptargs(q) for q in ov2))
    xs = [q[0] for q in ov1]; ys = [q[1] for q in ov1]
    for dx, dy in [(max(xs)+5,0),(min(xs)-5-100,0),(0,max(ys)+5),(0,min(ys)-5-100)]:
        out.append(f"gxover {len(ov1)} " + " ".join(fptargs(q) for q in ov1) + f" 2 {min(xs)-50+dx} {min(ys)-50+dy} {min(xs)+50+dx} {min(ys)+50+dy}")
    out.append(f"gxext {bargs(b1)} {ptargs(pa)}")
    out.append(f"gxext {bargs(b1)} {ptargs((b1[3]-0.2, b1[2]-0.2))}")
    ng = random.randint(0,8)
    gl = random.uniform(-1,1)
    gpts = [(random.choice([gl, gl, random.uniform(-0.3,0.3)]), random.choice([random.uniform(-0.3,0.3), 0.1, 0.2])) for _ in range(ng)]
    out.append(f"gxgraham {ng} " + " ".join(ptargs(q) for q in gpts) + f" {h(random.choice([-1.0,0.0,0.5,2.0]))}")
    ng2 = random.randint(3,10)
    gpts2 = [(random.uniform(-0.3,0.3), random.uniform(-0.3,0.3)) for _ in range(ng2)]
    out.append(f"gxgraham {ng2} " + " ".join(ptargs(q) for q in gpts2) + f" {h(random.choice([-1.0,0.0,1e-4]))}")
    out.append(f"gxsv0")
    out.append(f"geoid {h(random.uniform(-3.14,3.14))} {h(random.uniform(-math.pi/2,-1.55))}")
    out.append(f"geoid {h(random.uniform(-3.14,3.14))} {h(random.uniform(1.55,math.pi/2))}")
    out.append(f"utmfromgeo {h(random.uniform(-3.1,3.1))} {h(random.uniform(1.5,1.5707))}")
    out.append(f"utmfromgeo {h(random.uniform(-3.1,3.1))} {h(random.uniform(1.46,1.5))}")
    out.append(f"findlatlong {ptargs(pa)} {h(ang)} {h(0.0)}")
    out.append(f"intermediatepoint {ptargs(pa)} {ptargs(pa)} {h(-random.uniform(1,100))}")
    out.append(f"intermediatepoint {ptargs(pa)} {ptargs(pb)} {h(-random.uniform(1,100))}")
    out.append(f"gxgp {ptargs(pa)} {ptargs(pb)} {h(0.5)} {ptargs(pa)} {ptargs(pt())}")
    out.append(f"gxgp {ptargs(pa)} {ptargs(pb)} {h(0.5)} {ptargs(pb)} {ptargs(pt())}")
    out.append(f"gxgp {ptargs(pa)} {ptargs(pa)} {h(0.5)} {ptargs(pb)} {ptargs(pt())}")

    out.append(f"utmfromgeo {h(random.uniform(-3.1,3.1))} {h(random.uniform(1.7,3.0))}")
    out.append(f"geoid {h(random.uniform(-3.14,3.14))} {h(random.uniform(1.7,3.0))}")
    out.append(f"doubledistance {ptargs(pa)} {ptargs(pa)} {ptargs(pb)}")
    out.append(f"doubledistance {ptargs(pa)} {ptargs(pb)} {ptargs(pa)}")
    out.append(f"doubledistance {ptargs(pa)} {ptargs(pb)} {ptargs(pb)}")
    for sc in (1.0, 1e3, 1e8, 1e13):
        e = random.choice([-1.0, 1.0])*sc
        pn = (pa[0] + 0.0, math.nextafter(pa[1], 2.0 if e>0 else -2.0))
        pm = (math.nextafter(pa[0], 4.0 if e>0 else -4.0), pa[1])
        out.append(f"intermediatepoint {ptargs(pa)} {ptargs(pn)} {h(-random.uniform(1,100))}")
        out.append(f"intermediatepoint {ptargs(pa)} {ptargs(pm)} {h(-random.uniform(1,100))}")
        pk = (pa[0] + 1e-9*sc/1e13*1e4, pa[1])
        out.append(f"intermediatepoint {ptargs(pa)} {ptargs(pk)} {h(-random.uniform(1,100))}")
        out.append(f"middle {ptargs(pa)} {ptargs(pn)}")

    out.append(f"utmfromgeo {h(random.uniform(0.0524,0.2094))} {h(random.uniform(0.9774,1.1170))}")
    out.append(f"utmfromgeo {h(random.uniform(0.0,0.76))} {h(random.uniform(1.2566,1.4660))}")
    out.append(f"utmfromgeo {h(random.uniform(0.76,3.1))} {h(random.uniform(1.2566,1.4660))}")

    out.append(f"gxsn {ptargs(pa)} {ptargs(pb)}")
    out.append(f"gxsn {ptargs(pa)} {ptargs(pa)}")

fixed = [
    "geoid " + ptargs((0.0, 0.0)),
    "geoid " + ptargs((math.pi, math.pi/2)),
    "geoid " + ptargs((-math.pi, -math.pi/2)),
    "utmfromgeo " + ptargs((-math.pi, -80.0*math.pi/180)),
    "utmfromgeo " + ptargs((0.0, 0.0)),
    "utmfromgeo " + ptargs((math.pi, 84.0*math.pi/180)),
    "utmto 1 67 500000 0",
    "utmto 31 78 500000 1000000",
    "utmto 60 88 1000000 9999999",
    "geovector " + ptargs((0.0,0.0)) + " " + ptargs((0.0,0.0)),
    "geovector " + ptargs((0.0,0.0)) + " " + ptargs((0.0,math.pi/2)),
    "geovector " + ptargs((math.pi-0.1,0.1)) + " " + ptargs((-math.pi+0.1,-0.1)),
    "speedvector " + h(0.0) + " " + h(0.0),
    "speedvector " + h(3.0) + " " + h(4.0),
    "speedvectorbn " + h(0.0) + " " + h(0.0),
    "geobounds " + h(0.5) + " " + h(0.4) + " " + h(-0.5) + " " + h(-0.4),
    "geobounds " + h(1.5) + " " + h(1.4) + " " + h(1.5) + " " + h(1.4),
    "geoboundsextend " + h(0.5) + " " + h(0.4) + " " + h(-0.5) + " " + h(-0.4) + " " + ptargs((0.6,0.5)) + " " + h(0.2) + " " + h(0.1) + " " + h(-0.2) + " " + h(-0.1),
    "quadbounds " + ptargs((-0.1,0.1)) + " " + ptargs((0.1,0.1)) + " " + ptargs((0.1,-0.1)) + " " + ptargs((-0.1,-0.1)),
    "geoclipline " + h(0.5) + " " + h(0.4) + " " + h(-0.5) + " " + h(-0.4) + " " + ptargs((-1.0,0.0)) + " " + ptargs((1.0,0.0)),
    "geoclipline " + h(0.5) + " " + h(0.4) + " " + h(-0.5) + " " + h(-0.4) + " " + ptargs((0.0,0.0)) + " " + ptargs((0.0,0.0)),
    "geoclippoly " + h(0.5) + " " + h(0.4) + " " + h(-0.5) + " " + h(-0.4) + " 4 " + " ".join(ptargs(q) for q in [(-0.2,0.2),(0.2,0.2),(0.2,-0.2),(-0.2,-0.2)]),
    "geoclippoly " + h(0.5) + " " + h(0.4) + " " + h(-0.5) + " " + h(-0.4) + " 0",
    "geoellipse " + ptargs((-0.1,0.0)) + " " + ptargs((0.1,0.0)) + " " + ptargs((0.0,0.2)) + " " + h(0.25) + " " + ptargs((0.0,0.1)),
    "flatgeopoint 0 0 0 0 " + h(0.5),
    "flatgeopoint 100 200 300 400 " + h(0.25),
    "aflatgeopoint 1004 2006 120 -3004 -4006 90",
    "flatpoint 0 0 3 4 " + h(0.0),
    "flatline 0 0 100 0 " + h(50.0) + " 0 0 " + h(math.pi/2),
    "flatray 0 0 10 0 " + h(0.5) + " 0 0 0 10",
    "flatray 0 0 0 0 " + h(0.5) + " 0 0 0 10",
    "flatellipse 0 0 100 0 50 50 " + h(0.3) + " 50 0",
    "flatbbox 0 0 100 100 50 50 10 10 400 0 0 100 0 0 100 100",
    "flatprojection " + ptargs((0.0,0.0)) + " " + ptargs((0.01,0.01)) + " " + h(1000.0) + " " + h(0.01) + " " + h(0.01),
    "taskprojection " + h(0.5) + " " + h(0.4) + " " + h(-0.5) + " " + h(-0.4) + " " + ptargs((0.0,0.0)) + " " + ptargs((0.1,0.1)),
    "graham 3 " + " ".join(ptargs(q) for q in [(-0.2,0.0),(0.2,0.0),(0.0,0.3)]) + " " + h(-1.0),
    "graham 3 " + " ".join(ptargs(q) for q in [(0.0,0.0),(0.0,0.0),(0.0,0.0)]) + " " + h(-1.0),
    "graham 0 " + h(-1.0),
    "polygongeo 3 " + " ".join(ptargs(q) for q in [(-0.2,0.0),(0.2,0.0),(0.0,0.3)]) + " " + ptargs((0.0,0.1)),
    "polygongeo 0 " + ptargs((0.0,0.0)),
    "polygonflat 3 0 0 100 0 50 50 50 10",
    "polygonflat 1 0 0 1 1",
    "searchpoint " + ptargs((0.0,0.0)) + " " + ptargs((0.01,0.01)) + " 100 100",
    "searchpointvector " + ptargs((0.0,0.0)) + " 3 " + " ".join(ptargs(q) for q in [(-0.2,0.0),(0.2,0.0),(0.0,0.3)]) + " 0 0 " + ptargs((0.0,0.1)) + " 100 100 -100 -100",
    "distancememento " + ptargs((0.0,0.0)) + " " + ptargs((0.0,0.0)) + " " + ptargs((0.1,0.0)),
    "geovectormemento " + ptargs((0.0,0.0)) + " " + ptargs((0.0,0.0)) + " " + ptargs((0.1,0.0)),
]

# Welle covb: Abdeckungsluecken (covx)
def _gp(): return pt()
for _ in range(max(300, N//4)):
    out.append(f"covx gp {ptargs(pt())} {ptargs(pt())} {h(random.uniform(-1,2))}")
    out.append(f"covx sm {ptargs(pt())} {ptargs(pt())} {ptargs(pt())} {h(random.uniform(-6,6))} {h(random.choice([1.0,1000.0,random.uniform(10,2e6)]))}")
    c0=pt(); c1=(c0[0]+random.uniform(-.2,.2), c0[1]+random.uniform(-.2,.2))
    out.append(f"covx sm {ptargs(c0)} {ptargs(c0)} {ptargs(c1)} {h(1.0)} {h(5000.0)}")
    xs=[random.choice([0.0,5.0,-3.0,100.0,random.uniform(-500,500)]) for _ in range(8)]
    out.append("covx fl "+" ".join(h(float(x)) for x in xs))
    ll=fpt(); ur=(ll[0]+random.randint(1,5000), ll[1]+random.randint(1,5000))
    mode=random.randint(0,3)
    if mode==0: p0=(ll[0]-random.randint(1,100), random.randint(ll[1]-100, ur[1]+100)); p1=(random.randint(ll[0],ur[0]), random.randint(ll[1],ur[1]))
    elif mode==1: p0=(ur[0]+random.randint(1,100), random.randint(ll[1]-100, ur[1]+100)); p1=(ll[0], ll[1])
    elif mode==2: p0=(random.randint(ll[0],ur[0]), ll[1]-random.randint(1,100)); p1=(random.randint(ll[0]-50,ur[0]+50), ur[1]+random.randint(1,50))
    else: p0=(random.randint(ll[0],ur[0]), ur[1]+random.randint(1,100)); p1=(random.randint(ll[0]-50,ur[0]+50), ll[1]-random.randint(1,50))
    out.append(f"covx bb {fptargs(ll)} {fptargs(ur)} {fptargs(p0)} {fptargs(p1)}")
    cc=pt(); n=random.randint(5,14)
    pts=[(cc[0]+random.uniform(-0.01,0.01), cc[1]+random.uniform(-0.01,0.01)) for _ in range(n)]
    out.append(f"covx thin {ptargs(cc)} {n} {n-random.randint(0,2) if random.random()<0.5 else n} {h(random.choice([-1.0,1e-8,1e-4,1e-2]))} "+" ".join(ptargs(q) for q in pts))
    b1=pt(); out.append(f"covx gb {ptargs(b1)} {ptargs((b1[0]+random.uniform(0,0.3), b1[1]+random.uniform(0,0.3)))} {ptargs((b1[0]+random.uniform(-0.1,0.2), b1[1]+random.uniform(-0.1,0.2)))} {ptargs((b1[0]+random.uniform(0,0.1), b1[1]+random.uniform(0,0.1)))}")

for _ in range(max(300, N//4)):
    q0=pt()
    q1=(q0[0]+random.uniform(-0.3,0.3), max(-1.4,min(1.4,q0[1]+random.uniform(-0.3,0.3))))  # nah: int-Ueberlauf im Flachraum ist in C++ UB
    out.append(f"covx deg {ptargs(q0)} {ptargs(q1)} {h(random.uniform(0,1))} {h(random.uniform(-6,6))} {h(random.choice([1e-9,1e-5,1e-3,1e-2]))}")
    A1=fpt(); A2=(A1[0]+random.randint(1,300), A1[1]+random.randint(1,300)); off=random.randint(301,900)
    cc2=pt(); out.append(f"covx circ {ptargs(cc2)} {random.randint(1,6)} "+" ".join(ptargs((cc2[0]+random.uniform(-.1,.1),cc2[1]+random.uniform(-.1,.1))) for _ in range(6)))
    ll2=fpt(); ur2=(ll2[0]+random.randint(1,500), ll2[1]+random.randint(1,500)); ax=random.choice([0,1])
    if ax==0:
        px=random.choice([ll2[0]-random.randint(1,50), ur2[0]+random.randint(1,50), random.randint(ll2[0],ur2[0])]); py=random.randint(ll2[1]-100,ur2[1]+100); qy=py+random.randint(-300,300)
        out.append(f"covx bb {fptargs(ll2)} {fptargs(ur2)} {px} {py} {px} {qy}")
    else:
        py=random.choice([ll2[1]-random.randint(1,50), ur2[1]+random.randint(1,50), random.randint(ll2[1],ur2[1])]); px=random.randint(ll2[0]-100,ur2[0]+100); qx=px+random.randint(-300,300)
        out.append(f"covx bb {fptargs(ll2)} {fptargs(ur2)} {px} {py} {qx} {py}")
    # x-Strahl schneidet y-Bereich nicht (tmin>tmax)
    out.append(f"covx bb {fptargs(ll2)} {fptargs(ur2)} {ll2[0]-50} {ur2[1]+50} {ur2[0]+50} {ur2[1]+60}")
    m1=pt(); al=random.randint(0,3000)
    out.append(f"covx misc {ptargs(m1)} {ptargs((m1[0]+random.uniform(-.2,.2),m1[1]+random.uniform(-.2,.2)))} {ptargs((m1[0]+random.uniform(-.2,.2),m1[1]+random.uniform(-.2,.2)))} {h(random.uniform(0,1e5))} {h(random.choice([0.0,0.5,1.0,-1.0,2.0,3.0]))} {h(random.uniform(0,50))} {al} {al+random.choice([-5,0,5])} {random.randint(-100,100)} {random.randint(-100,100)}")
    m=random.randint(0,3)
    B1=[(A1[0]+off, A1[1]),(A1[0]-off, A1[1]),(A1[0], A1[1]+off),(A1[0], A1[1]-off)][m]
    B2=(B1[0]+random.randint(1,100), B1[1]+random.randint(1,100))
    out.append(f"covx ovl {fptargs(A1)} {fptargs(A2)} {fptargs(B1)} {fptargs(B2)}")
for _ in range(60):
    out.append("utmfromgeo " + ptargs((random.uniform(-3.1,3.1), random.uniform(84.5,89.5)*math.pi/180)))
    out.append("geoid " + ptargs((random.uniform(-3.1,3.1), random.uniform(math.pi/2+0.05, math.pi/2+0.6))))
    out.append("flatprojection " + ptargs((random.uniform(-3,3), math.pi/2*random.choice([1,-1]))) + " " + ptargs((random.uniform(-3,3),random.uniform(-1.5,1.5))) + " " + h(1000.0) + " " + h(0.01) + " " + h(0.01))

fixed += [
    # Pole, gleiche Punkte, fast antipodal
    f"gxdb {ptargs((0.0,math.pi/2))} {ptargs((1.0,-math.pi/2))}",
    f"gxdb {ptargs((0.0,0.0))} {ptargs((math.pi,0.0))}",
    f"gxdb {ptargs((0.0,0.0))} {ptargs((math.pi-1e-4,0.0))}",
    f"gxdb {ptargs((0.0,0.3))} {ptargs((math.pi-1e-6,-0.3))}",
    f"gxdb {ptargs((0.1,0.2))} {ptargs((0.1,0.2))}",
    f"gxdb {ptargs((0.1,0.2))} {ptargs((0.1,0.2000000001))}",
    f"gxs {ptargs((0.1,0.2))} {ptargs((0.1,0.2))} {h(0.5)} 0 {ptargs((0.1,0.2))}",
    f"gxs {ptargs((0.0,math.pi/2))} {ptargs((0.0,-math.pi/2))} {h(0.5)} {h(1e7)} {ptargs((1.0,0.0))}",
    f"gxgp {ptargs((3.0,1.5))} {ptargs((-3.0,-1.5))} {h(0.5)} {ptargs((0.0,0.0))} {h(10.0)} {h(2.0)}",
    f"gxgp {ptargs((3.0,1.5))} {ptargs((3.0,1.5))} {h(0.5)} {ptargs((0.0,0.0))} {h(10.0)} {h(-2.0)}",
    f"gxgp {ptargs((3.0,1.5))} {ptargs((3.0,1.5))} {h(0.5)} {ptargs((0.0,0.0))} {h(-4.0)} {h(2.0)}",
    f"gxgp {ptargs((3.0,1.5))} {ptargs((3.0,1.5))} {h(0.5)} {ptargs((0.0,0.0))} {h(1.0)} {h(-2.0)}",
]

fixed += [
    f"gxproj {ptargs((0.5,math.pi/2))} {ptargs((0.5,math.pi/2-0.001))}",
    f"gxproj {ptargs((0.5,-math.pi/2))} {ptargs((0.5,-math.pi/2+0.001))}",
    f"gxproj {ptargs((0.5,math.pi/2-1e-9))} {ptargs((0.6,math.pi/2-0.001))}",
    "gxspv " + ptargs((0.5,0.5)) + " 3 " + " ".join(ptargs(q) for q in [(0.5,0.5),(0.5,0.5),(0.5,0.5)]) + " 100 100 " + ptargs((0.5,0.5)) + " 0 0 1 1 3 1",
    "gxspv " + ptargs((0.5,0.5)) + " 4 " + " ".join(ptargs(q) for q in [(0.5,0.5),(0.5,0.5),(0.505,0.5),(0.505,0.505)]) + " 100 100 " + ptargs((0.5,0.5)) + " 0 0 1 1 3 1",
    "gxspv " + ptargs((0.5,0.5)) + " 1 " + ptargs((0.5,0.5)) + " 100 100 " + ptargs((0.5,0.5)) + " 0 0 1 1 3 0",
    "gxspv " + ptargs((0.5,0.5)) + " 0 100 100 " + ptargs((0.5,0.5)) + " 0 0 1 1 3 0",
]
# 02.12. Grenzwerte (Uebersetzer-Gegenversuch: ClipEncodeX > vs >= und -0.0 blieben unentdeckt)
_B=lambda n,e,s,w: " ".join(h(x) for x in (n,e,s,w))
for _bd,_pa,_pb in [((0.5,0.4,-0.5,-0.4),(0.4,0.1),(0.6,0.1)), ((0.5,0.4,-0.5,-0.4),(0.4,0.1),(0.0,0.2)), ((0.5,0.4,-0.5,-0.4),(-0.4,0.1),(-0.6,0.3)),
                    ((0.5,0.4,-0.5,0.0),(-0.0,0.1),(0.2,0.0)), ((0.5,0.4,-0.5,0.0),(-0.0,0.1),(-0.2,0.3)), ((0.5,0.4,-0.5,-0.4),(0.4,0.5),(0.4,-0.5))]:
    fixed.append(f"geoclipline {_B(*_bd)} {ptargs(_pa)} {ptargs(_pb)}")
    fixed.append(f"geoclippoly {_B(*_bd)} 4 " + " ".join(ptargs(q) for q in [_pa,_pb,(0.1,-0.1),(0.2,0.3)]))
print("\n".join(fixed + out))
