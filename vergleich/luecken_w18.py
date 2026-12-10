#!/usr/bin/env python3
# Listet aus einem llvm-cov-show-Bericht (abdeckung_w18.sh) alle Zeilen mit Zaehlwert 0 und alle Zeilen mit nicht erreichter Region (^0).
import sys,re
f=None;last=None;out=[]
for l in open(sys.argv[1],encoding='utf-8'):
    l=l.rstrip('\n')
    if l.startswith('/') and l.endswith(':'): f=l.split('/opensoar_rs_w18/')[-1][:-1]; continue
    m=re.match(r'^\s*(\d+)\|\s*([\d.]+[kMG]?|)\|(.*)$',l)
    if m:
        last=(int(m.group(1)),m.group(2),m.group(3))
        if m.group(2)=='0': out.append((f,last[0],'Z0',last[2].strip()))
        continue
    if '^0' in l and last: out.append((f,last[0],'R0',last[2].strip()))
seen=set()
for o in out:
    if (o[0],o[1],o[2]) in seen: continue
    seen.add((o[0],o[1],o[2])); print(f"{o[0]}:{o[1]} {o[2]} {o[3][:150]}")
