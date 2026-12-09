#!/usr/bin/env python3
# Wendet jeden k18-Mutanten an, baut (cargo build), vergleicht N=2000 gegen die C++-Referenz (ref/drv_*), nimmt zurueck.
import subprocess, os, sys
R = os.path.abspath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", ".."))
env = dict(os.environ, TMPDIR="/Volumes/Arbeit/bau/tmp", CARGO_BUILD_JOBS="2")
CRATE = {"k18_cloud": "verfolgung", "k18_units": "einheiten", "k18_monitor": "ueberwachung"}
only = sys.argv[1:]
TD = "/Volumes/Arbeit/bau/tmp/k18"; os.makedirs(TD, exist_ok=True)
for mod in CRATE:
    if not os.path.exists(f"{TD}/ref_{mod}.txt"):
        subprocess.run(f"python3 gen_{mod}.py 2000 > {TD}/ein_{mod}.txt && timeout 300 ../ref/drv_{mod} < {TD}/ein_{mod}.txt > {TD}/ref_{mod}.txt", shell=True, cwd=f"{R}/vergleich", check=True)
for line in open(f"{R}/vergleich/mutanten/k18/erwartung.txt"):
    if line.startswith("#") or not line.strip(): continue
    name, mod, erw = line.split()[:3]
    if only and name not in only: continue
    p = f"{R}/vergleich/mutanten/k18/{name}.patch"
    subprocess.run(["patch", "-p1", "-s", "-i", p], cwd=R, check=True)
    try:
        b = subprocess.run(["nice", "-n", "8", "cargo", "build", "--release", "--offline", "-p", CRATE[mod], "--bin", f"drv_{mod}"], cwd=R, env=env, capture_output=True, text=True)
        if b.returncode != 0:
            out = "BAUFEHLER"
        else:
            subprocess.run(f"timeout 300 ../target/release/drv_{mod} < {TD}/ein_{mod}.txt > {TD}/rs_{mod}.txt", shell=True, cwd=f"{R}/vergleich", env=env)
            a = open(f"{TD}/ref_{mod}.txt").read().splitlines(); c = open(f"{TD}/rs_{mod}.txt").read().splitlines()
            out = "SUMME Abweichungen: %d" % (sum(x != y for x, y in zip(a, c)) + abs(len(a) - len(c)))
    finally:
        subprocess.run(["patch", "-R", "-p1", "-s", "-i", p], cwd=R, check=True)
    rot = out != "BAUFEHLER" and out != "SUMME Abweichungen: 0"
    st = "rot" if rot else ("GLEICH" if out.endswith(": 0") else "FEHLER")
    print(name, mod, erw, "->", st, out, "OK" if (st == "rot") == (erw == "rot") and st != "FEHLER" else "ABWEICHUNG", flush=True)
