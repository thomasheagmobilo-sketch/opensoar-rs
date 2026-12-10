#!/usr/bin/env python3
# cov_ctx.py <bericht> <datei-endung> <zeile> [n]  : zeigt Zeilen +-n mit llvm-cov-Markierungen
import sys,re
rep,fn,ln=sys.argv[1],sys.argv[2],int(sys.argv[3]); n=int(sys.argv[4]) if len(sys.argv)>4 else 4
on=False
for l in open(rep,encoding='utf-8'):
    l=l.rstrip('\n')
    if l.startswith('/') and l.endswith(':'): on=l[:-1].endswith(fn); cur=None; continue
    if not on: continue
    m=re.match(r'^\s*(\d+)\|',l)
    if m: cur=int(m.group(1))
    if cur is not None and ln-n<=cur<=ln+n: print(l[:170])
