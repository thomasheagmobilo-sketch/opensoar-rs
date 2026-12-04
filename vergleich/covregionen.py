#!/usr/bin/env python3
# Listet Regionen mit Zaehler 0 (Markierung ^0) aus llvm-cov-show-Text mit Datei:Zeile. Aufruf: covregionen.py <datei.txt> [dateifilter]
import sys,re
cur='';prev=None
filt=sys.argv[2] if len(sys.argv)>2 else ''
for l in open(sys.argv[1]).read().split('\n'):
    if l.endswith('.rs:'): cur=l.rsplit('/',1)[-1][:-1]; continue
    m=re.match(r'\s*(\d+)\|\s*([0-9.]+[kmM]?|)\|(.*)',l)
    if m: prev=m.groups(); continue
    if '^0' in l and prev and filt in cur:
        col=l.index('^0')-len(l)+len(l)  # Spalte der Markierung
        print(f"{cur}:{prev[0]}: [Region@{col-13}] {prev[2].strip()[:110]}")
