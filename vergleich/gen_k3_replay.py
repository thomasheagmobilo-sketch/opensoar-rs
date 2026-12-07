#!/usr/bin/env python3
# Erzeugt Eingaben fuer drv_k3_replay (AircraftSim, CatmullRom, IgcReplay, NmeaReplay, Replay). Aufruf: gen_k3_replay.py [anzahl]
import random, struct, math, sys
random.seed(3303); N=int(sys.argv[1]) if len(sys.argv)>1 else 2000
h=lambda x: struct.pack('>d',float(x)).hex()
hx=lambda s: s.encode().hex() if s else '-'
def ang(): return random.choice([0.0,math.pi,-math.pi,2*math.pi,1e-9,-0.5]) if random.random()<0.1 else random.uniform(-7,7)
def gp(): return f"{h(random.uniform(0.1,0.25))} {h(random.uniform(0.8,0.95))}"
def nmea_cs(s):
    c=0
    for ch in s: c^=ord(ch)
    return f"${s}*{c:02X}"
def ddmm(v,lat):
    d=int(abs(v)); m=(abs(v)-d)*60
    return (f"{d:02d}{m:07.4f}" if lat else f"{d:03d}{m:07.4f}")
def igcdm(v,lat):
    d=int(abs(v)); m=(abs(v)-d)*60
    return (f"{d:02d}{m:06.3f}" if lat else f"{d:03d}{m:06.3f}").replace('.','')
def igc_file(n):
    lines=[]
    if random.random()<0.9: lines.append("HFDTE"+random.choice(["010326","311299","290226","DATE:150726,01"]))
    ext=random.sample([("FXA",3),("SIU",2),("ENL",3),("TAS",3),("GSP",3),("IAS",3),("TRT",3),("RPM",5),("VAT",3)],random.randint(0,5))
    pos=35; spec=[]
    for c,l in ext: spec.append((c,pos+1,pos+l)); pos+=l
    if ext and random.random()<0.95: lines.append(f"I{len(ext):02d}"+"".join(f"{a:02d}{b:02d}{c}" for c,a,b in spec))
    t=random.choice([3600*10,3600*23+3500,0,3600*12+59*60+50]); lat=random.uniform(46,52); lon=random.uniform(6,14)
    for i in range(n):
        t+=random.choice([1,1,1,2,5,1,30,0,-3,3600]) if random.random()<0.3 else 1
        tt=t%86400 if random.random()<0.95 else t
        if random.random()<0.03: tt=random.choice([86400+5,90000,3600*25+61])
        la=lat+i*1e-4*random.random(); lo=lon+i*1e-4*random.random()
        ns="N" if random.random()<0.9 else "S"; ew="E" if random.random()<0.9 else "W"
        va=random.choice("AAAAV")
        pa=random.choice([0,random.randint(100,3000)]); ga=random.choice([0,random.randint(100,3000)])
        r=f"B{tt//3600:02d}{tt//60%60:02d}{tt%60:02d}"+igcdm(la,1)+ns+igcdm(lo,0)+ew+va+f"{pa:05d}{ga:05d}"
        for c,l in ext:
            r+=("".join(random.choice("0123456789") for _ in range(l)) if random.random()<0.95 else "-"*l)
        if random.random()<0.03: r=r[:random.randint(5,len(r))]
        lines.append(r)
        if random.random()<0.05: lines.append(random.choice(["HFPLTPILOT:X","LXXXX","","G123"]))
    return "\r\n".join(lines)+random.choice(["","\n"])
