#!/usr/bin/env python3
"""w34: Wer ruft die heissen Funktionen? Eigenzeit je (Funktion, Aufrufer) aus dem Aufrufbaum von `sample`.
Aufruf: aufrufer.py <sample-Datei> <Regex der Funktion> [Tiefe=2]"""
import collections, re, sys

datei, muster = sys.argv[1], re.compile(sys.argv[2])
tiefe = int(sys.argv[3]) if len(sys.argv) > 3 else 2
t = open(datei, errors="replace").read().split("Call graph:")[1].split("Total number in stack")[0]
zeile = re.compile(r"^([ +!:|]*)(\d+) (.*?)  \(in ")
stapel, knoten = [], []   # (einzug, name, anzahl, kinder_summe, pfad)
for z in t.splitlines():
    m = zeile.match(z)
    if not m:
        continue
    e, n, name = len(m.group(1)), int(m.group(2)), re.sub(r"::h[0-9a-f]{16}$", "", m.group(3))
    while stapel and stapel[-1][0] >= e:
        stapel.pop()
    if stapel:
        stapel[-1][3] += n
    k = [e, name, n, 0, [s[1] for s in stapel]]
    stapel.append(k)
    knoten.append(k)
w = collections.Counter()
for e, name, n, kinder, pfad in knoten:
    if n - kinder > 0 and muster.search(name):
        eltern = [p for p in pfad if "DYLD-STUB" not in p][-tiefe:]
        w[" <- ".join(x[:80] for x in reversed(eltern))] += n - kinder
for k, v in w.most_common(25):
    print(v, k)
print("Summe", sum(w.values()))
