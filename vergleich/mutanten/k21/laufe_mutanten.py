#!/usr/bin/env python3
# Wendet jeden k21-Mutanten an, baut, vergleicht (C++-Referenz muss in ref/ liegen), nimmt zurueck.
import subprocess, os, sys
R = os.path.abspath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", ".."))
env = dict(os.environ, TMPDIR="/Volumes/Arbeit/bau/tmp", CARGO_BUILD_JOBS="2")
CRATE = {"k21_input": "eingabe", "k21_queue": "eingabe", "k21_linie": "eingabe"}
only = sys.argv[1:]
for line in open(f"{R}/vergleich/mutanten/k21/erwartung.txt"):
    if line.startswith("#") or not line.strip(): continue
    name, mod, erw = line.split()[:3]
    if only and name not in only: continue
    p = f"{R}/vergleich/mutanten/k21/{name}.patch"
    subprocess.run(["patch", "-p1", "-s", "-i", p], cwd=R, check=True)
    try:
        b = subprocess.run(["nice", "-n", "8", "cargo", "build", "--release", "--offline", "-p", CRATE[mod], "--bin", f"drv_{mod}"], cwd=R, env=env, capture_output=True, text=True)
        if b.returncode != 0:
            out = "BAUFEHLER"
        else:
            try:
                v = subprocess.run(["bash", "vergleich.sh", mod, "2000"], cwd=f"{R}/vergleich", env=env, capture_output=True, text=True, timeout=240)
                out = [l for l in v.stdout.splitlines() if "SUMME" in l]
                out = out[0] if out else "KEIN SUMME (Absturz)"
            except subprocess.TimeoutExpired:
                out = "KEIN SUMME (Haenger, Zeitgrenze 240 s)"
    finally:
        subprocess.run(["pkill", "-f", f"target/release/drv_{mod}"])
        subprocess.run(["patch", "-R", "-p1", "-s", "-i", p], cwd=R, check=True)
    ist = "gleich" if "SUMME Abweichungen: 0" in out else ("FEHLER" if out == "BAUFEHLER" else "rot")
    print(name, mod, "erwartet", erw, "ist", ist, "OK" if ist == erw else "<<<< ABWEICHUNG", out, flush=True)
