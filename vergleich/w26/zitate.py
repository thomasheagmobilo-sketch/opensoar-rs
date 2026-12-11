#!/usr/bin/env python3
# w26: Zeilenverweise aus berichte/*.md auf den heutigen Stand abbilden (difflib gegen den Stand beim Anlegen des Berichts)
import os,re,glob,json,subprocess,difflib
R='/Volumes/Arbeit/bau/opensoar_rs_w26'
def git(*a): return subprocess.run(['git','-C',R]+list(a),capture_output=True,text=True).stdout
dateien=[f for f in git('ls-files','*.rs').split() if '/src/' in f and '/bin/' not in f and not re.search('reward|lotse|sky[s]ight',f,re.I)]
nach={}
for f in dateien: nach.setdefault(os.path.basename(f),[]).append(f)
cache={}
def abb(commit,f):
    k=(commit,f)
    if k not in cache:
        alt=git('show',f'{commit}:{f}').split('\n'); neu=open(R+'/'+f).read().split('\n'); m={}
        if len(alt)>1:
            for tag,i1,i2,j1,j2 in difflib.SequenceMatcher(None,alt,neu,autojunk=False).get_opcodes():
                if tag=='equal':
                    for d in range(i2-i1): m[i1+d+1]=j1+d+1
        cache[k]=m
    return cache[k]
Z={}
pat=re.compile(r'([A-Za-z0-9_/]+\.rs)`?(?::| Zeilen? | Z\. | )`?(\d+(?:\s?-\s?\d+)?(?:(?:\s?[,/]\s?|\s+und\s+):?\d+(?:-\d+)?)*)')
for b in sorted(glob.glob(R+'/berichte/*.md')):
    rb=os.path.relpath(b,R); c=git('log','--diff-filter=A','--format=%h','--',rb).split()
    if not c: continue
    c=c[-1]
    for nr,z in enumerate(open(b),1):
        for m in pat.finditer(z):
            name=m.group(1); kand=[f for f in nach.get(os.path.basename(name),[]) if f.endswith(name) or name.split('/')[0] not in f]
            kand=[f for f in nach.get(os.path.basename(name),[]) if f.endswith(name)] or nach.get(os.path.basename(name),[])
            if len(kand)>1:
                k2=[f for f in kand if f.split('/')[0] in z]; kand=k2 or kand
            for a,e in re.findall(r'(\d+)(?:\s?-\s?(\d+))?',m.group(2)):
                a=int(a); e=int(e or a)
                if e<a or e-a>60: e=a
                for f in kand:
                    mp=abb(c,f)
                    for l in range(a,e+1):
                        if l in mp: Z.setdefault(f,{}).setdefault(mp[l],[]).append(f'{os.path.basename(b)}:{nr}')
json.dump(Z,open('/Volumes/Arbeit/bau/tmp/tgt_w26/zitate.json','w'))
print(sum(len(v) for v in Z.values()),'Zeilen mit Verweis')
