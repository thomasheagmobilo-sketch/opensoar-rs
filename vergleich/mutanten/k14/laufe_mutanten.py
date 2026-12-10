#!/usr/bin/env python3
# Wendet jeden k14-Mutanten an, baut NUR dessen Binaer (eigener cargo build), vergleicht gegen die C++-Referenz (ref/), nimmt zurueck.
# Aufruf: python3 vergleich/mutanten/k14/laufe_mutanten.py [name ...]
import subprocess, os, sys
R = os.path.abspath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", ".."))
env = dict(os.environ, TMPDIR="/Volumes/Arbeit/bau/tmp", CARGO_BUILD_JOBS="2")
only = sys.argv[1:]
n_rot = n_ges = 0
zeilen = [(l, "") for l in open(f"{R}/vergleich/mutanten/k14/erwartung.txt")] + [(l, "offen/") for l in open(f"{R}/vergleich/mutanten/k14/offen/erwartung.txt")]
for line, sub in zeilen:
    if line.startswith("#") or not line.strip(): continue
    name, mod, erw = line.split()[:3]
    if only and name not in only: continue
    p = f"{R}/vergleich/mutanten/k14/{sub}{name}.patch"
    subprocess.run(["git", "apply", p], cwd=R, check=True)
    try:
        b = subprocess.run(["nice", "-n", "8", "cargo", "build", "--release", "--offline", "-p", "device_drivers", "--bin", "drv_" + mod], cwd=R, env=env, capture_output=True, text=True)
        if b.returncode != 0:
            out = "BAUFEHLER"
        else:
            v = subprocess.run(["bash", "vergleich.sh", mod, "2000"], cwd=f"{R}/vergleich", env=env, capture_output=True, text=True)
            out = [l for l in v.stdout.splitlines() if "SUMME" in l]
            out = out[0] if out else "KEIN SUMME"
    finally:
        subprocess.run(["git", "apply", "-R", p], cwd=R, check=True)
    # KEIN SUMME = der mutierte Rust-Treiber ist abgebrochen (Panik), die Referenz nicht: erkannt (rot)
    ist = "rot" if ("SUMME Abweichungen: 0" not in out and out != "BAUFEHLER") else "gleich"
    ok = (ist == erw)
    n_ges += 1; n_rot += (ist == "rot")
    print(name, mod, ist, "erwartet:" + erw, "OK" if ok else "ABWEICHUNG-VON-ERWARTUNG", out, flush=True)
print("rot", n_rot, "von", n_ges)
