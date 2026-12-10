#!/usr/bin/env python3
# w26: Treiber (gen_*.py 2000 + extra_*.sh) und Testprogramme des instrumentierten Baus laufen lassen, je Crate lcov exportieren
import json,os,subprocess,sys,glob,shutil,time
R='/Volumes/Arbeit/bau/opensoar_rs_w26'; W='/Volumes/Arbeit/bau/tmp/tgt_w26'; L=W+'/lauf2'; N='2000'
os.makedirs(L,exist_ok=True)
bins={}; tests={}
for z in open(W+'/bau_cov.json'):
    if not z.startswith('{'): continue
    j=json.loads(z)
    if j.get('reason')!='compiler-artifact' or not j.get('executable'): continue
    c=os.path.relpath(os.path.dirname(j['manifest_path']),R); n=j['target']['name']; k=j['target']['kind']
    if j['profile']['test']: tests.setdefault(c,[]).append((n,j['executable']))
    elif "bin" in k and n.startswith("drv_"):
        if (n[4:],j["executable"]) not in bins.setdefault(c,[]): bins[c].append((n[4:],j["executable"]))
log=open(L+'/lauf.log','a')
def sag(s): log.write(s+'\n'); log.flush()
def lauf(args,env,cwd,out,stdin=None,t=1500):
    try:
        with open(out,'wb') as o:
            return subprocess.run(['nice','-n','12']+args,env=env,cwd=cwd,stdin=stdin,stdout=o,stderr=subprocess.STDOUT if out.endswith('.log') else open(out+'.err','wb'),timeout=t).returncode
    except subprocess.TimeoutExpired: return 'ZEIT'
for c in sorted(set(bins)|set(tests)):
    d=L+'/'+c
    if os.path.exists(d+'/fertig'): continue
    shutil.rmtree(d,ignore_errors=True); os.makedirs(d+'/p')
    for m,exe in sorted(bins.get(c,[])):
        gen=R+'/vergleich/gen_%s.py'%m
        if not os.path.exists(gen): sag(f'{c} drv {m}: ohne Generator, nicht gelaufen'); continue
        td=d+'/t_'+m; os.makedirs(td)
        env=dict(os.environ,TMPDIR=td,PYTHONDONTWRITEBYTECODE='1')
        r0=lauf(['python3',gen,N],env,R+'/vergleich',td+'/ein.txt')
        env['LLVM_PROFILE_FILE']=d+'/p/drv_'+m+'_%p.profraw'
        t0=time.time()
        with open(td+'/ein.txt','rb') as f: r=lauf([exe],env,R+'/vergleich',td+'/aus.txt',stdin=f)
        x=R+'/vergleich/extra_%s.sh'%m; rx='-'
        if os.path.exists(x):
            env['LLVM_PROFILE_FILE']=d+'/p/drv_'+m+'_x%p.profraw'
            rx=lauf([x,exe],env,R+'/vergleich',td+'/extra.log')
        sag(f'{c} drv {m}: gen={r0} rc={r} extra={rx} {time.time()-t0:.0f}s')
        shutil.rmtree(td,ignore_errors=True)
    for i,(n,exe) in enumerate(sorted(tests.get(c,[]))):
        td=d+'/tt'; os.makedirs(td,exist_ok=True)
        env=dict(os.environ,TMPDIR=td,LLVM_PROFILE_FILE=d+f'/p/test_{i}_%p.profraw',CARGO_MANIFEST_DIR=R+'/'+c)
        r=lauf([exe],env,R+'/'+c,d+f'/test_{i}_{n}.log',t=900)
        sag(f'{c} test {n}: rc={r}')
    # lcov je Art
    for art,objs in (('drv',[e for _,e in bins.get(c,[])]),('test',[e for _,e in tests.get(c,[])]+[e for _,e in bins.get(c,[])])):
        pr=glob.glob(d+f'/p/{art}_*.profraw')
        if not pr or not objs: continue
        subprocess.run(['xcrun','llvm-profdata','merge','-sparse','-o',d+f'/{art}.profdata']+pr,check=True)
        a=[objs[0]]
        for o in objs[1:]: a+=['-object',o]
        with open(d+f'/{art}.lcov','w') as o:
            subprocess.run(['xcrun','llvm-cov','export','-format=lcov']+a+[f'-instr-profile={d}/{art}.profdata',r'-ignore-filename-regex=(\.cargo|rustc|/bin/|/tests/)'],stdout=o,stderr=open(d+f'/{art}.warn','w'),check=True)
    shutil.rmtree(d+'/p'); shutil.rmtree(d+'/tt',ignore_errors=True)
    open(d+'/fertig','w').close(); sag(c+' FERTIG')
sag('ALLES FERTIG')
