#!/usr/bin/env python3
# Erzeugt Eingaben fuer drv_k3_demo (DemoReplayGlue mit Aufgabe: TaskAutoPilot, TaskAccessor, DemoReplay, AircraftSim). Aufruf: gen_k3_demo.py [anzahl]
import random, struct, math, sys
random.seed(3304); N=int(sys.argv[1]) if len(sys.argv)>1 else 2000
h=lambda x: struct.pack('>d',float(x)).hex()
M=max(8,N//12)
for k in range(M):
    ftype=random.choice([4,5,5,6,0,4])           # RACING/AAT/MAT/FAI_GENERAL
    n=random.choice([2,3,3,4,5,6])
    lon=random.uniform(0.1,0.25); lat=random.uniform(0.8,0.95)
    step=random.choice([0.0004,0.0008,0.0015,0.003])
    pts=[]
    for i in range(n):
        lon+=random.uniform(-step,step); lat+=random.uniform(-step,step)
        rad=random.choice([300.0,500.0,1000.0,3000.0,10000.0])
        kind=random.choice([0,0,1,2,3,4,5,6,7])
        pts.append(f"{h(lon)} {h(lat)} {h(rad)} {kind}")
    mc=random.choice([0.0,0.5,1.0,2.0,3.0]); bugs=random.choice([1.0,1.0,0.9,0.8]); ballast=random.choice([0.0,0.0,0.3])
    aatmin=random.choice([0,1800,3600,7200]); ms=random.choice([0.0,0.0,50.0,100.0]); mh=random.choice([0,0,1000,3000]); mf=random.choice([0,0,300])
    head=f"demo {h(mc)} {h(bugs)} {h(ballast)} {ftype} {aatmin} {h(ms)} {mh} {mf} {random.choice([0,0,1])} {n} "+" ".join(pts)
    nav=random.choice([300.0,800.0,1500.0,2500.0,4000.0]); sl=random.uniform(0.1,0.3); sb=random.uniform(0.7,1.0)
    tv=random.choice([0,1]); ta=random.choice([0.0,200.0,500.0,1500.0])
    wb=random.choice([0.0,1.0,3.0,-2.0,6.0]); wn=random.choice([0.0,0.0,3.0,8.0,15.0])
    nsteps=random.choice([5,50,200,500,800,1200]); nidle=random.choice([0,1,2])
    pf=random.choice([0,0,1,2,4,6,8,10,15,17,19,31]); sf=random.choice([1.0,0.5,2.0,5.0,20.0]); mode=random.choice([0,0,0,1,2])
    print(f"{head} {h(nav)} {h(sl)} {h(sb)} {tv} {h(ta)} {h(wb)} {h(wn)} {nsteps} {nidle} {pf} {h(sf)} {mode} {random.choice([0,1,3,10,50,99999])} {random.choice([0,1,2,3])}")
# k3f (07.12.2026) Pflichtfall: Eingabe, bei der GitHub (macos-15) in der C++-Referenz eine Abweichung zeigte, solange der Heap-Speicher
# nicht genullt war (TaskAutoPilot.cpp:205 liest solution_remaining.v_opt im ersten Schritt vor jeder Loesung). Fester Text, nicht aus dem Zufall.
print("demo 3fe0000000000000 3fe999999999999a 0000000000000000 4 1800 0000000000000000 0 0 0 4 3fc4892475c7df50 3fec666845911bcd 40c3880000000000 7 3fc48322235bce28 3fec6dea749b7160 408f400000000000 5 3fc4ac21c5f0a098 3fec669c46131664 408f400000000000 2 3fc498810c3d1f06 3fec559a471f95c3 408f400000000000 4 4072c00000000000 3fcd8271b6d915d9 3feb84b5ae12014c 0 0000000000000000 0000000000000000 4020000000000000 50 1 1 4000000000000000 0 0 0")
