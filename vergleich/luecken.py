#!/usr/bin/env python3
# w16: listet nicht erreichte Regionen (Zaehler 0) je Quelldatei aus llvm-cov export.
# Aufruf: luecken.py <binary> <profdata> <dateiteil>...   (nur Dateien, deren Pfad einen der Teile enthaelt)
import json, subprocess, sys
b, p, *teile = sys.argv[1:]
j = json.loads(subprocess.check_output(["xcrun", "llvm-cov", "export", b, "-instr-profile=" + p, "-ignore-filename-regex=(\\.cargo|rustc|/bin/)"]))
gesehen = {}
for d in j["data"]:
    for f in d["functions"]:
        for r in f["regions"]:
            l1, c1, l2, c2, n, fid, efid, kind = r
            if kind != 0:
                continue
            name = f["filenames"][fid]
            if not any(t in name for t in teile):
                continue
            gesehen.setdefault((name, l1, c1, l2, c2), []).append(n)
for (name, l1, c1, l2, c2), ns in sorted(gesehen.items()):
    if sum(ns) == 0:
        print(f"{name.split('/')[-1]}:{l1}:{c1}-{l2}:{c2}")
