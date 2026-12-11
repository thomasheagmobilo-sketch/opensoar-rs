#!/usr/bin/env python3
# w26: alle Panikzeilen von drv_devdrv (Ueberlaufpruefung) finden, entfernen, Rest vergleichen
import subprocess,re,os,sys,tempfile,collections
R='/Volumes/Arbeit/bau/opensoar_rs_w26'; W='/Volumes/Arbeit/bau/tmp/tgt_w26'; n=sys.argv[1]
td=tempfile.mkdtemp(dir=W+'/vgl'); env=dict(os.environ,TMPDIR=td,PYTHONDONTWRITEBYTECODE='1')
ein=subprocess.run(['python3','gen_devdrv.py',n],cwd=R+'/vergleich',env=env,capture_output=True,check=True).stdout.split(b'\n')[:-1]
def lauf(exe,z): return subprocess.run([exe],cwd=R+'/vergleich',env=env,input=b'\n'.join(z)+b'\n',capture_output=True,timeout=300)
ovf=W+'/ovf/release/drv_devdrv'; weg=[]; rest=list(ein); start=0; orte=collections.Counter()
while len(weg)<2000:
    p=lauf(ovf,rest)
    if p.returncode==0: break
    lo,hi=1,len(rest)
    while lo<hi:
        m=(lo+hi)//2
        if lauf(ovf,rest[:m]).returncode==0: lo=m+1
        else: hi=m
    q=lauf(ovf,rest[:lo]); o=re.search(rb'panicked at ([^\n]*)\n([^\n]*)',q.stderr)
    ort=(o.group(1)+b' '+o.group(2)).decode() if o else 'rc=%d'%q.returncode
    orte[ort]+=1; weg.append(rest.pop(lo-1))
    if orte[ort]==1: print('neu:',ort,'| Befehl:',weg[-1].split(b' ')[0].decode(),flush=True)
print('Eingaben',len(ein),'Panikzeilen',len(weg),dict(orte))
a=lauf(W+'/ref/drv_devdrv',rest); b=lauf(ovf,rest)
x=a.stdout.split(b'\n'); y=b.stdout.split(b'\n')
print('Rest: rc_ref',a.returncode,'rc_rust',b.returncode,'Zeilen',len(x),len(y),'Abweichungen',sum(i!=j for i,j in zip(x,y))+abs(len(x)-len(y)))
