#!/usr/bin/env python3
# Mutationslauf (mut2: Baum per MUT_R, Arbeitsordner per MUT_W, kein pkill): mut.py <modul> <crate> <anzahl> <seed> dateien...
import re, random, subprocess, sys, os, json
mod, crate, nmax, seed = sys.argv[1], sys.argv[2], int(sys.argv[3]), int(sys.argv[4]); files = sys.argv[5:]
R = os.environ.get('MUT_R', '/Volumes/Arbeit/bau/opensoar_rs_mut2'); V = R + '/vergleich'
env = dict(os.environ, TMPDIR='/Volumes/Arbeit/bau/tmp', CARGO_BUILD_JOBS='2')
W = os.environ.get('MUT_W', '/Volumes/Arbeit/bau/tmp/mut2') + '/' + mod; os.makedirs(W, exist_ok=True)
TO=int(os.environ.get('TO','60'))
HD=os.environ.get('HD','100000000')
NN=int(os.environ.get('NN','1000'))
# Eingabe + Referenz einmal
if not os.path.exists(W + '/ref.txt') or os.environ.get('NEU'):
    subprocess.run(f"cd {V} && python3 gen_{mod}.py {NN} > {W}/ein.txt && head -n {HD} {W}/ein.txt > {W}/e2.txt && mv {W}/e2.txt {W}/ein.txt && ../ref/drv_{mod} < {W}/ein.txt > {W}/ref.txt", shell=True, env=env, check=True)
def messen():
    b = subprocess.run(f"cd {R} && cargo build --release -p {crate} 2>&1 | grep -E '^error' | head -2", shell=True, env=env, capture_output=True, text=True).stdout
    if b.strip(): return None
    # eigener Prozess je Lauf, bei Zeitueberschreitung nur dieser Prozess (kein pkill)
    with open(W + '/ein.txt', 'rb') as fi, open(W + '/rs_%d.txt' % os.getpid(), 'wb') as fo:
        pr = subprocess.Popen([R + '/target/release/drv_' + mod], stdin=fi, stdout=fo, stderr=subprocess.DEVNULL, env=env)
        try: pr.wait(timeout=TO)
        except subprocess.TimeoutExpired:
            pr.kill(); pr.wait(); return 1
    r = subprocess.run(['cmp', '-s', W + '/rs_%d.txt' % os.getpid(), W + '/ref.txt']).returncode
    return 0 if r == 0 else 1
base = messen(); print('Basis', base, flush=True)
assert base == 0
RULES = [  # (regex, ersatz-liste, gewicht)
 (r'(?<![<>=!-])<=(?!=)', ['<'], 1), (r'(?<![<>=!-])>=(?!=)', ['>'], 1),
 (r'(?<![<>=!\-])<(?![<=-])', ['<='], 1), (r'(?<![<>=!\-])>(?![>=])', ['>='], 1),
 (r'==', ['!='], 1), (r'!=', ['=='], 1), (r'&&', ['||'], 1), (r'\|\|', ['&&'], 1),
 (r'(?<=[\w\)\] ]) \+ (?=[\w\(])', [' - '], 1), (r'(?<=[\w\)\] ]) - (?=[\w\(])', [' + '], 1),
 (r'(?<=[\w\)\] ]) \* (?=[\w\(])', [' / '], 1),
 (r'\bif (?=[^{]*\{)', ['if false && '], 1), (r'\bTrue\b', ['False'], 0), (r'\btrue\b', ['false'], 1), (r'\bfalse\b', ['true'], 1),
 (r'(?<![\w.])(\d+)(?![\w.])', None, 1),
]
cand = []
for f in files:
    p = R + '/' + f; lines = open(p).read().split('\n')
    for i, l in enumerate(lines):
        s = l.strip()
        if s.startswith('//') or s.startswith('#[') or s.startswith('use ') or s.startswith('pub use') or 'assert' in s or s.startswith('const ') or s.startswith('pub const'): continue
        code = l.split('//')[0]
        if '"' in code or "'" in code: continue
        for rg, rep, w in RULES:
            for m in re.finditer(rg, code):
                if rep is None:
                    n = int(m.group(1))
                    if n > 100000 or 'as ' in code[m.end():m.end()+5]: continue
                    new = [str(n + 1)] if n > 1 else [str(n + 1)]
                    if n == 0: new = ['1']
                else: new = rep
                for r_ in new:
                    cand.append((f, i, m.start(), m.end(), r_ if rep is not None else r_, code[m.start():m.end()]))
random.Random(seed).shuffle(cand)
res = []; tried = 0; ok = 0
for (f, i, a, b, new, old) in cand:
    if ok >= nmax: break
    p = R + '/' + f; src = open(p).read(); lines = src.split('\n'); l = lines[i]
    lines[i] = l[:a] + new + l[b:]
    open(p, 'w').write('\n'.join(lines))
    try: d = messen()
    finally: open(p, 'w').write(src)
    tried += 1
    if d is None: continue
    ok += 1
    res.append(dict(f=f, z=i + 1, vorher=l.strip(), nachher=lines[i].strip(), abw=d))
    print(ok, tried, f, i + 1, old, '->', new, 'ABW', d, flush=True)
    json.dump(res, open(W + '/res_%d.json' % seed, 'w'), indent=0)
subprocess.run(f"cd {R} && git checkout -- {' '.join(files)} && cargo build --release -p {crate} 2>&1 | tail -1", shell=True, env=env)
print('FERTIG', ok, 'kompiliert;', sum(1 for r in res if r['abw'] == 0), 'ueberlebt')