def nmea_file(n):
    lines=[]; t=random.choice([36000.0,86395.0,0.0]); lat=random.uniform(46,52); lon=random.uniform(6,14)
    for i in range(n):
        t+=random.choice([1.0,1.0,0.5,2.0,1.0,1.0,1.0,7.0,30.0])
        hh=int(t//3600)%24; mm=int(t//60)%60; ss=t%60
        la=lat+i*1e-4; lo=lon+i*1e-4
        tm=f"{hh:02d}{mm:02d}{ss:05.2f}"
        k=random.random()
        if k<0.3:
            lines.append(nmea_cs(f"GPGGA,{tm},{ddmm(la,1)},N,{ddmm(lo,0)},E,{random.choice([0,1,2])},{random.randint(0,12):02d},1.0,{random.uniform(100,3000):.1f},M,47.0,M,,"))
        elif k<0.4:
            lines.append(nmea_cs(f"PGRMZ,{random.randint(100,9000)},f,3"))
        elif k<0.45:
            lines.append(nmea_cs(f"LXWP0,Y,{random.uniform(80,200):.1f},{random.randint(100,3000)},{random.uniform(-3,3):.2f},,,,,,{random.randint(0,360)},{random.randint(0,360)},{random.uniform(0,10):.1f}"))
        elif k<0.5:
            lines.append(nmea_cs(f"PFLAU,{random.randint(0,3)},1,2,1,0"))
        elif k<0.52:
            lines.append("garbage line")
        elif k<0.54:
            lines.append(nmea_cs("GPGGA,bad")[:-1]+"0")
        lines.append(nmea_cs(f"GPRMC,{tm if random.random()>0.06 else random.choice(['','xx','999999.00'])},{random.choice('AAAV')},{ddmm(la,1)},N,{ddmm(lo,0)},E,{random.uniform(0,100):.1f},{random.uniform(0,360):.1f},{random.randint(1,28):02d}{random.randint(1,12):02d}{random.randint(0,99):02d},,"))
    return "\n".join(lines)+random.choice(["","\n"])
out=[]
for _ in range(N//4+1):
    n=random.randint(0,12); a=[]
    for i in range(n): a+=[h(ang()),h(random.choice([0.0,0.1,0.5,1.0,2.0,5.0,random.uniform(0,3)]))]
    out.append(f"sim {gp()} {gp()} {h(random.uniform(200,3000))} {h(random.uniform(0,20))} {h(ang())} {h(random.choice([0,20,30,40,random.uniform(0,60)]))} {h(random.uniform(-3,3))} {n} "+" ".join(a))
for _ in range(N//4+1):
    n=random.randint(1,25); toks=[]; t=random.choice([random.uniform(100,1000),random.uniform(-500,-1)])
    for i in range(n):
        o=random.random()
        if o<0.04: toks.append("0")
        elif o<0.6:
            t+=random.choice([1.0,1.0,2.0,0.5,10.0,random.uniform(0.1,5)]); toks.append(f"1 {h(t)} {gp()} {h(random.uniform(100,3000))} {h(random.uniform(100,3000))}")
        else:
            toks.append(f"2 {h(t+random.choice([-5.0,-1.0,-0.5,0.0,0.5,1.0,1.5,2.0,2.5,3.0,5.0,random.uniform(-4,6)]))}")
    out.append(f"cat {h(random.choice([1.0,2.0,3.0,4.0,0.5]))} {n} "+" ".join(toks))
for _ in range(N//4+1):
    out.append(f"igc {hx(igc_file(random.randint(0,40)))}")
for _ in range(N//4+1):
    out.append(f"nmea {random.choice(['generic','flarm','leonardo','none','xyz'])} {hx(nmea_file(random.randint(0,30)))}")
for _ in range(N//2+1):
    isigc=random.random()<0.5; mode=random.choice(["igc","nmea","demo"])
    f=igc_file(random.randint(1,30)) if mode=="igc" else nmea_file(random.randint(1,20))
    ops=[]; now=1000000000
    ops.append("S "+hx({"igc":"a.igc","nmea":"a.nmea","demo":""}[mode]))
    if random.random()<0.25: ops.append(f"F {h(random.choice([1.0,5.0,30.0]))}")
    for i in range(random.randint(2,14)):
        o=random.random()
        if o<0.55:
            now+=random.choice([0,1,50000000,100000000,250000000,1000000000,3000000000,-1000]); ops.append(f"T {max(now,1)}")
        elif o<0.65: ops.append(f"C {h(random.choice([0.0,0.5,1.0,2.0,5.0,10.0,-1.0]))}")
        elif o<0.8: ops.append(f"F {h(random.choice([0.0,1.0,5.0,30.0,100.0,-2.0]))}")
        elif o<0.85: ops.append("X")
        else: ops.append("S "+hx(random.choice(["b.igc","b.nmea","","c.txt"])))
    out.append(f"rep {random.choice(['generic','flarm','none'])} {h(random.uniform(100,2000))} {gp()} {random.randint(0,1)} {h(random.uniform(0,800))} {h(random.uniform(0,6))} {h(random.uniform(0,15))} {hx(f)} {len(ops)} "+" ".join(ops))
random.shuffle(out)
print("\n".join(out))
