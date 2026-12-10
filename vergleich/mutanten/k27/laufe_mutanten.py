#!/usr/bin/env python3
# Wendet jeden k27-Mutanten an, baut nur dessen Treiber, vergleicht gegen die C++-Referenz, nimmt zurueck.
# Aufruf: laufe_mutanten.py [name...]  (ohne Namen: alle). Umgebung: REF_DIR (C++-Treiber), CARGO_TARGET_DIR.
# Ausgabe je Mutant: "<name> <modul> rot <Abweichungen> ok" (wie berichte/mutanten_k24.txt) bzw. "... <<<< ABWEICHUNG".
import subprocess, os, sys
R = os.path.abspath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", ".."))
TGT = os.environ.get("CARGO_TARGET_DIR", "/Volumes/Arbeit/bau/tmp/tgt_k27")
REF = os.environ.get("REF_DIR", "/Volumes/Arbeit/bau/tmp/k27_out")
env = dict(os.environ, TMPDIR="/Volumes/Arbeit/bau/tmp", CARGO_BUILD_JOBS="2", CARGO_TARGET_DIR=TGT, REF_DIR=REF, RS_DIR=f"{TGT}/release")
CRATE = {"k27_devbb": "blackboard", "k27_listener": "blackboard", "k27_input": "eingabe", "k27_taskobs": "eingabe"}
N = os.environ.get("MUT_N", "2000")
only = sys.argv[1:]
for line in open(f"{R}/vergleich/mutanten/k27/erwartung.txt"):
    if line.startswith("#") or not line.strip(): continue
    name, mod, erw = line.split()[:3]
    if only and name not in only: continue
    p = f"{R}/vergleich/mutanten/k27/{name}.patch"
    subprocess.run(["git", "apply", p], cwd=R, check=True)
    try:
        b = subprocess.run(["nice", "-n", "8", "cargo", "build", "--release", "--offline", "-q", "-p", CRATE[mod], "--bin", f"drv_{mod}"], cwd=R, env=env, capture_output=True, text=True)
        if b.returncode != 0:
            out = "BAUFEHLER"
        else:
            try:
                v = subprocess.run(["bash", "vergleich.sh", mod, N], cwd=f"{R}/vergleich", env=env, capture_output=True, text=True, timeout=240)
                s = [l for l in v.stdout.splitlines() if "SUMME" in l]
                out = s[0] if s else "KEIN SUMME (Absturz)"
            except subprocess.TimeoutExpired:
                out = "KEIN SUMME (Haenger, Zeitgrenze 240 s)"
    finally:
        subprocess.run(["pkill", "-f", f"release/drv_{mod}"])
        subprocess.run(["git", "apply", "-R", p], cwd=R, check=True)
    if out == "BAUFEHLER": ist, zahl = "FEHLER", 0
    elif "SUMME Abweichungen: 0" in out: ist, zahl = "gleich", 0
    else:
        ist = "rot"; zahl = out.split(":")[-1].strip().split()[0] if "SUMME Abweichungen" in out else out
    print(name, mod, ist, zahl, "ok" if ist == erw else "<<<< ABWEICHUNG", flush=True)
