#!/usr/bin/env python3
"""w34: mehrere Fassungen desselben Treibers abwechselnd messen (gleiche Maschinenlast fuer alle).
Aufruf: ab.py [-r LAEUFE=5] <eingabe> <treiber>...
Je Fassung Median und Spanne von "instructions retired" und "cycles elapsed" (`/usr/bin/time -l`),
dazu das Verhaeltnis zur ersten Fassung. Leerlauf wird hier nicht abgezogen."""
import argparse, os, re, statistics, subprocess


def lauf(treiber, eingabe):
    with open(eingabe, "rb") as i:
        p = subprocess.run(["/usr/bin/time", "-l", treiber], stdin=i, stdout=subprocess.DEVNULL, stderr=subprocess.PIPE, check=True)
    t = p.stderr.decode(errors="replace")
    return [int(re.search(r"(\d+)\s+" + k, t).group(1)) for k in ("instructions retired", "cycles elapsed")]


def main():
    a = argparse.ArgumentParser()
    a.add_argument("-r", type=int, default=5)
    a.add_argument("eingabe")
    a.add_argument("treiber", nargs="+")
    o = a.parse_args()
    w = [[] for _ in o.treiber]
    for _ in range(o.r):
        for k, t in enumerate(o.treiber):
            w[k].append(lauf(t, o.eingabe))
    basis = None
    print("fassung\tinstr\tinstr/erste\tspanne_%\ttakte\ttakte/erste\tspanne_%")
    for t, m in zip(o.treiber, w):
        werte = [(statistics.median(s), 100.0 * (max(s) - min(s)) / statistics.median(s)) for s in zip(*m)]
        basis = basis or werte
        name = os.path.join(os.path.basename(os.path.dirname(t)), os.path.basename(t))
        print(name + "".join(f"\t{v:.0f}\t{v / b[0]:.4f}\t{s:.1f}" for (v, s), b in zip(werte, basis)))


if __name__ == "__main__":
    main()
