#!/usr/bin/env python3
"""w35: Ausgaben alter Rust-Stand gegen neuen Rust-Stand (und, wo vorhanden, C++-Referenz), alle Treiber.
Aufruf: gleich.py <alt_dir> <neu_dir> <ref_dir> <abl_dir> [-n N] [modul...]
Ohne Modulliste: alle drv_* in neu_dir mit Erzeuger gen_<modul>.py. Verglichen werden die Ausgabe-Pruefsummen."""
import argparse, glob, hashlib, os, shutil, subprocess, sys, tempfile

V = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))


def summe(binaer, ein, abl):
    d = tempfile.mkdtemp(prefix="gl.", dir=abl)
    h, n = hashlib.sha256(), 0
    try:
        with open(ein, "rb") as i:
            p = subprocess.Popen([binaer], stdin=i, stdout=subprocess.PIPE, stderr=subprocess.DEVNULL, cwd=V, env=dict(os.environ, TMPDIR=d))
            for block in iter(lambda: p.stdout.read(1 << 20), b""):
                # Pfad des Wegwerfordners darf den Vergleich nicht stoeren
                h.update(block.replace(d.encode(), b"TMP"))
                n += len(block)
            code = p.wait()
    finally:
        shutil.rmtree(d, ignore_errors=True)
    return h.hexdigest(), n, code


def main():
    a = argparse.ArgumentParser()
    a.add_argument("alt")
    a.add_argument("neu")
    a.add_argument("ref")
    a.add_argument("abl")
    a.add_argument("-n", type=int, default=2000)
    a.add_argument("module", nargs="*")
    o = a.parse_args()
    abl = os.path.abspath(o.abl)
    module = o.module or sorted(os.path.basename(p)[4:] for p in glob.glob(os.path.join(o.neu, "drv_*")) if "." not in os.path.basename(p))
    for m in module:
        if not os.path.exists(os.path.join(V, f"gen_{m}.py")):
            print(f"{m}\tOHNE_ERZEUGER", flush=True)
            continue
        ein = os.path.join(abl, "ein.txt")
        with open(ein, "wb") as f:
            g = subprocess.run([sys.executable, f"gen_{m}.py", str(o.n)], stdout=f, stderr=subprocess.DEVNULL, cwd=V)
        if g.returncode:
            print(f"{m}\tERZEUGER_FEHLER", flush=True)
            continue
        alt = summe(os.path.abspath(os.path.join(o.alt, f"drv_{m}")), ein, abl)
        neu = summe(os.path.abspath(os.path.join(o.neu, f"drv_{m}")), ein, abl)
        urteil = "GLEICH" if alt == neu else "ANDERS"
        ref = os.path.abspath(os.path.join(o.ref, f"drv_{m}"))
        cpp = "-"
        if os.path.exists(ref):
            cpp = "cpp_gleich" if summe(ref, ein, abl) == neu else "cpp_ANDERS"
        print(f"{m}\t{urteil}\t{cpp}\tbytes={neu[1]}\tende={alt[2]}/{neu[2]}", flush=True)


if __name__ == "__main__":
    main()
