#!/usr/bin/env python3
# Wendet jeden k15-Mutanten an, baut (eigener cargo build), vergleicht N=2000 (C++-Referenz in ref/), nimmt zurueck.
# "rot" muss vom Differenztest erkannt werden; "gleich" (Patch in offen/) muss bei SUMME 0 bleiben.
import subprocess, os, sys
R = os.path.abspath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", ".."))
env = dict(os.environ, TMPDIR="/Volumes/Arbeit/bau/tmp", CARGO_BUILD_JOBS="2")
only = sys.argv[1:]
# Eingabe und C++-Referenzausgabe einmal erzeugen (Referenz ist von den Mutanten unabhaengig)
TD = "/Volumes/Arbeit/bau/tmp/k15"
if not os.path.exists(f"{TD}/ref_k13_glide.txt"):
    subprocess.run(f"python3 gen_k13_glide.py 2000 > {TD}/ein_k13_glide.txt && ../ref/drv_k13_glide < {TD}/ein_k13_glide.txt > {TD}/ref_k13_glide.txt", shell=True, cwd=f"{R}/vergleich", check=True)
for line in open(f"{R}/vergleich/mutanten/k15/erwartung.txt"):
    if line.startswith("#") or not line.strip(): continue
    name, mod, erw = line.split()[:3]
    if only and name not in only: continue
    p = f"{R}/vergleich/mutanten/k15/{'offen/' if erw == 'gleich' else ''}{name}.patch"
    subprocess.run(["patch", "-p1", "-s", "-i", p], cwd=R, check=True)
    try:
        b = subprocess.run(["nice", "-n", "8", "cargo", "build", "--release", "--offline", "-p", "computer", "--bin", f"drv_{mod}"], cwd=R, env=env, capture_output=True, text=True)
        if b.returncode != 0:
            out = "BAUFEHLER"
        else:
            subprocess.run(f"../target/release/drv_{mod} < {TD}/ein_{mod}.txt > {TD}/rs_{mod}.txt", shell=True, cwd=f"{R}/vergleich", env=env, check=True)
            a = open(f"{TD}/ref_{mod}.txt").read().splitlines(); b = open(f"{TD}/rs_{mod}.txt").read().splitlines()
            out = "SUMME Abweichungen: %d" % (sum(x != y for x, y in zip(a, b)) + abs(len(a) - len(b)))
    finally:
        subprocess.run(["patch", "-R", "-p1", "-s", "-i", p], cwd=R, check=True)
    rot = out not in ("BAUFEHLER", "KEIN SUMME") and "SUMME Abweichungen: 0" not in out
    st = "rot" if rot else ("GLEICH" if out.endswith(": 0") else "FEHLER")
    print(name, mod, erw, "->", st, out, "OK" if (st == "rot") == (erw == "rot") and st != "FEHLER" else "ABWEICHUNG", flush=True)
