#!/usr/bin/env python3
# mut5: gezielte Mutanten fuer die 7 offenen Faelle aus mut4 (Reset, h_max, is_achievable-Zweig).
# je Mutante: Zeile aendern, `cargo build --release -q --bin drv_route`, ./vergleich/vergleich.sh route 2000 (muss > 0 sein), Datei zurueckbauen.
# Aufruf: mut5.py [Baumwurzel]; Ausgabe: je Mutante Abweichungssumme. Bibliotheksdateien werden per Original-Inhalt wiederhergestellt.
import subprocess, sys, os, re
R = sys.argv[1] if len(sys.argv) > 1 else '/Volumes/Arbeit/bau/opensoar_rs_mut5'
env = dict(os.environ, TMPDIR='/Volumes/Arbeit/bau/tmp', CARGO_BUILD_JOBS='2')
RP, AR = 'engine_route/src/route_planner.rs', 'engine_route/src/airspace_route.rs'
M = [  # (Datei, Zeile, vorher, nachher)
 (RP, 90, 'core.reset();', '/* del */'),
 (RP, 135, 'self.dirty = true;', 'self.dirty = false;'),
 (RP, 137, 'self.planner.clear();', '/* del */'),
 (RP, 140, 'self.h_max = 0;', '/* del */'),
 (AR, 298, 'self.m_airspaces.clear_clearances();', '/* del */'),
 (RP, 403, 'std::cmp::max(core.h_max, node.altitude)', 'std::cmp::min(core.h_max, node.altitude)'),
 (RP, 254, 'if !self.rpolars_route.is_achievable(e, false) {', 'if false && !self.rpolars_route.is_achievable(e, false) {'),
]
def run(c): return subprocess.run(c, shell=True, cwd=R, env=env, capture_output=True, text=True)
for f, z, a, b in M:
    p = R + '/' + f; src = open(p).read(); lines = src.split('\n')
    assert a in lines[z - 1], (f, z, lines[z - 1])
    lines[z - 1] = lines[z - 1].replace(a, b)
    open(p, 'w').write('\n'.join(lines))
    try:
        bld = run('nice -n 5 cargo build --release -q --bin drv_route 2>&1 | grep -E "^error" | head -2')
        if bld.stdout.strip(): res = 'BAUFEHLER ' + bld.stdout.strip()
        else:
            o = run('nice -n 5 ./vergleich/vergleich.sh route 2000 2>&1 | grep -E "SUMME"').stdout.strip()
            res = o
    finally:
        open(p, 'w').write(src)
    print(f, z, a, '->', b, '=>', res, flush=True)
print('Rueckbau:', run('git diff --stat -- engine_route/src/route_planner.rs engine_route/src/airspace_route.rs').stdout.strip() or 'leer')
run('cargo build --release -q --bin drv_route')
