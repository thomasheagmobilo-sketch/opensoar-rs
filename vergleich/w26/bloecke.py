import json,re
E=json.load(open('/Volumes/Arbeit/bau/tmp/tgt_w26/luecken.json'));Z=json.load(open('/Volumes/Arbeit/bau/tmp/tgt_w26/zitate.json'))
B=[]
for f,x in sorted(E.items()):
    if not x['v_tot'] or 'reward' in f: continue
    src=open(f).read().split('\n'); bl=[]
    for l in x['v_tot']:
        if bl and all(re.fullmatch(r'\s*([\}\)\];,]*|//.*|else \{|\} else \{)\s*',src[k-1]) for k in range(bl[-1][-1]+1,l)) and l-bl[-1][-1]<4: bl[-1].append(l)
        else: bl.append([l])
    z=Z.get(f,{})
    for b in bl:
        refs=[]
        for l in b:
            for r in z.get(str(l),[]):
                if r not in refs: refs.append(r)
        txt=next((src[l-1].strip() for l in b if not re.fullmatch(r'\s*[\}\)\];,]*\s*',src[l-1])),src[b[0]-1].strip())
        fn=next((m.group(1) for k in range(b[0]-1,-1,-1) if (m:=re.search(r'\bfn\s+(\w+)',src[k]))),'-')
        B.append(dict(f=f,l=b,fn=fn,txt=txt,refs=refs))
json.dump(B,open('/Volumes/Arbeit/bau/tmp/tgt_w26/bloecke.json','w'))
