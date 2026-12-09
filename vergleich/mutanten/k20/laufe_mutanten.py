#!/usr/bin/env python3
# Wendet jeden k20-Mutanten an, baut, vergleicht (C++-Referenz muss in ref/ liegen), nimmt zurueck.
import subprocess, os, sys
R = os.path.abspath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", ".."))
env = dict(os.environ, TMPDIR="/Volumes/Arbeit/bau/tmp", CARGO_BUILD_JOBS="2")
CRATE = {"k20_glue": "luftraumleser", "k20_warn": "luftraumleser", "k20_noaa": "weather_core"}
only = sys.argv[1:]
for line in open(f"{R}/vergleich/mutanten/k20/erwartung.txt"):
    if line.startswith("#") or not line.strip(): continue
    name, mod, erw = line.split()[:3]
    if only and name not in only: continue
    p = f"{R}/vergleich/mutanten/k20/{name}.patch"
    subprocess.run(["patch", "-p1", "-s", "-i", p], cwd=R, check=True)
    try:
        b = subprocess.run(["nice", "-n", "8", "cargo", "build", "--release", "--offline", "-p", CRATE[mod], "--bin", f"drv_{mod}"], cwd=R, env=env, capture_output=True, text=True)
        if b.returncode != 0:
            out = "BAUFEHLER"
        else:
            v = subprocess.run(["bash", "vergleich.sh", mod, "2000"], cwd=f"{R}/vergleich", env=env, capture_output=True, text=True)
            out = [l for l in v.stdout.splitlines() if "SUMME" in l]
            out = out[0] if out else "KEIN SUMME"
    finally:
        subprocess.run(["patch", "-R", "-p1", "-s", "-i", p], cwd=R, check=True)
    ist = "rot" if ("SUMME Abweichungen: 0" not in out and out not in ("BAUFEHLER", "KEIN SUMME")) else ("gleich" if "SUMME Abweichungen: 0" in out else "FEHLER")
    print(name, mod, "erwartet", erw, "ist", ist, "OK" if ist == erw else "<<<< ABWEICHUNG", out, flush=True)
