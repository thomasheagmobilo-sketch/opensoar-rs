#!/usr/bin/env python3
# w26: lcov vereinigen, Testmodule ausblenden, verfehlte Zeilen je Crate; Ausgabe luecken.json + Tabelle
import os,glob,re,json
R='/Volumes/Arbeit/bau/opensoar_rs_w26'; L='/Volumes/Arbeit/bau/tmp/tgt_w26/lauf2'
def lcov(p):
    d={}; f=None
    for z in open(p):
        if z.startswith('SF:'): f=os.path.relpath(z[3:].strip(),R); d.setdefault(f,{})
        elif z.startswith('DA:'):
            a=z[3:].split(','); d[f][int(a[0])]=int(a[1])
    return d
runs={}
for p in glob.glob(L+'/*/*.lcov'): runs[(p.split('/')[-2],os.path.basename(p)[:-5])]=lcov(p)
def testzeilen(f):
    if re.search(r'reward|lotse|sky[s]ight',f,re.I): return set()
    z=open(R+'/'+f).read().split('\n'); s=set(); i=0
    while i<len(z):
        if z[i].strip().startswith('#[cfg(test)]'):
            tiefe=0; auf=False; j=i
            while j<len(z):
                t=re.sub(r'//.*|"(\\.|[^"\\])*"|\'(\\.|[^\'\\])\'','',z[j]); s.add(j+1)
                tiefe+=t.count('{')-t.count('}'); auf|='{' in t
                if (auf and tiefe<=0) or (not auf and t.rstrip().endswith(';')): break
                j+=1
            i=j
        i+=1
    return s
crates=sorted({c for c,_ in runs})
alle=set(); 
for d in runs.values(): alle|={f for f in d if not f.startswith('..')}
erg={}
for c in crates:
    for f in sorted(x for x in alle if x.startswith(c+'/src/')):
        tz=testzeilen(f)
        def sammle(sel):
            u={}
            for k,d in runs.items():
                if sel(k):
                    for ln,h in d.get(f,{}).items():
                        if ln not in tz: u[ln]=u.get(ln,0) or (1 if h else 0)
            return u
        drv=sammle(lambda k:k==(c,'drv')); own=sammle(lambda k:k[0]==c); tot=sammle(lambda k:True)
        linien=set(drv) or set(own) or set(tot)   # Zeilenbasis: Treiberbau
        erg[f]={'crate':c,'zeilen':len(linien),
          'v_drv':sorted(l for l in linien if not drv.get(l)),
          'v_own':sorted(l for l in linien if not own.get(l)),
          'v_tot':sorted(l for l in linien if not tot.get(l))}
json.dump(erg,open('/Volumes/Arbeit/bau/tmp/tgt_w26/luecken.json','w'))
print('crate|zeilen|verfehlt_diff|verfehlt_diff_test|verfehlt_alle')
S=[0,0,0,0]
for c in crates:
    v=[x for x in erg.values() if x['crate']==c]
    a=[sum(x['zeilen'] for x in v)]+[sum(len(x[k]) for x in v) for k in ('v_drv','v_own','v_tot')]
    S=[p+q for p,q in zip(S,a)]
    print(c,*a,sep='|')
print('SUMME',*S,sep='|')
