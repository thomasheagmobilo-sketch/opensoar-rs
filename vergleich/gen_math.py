#!/usr/bin/env python3
# Erzeugt Testeingaben (Zufall + Grenzfaelle) fuer drv_math. Aufruf: gen_math.py [anzahl] > eingaben.txt
import random, struct, math, sys
random.seed(42); N=int(sys.argv[1]) if len(sys.argv)>1 else 2000
h=lambda x: struct.pack('>d',x).hex()
R=[0.0,-0.0,1e-300,-1e-300,math.pi,-math.pi,2*math.pi,-2*math.pi,math.pi/2,-math.pi/2,1e-9,7.0,-7.0,100.0,-100.0,300.0,-300.0]  # |x|<100*2pi ist Vorbedingung (assert in AsBearing)
def ang(): return random.choice(R) if random.random()<0.15 else random.uniform(-20,20)
def frac(): return random.choice([0.0,0.5,1.0,-0.5,2.0]) if random.random()<0.2 else random.uniform(-1,2)
out=[]
for _ in range(N):
    out.append(f"isqrt4 {random.choice([0,1,2,3,4,0x3fffffff,0x40000000,0xffffffff]) if random.random()<0.1 else random.randrange(0,2**32)}")
    out.append(f"ihypot {random.randrange(-50000,50000)} {random.randrange(-50000,50000)}")
    for c in ['fastsine','fastcosine','invfastcosine','ifastsine','ifastcosine','asbearing','asdelta','reciprocal','absdeg','todms','todmm']:
        out.append(f"{c} {h(ang())}")
    out.append(f"halfangle {h(ang())} {h(ang())}")
    out.append(f"fraction {h(ang())} {h(ang())} {h(frac())}")
    out.append(f"between {h(ang())} {h(ang())} {h(ang())}")
    out.append(f"compareroughly {h(ang())} {h(ang())} {h(abs(ang()))}")
    out.append(f"fromxy {h(random.uniform(-1e3,1e3))} {h(random.uniform(-1e3,1e3))}")
    out.append(f"rotate {h(ang())} {h(random.uniform(-1e4,1e4))} {h(random.uniform(-1e4,1e4))}")
    out.append(f"irotate {h(ang())} {random.randrange(-30000,30000)} {random.randrange(-30000,30000)}")
# 02.12. Grenzwerte: Gleichheit mit +-threshold, -0.0
for _a,_b,_t in [(0.0,0.25,0.25),(0.25,0.0,0.25),(-0.0,0.0,0.0),(0.0,-0.0,0.0),(0.5,0.25,0.25),(1.0,1.5,0.5)]:
    out.append(f"compareroughly {h(_a)} {h(_b)} {h(_t)}")
print("\n".join(out))
