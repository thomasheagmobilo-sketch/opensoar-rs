#!/usr/bin/env python3
# Listet nicht erreichte Zeilen/Regionen aus llvm-cov-show-Text. Aufruf: covluecken.py <datei.txt> [dateifilter]
import sys,re
f=open(sys.argv[1]).read().split('\n'); filt=sys.argv[2] if len(sys.argv)>2 else ''
cur='';prev=None;out=[]
for l in f:
    if l.endswith('.rs:') : cur=l.rsplit('/',1)[-1][:-1]; continue
    m=re.match(r'\s*(\d+)\|\s*([0-9.]+[kmM]?|)\|(.*)',l)
    if m:
        n,c,code=m.groups(); prev=(n,c,code)
        if c=='0' and code.strip() not in ('','}') and filt in cur: out.append(f"{cur}:{n}: {code.strip()[:110]}")
        continue
    if re.match(r'\s*\|\s*\^0',l) and prev and prev[1]!='0' and filt in cur:
        out.append(f"{cur}:{prev[0]}: [Region] {prev[2].strip()[:100]}  {l.strip()[:60]}")
print('\n'.join(dict.fromkeys(out)))
