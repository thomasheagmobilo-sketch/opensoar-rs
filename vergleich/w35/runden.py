#!/usr/bin/env python3
"""w35: Fassungen rundenweise gegeneinander messen, Takte getrennt nach Leistungskernen (Helfer pkern.c).
Aufruf: runden.py <pkern> <eingabe> <roh.tsv> <runden> <name=treiber>...
Reihenfolge je Runde rotiert. Masse: instr (alle Befehle), takte (alle Takte, haengt von der Kernverteilung ab),
p_cpi (Takte je Befehl nur auf Leistungskernen; lastarmes Mass), norm = p_cpi * instr.
Ausgabe: Median, Spanne und die Verhaeltnisse je Runde (Median, min, max) gegen die erste Fassung."""
import statistics, subprocess, sys

pk, ein, roh, n = sys.argv[1], sys.argv[2], sys.argv[3], int(sys.argv[4])
f = [a.split("=", 1) for a in sys.argv[5:]]
w = {k: [] for k, _ in f}
with open(roh, "w") as o:
    o.write("runde\tfassung\tinstr\ttakte\tp_instr\tp_takte\n")
    for r in range(n):
        for k, t in f[r % len(f):] + f[:r % len(f)]:
            with open(ein, "rb") as i:
                p = subprocess.run([pk, t], stdin=i, stdout=subprocess.DEVNULL, stderr=subprocess.PIPE, check=True)
            v = [int(x) for x in p.stderr.split()[-4:]]
            w[k].append((v[0], v[1], v[3] / v[2], v[3] / v[2] * v[0]))
            o.write(f"{r}\t{k}\t" + "\t".join(map(str, v)) + "\n")
            o.flush()
b = w[f[0][0]]
print("fassung\tmass\tmedian\tspanne_%\tverh_median\tverh_min\tverh_max\trunden_unter_1")
for k, _ in f:
    for j, mass in enumerate(("instr", "takte", "p_cpi", "norm")):
        x = [v[j] for v in w[k]]
        q = [v[j] / u[j] for v, u in zip(w[k], b)]
        m = statistics.median(x)
        zahl = f"{m:.4f}" if j == 2 else f"{m / 1e9:.2f}"
        print(f"{k}\t{mass}\t{zahl}\t{100 * (max(x) - min(x)) / m:.1f}\t{statistics.median(q):.4f}\t{min(q):.4f}\t{max(q):.4f}\t{sum(y < 1 for y in q)}/{len(q)}")
