#!/usr/bin/env python3
"""Liest vergleich/mutanten/<welle>/erwartung.txt und prueft die Ablage.
Aufruf: mutanten_plan.py <welle> [<welle> ...]
Ausgabe (stdout, Format fuer $GITHUB_OUTPUT): mutanten=<JSON-Liste>, module=<Liste mit Leerzeichen>, anzahl=<Zahl>
Fehler in der Ablage: Meldung ::error:: und Rueckgabe 1."""
import json, os, re, subprocess, sys

R = os.path.abspath(os.path.join(os.path.dirname(__file__), "..", ".."))
MUT = os.path.join(R, "vergleich", "mutanten")
NAME = re.compile(r"^[A-Za-z0-9][A-Za-z0-9_.-]*$")
fehler = []


def binaerdateien():
    """Treiberbinaer -> Crate (aus cargo metadata, ohne Netz)."""
    md = json.loads(subprocess.check_output(
        ["cargo", "metadata", "--no-deps", "--format-version", "1", "--offline"], cwd=R))
    return {t["name"]: p["name"] for p in md["packages"] for t in p["targets"] if "bin" in t["kind"]}


def main():
    wellen = sorted(set(sys.argv[1:]))
    bins = binaerdateien() if wellen else {}
    liste = []
    for w in wellen:
        d = os.path.join(MUT, w)
        if not NAME.match(w):
            fehler.append(f"Ordnername '{w}' ungueltig (erlaubt: Buchstaben, Ziffern, _ . -)"); continue
        if not os.path.isdir(d):
            print(f"Ordner {w} gibt es nicht (mehr) - uebersprungen", file=sys.stderr); continue
        e = os.path.join(d, "erwartung.txt")
        if not os.path.isfile(e):
            fehler.append(f"{w}: erwartung.txt fehlt"); continue
        gesehen = set()
        for nr, zeile in enumerate(open(e, encoding="utf-8"), 1):
            zeile = zeile.split("#", 1)[0].strip()
            if not zeile:
                continue
            f = zeile.split()
            if len(f) < 3:
                fehler.append(f"{w}/erwartung.txt:{nr}: erwartet '<name> <modul> rot|gleich [Begruendung]'"); continue
            name, modul, erw = f[0], f[1], f[2]
            if not NAME.match(name):
                fehler.append(f"{w}/erwartung.txt:{nr}: Name '{name}' ungueltig"); continue
            if name in gesehen:
                fehler.append(f"{w}/erwartung.txt:{nr}: Name '{name}' doppelt"); continue
            gesehen.add(name)
            if erw not in ("rot", "gleich"):
                fehler.append(f"{w}/erwartung.txt:{nr}: Erwartung '{erw}' (nur rot oder gleich)"); continue
            if erw == "gleich" and len(f) < 4:
                fehler.append(f"{w}/erwartung.txt:{nr}: 'gleich' braucht eine Begruendung hinter dem dritten Feld"); continue
            if not os.path.isfile(os.path.join(d, name + ".patch")):
                fehler.append(f"{w}: {name}.patch fehlt"); continue
            if not os.path.isfile(os.path.join(R, "vergleich", f"gen_{modul}.py")):
                fehler.append(f"{w}/erwartung.txt:{nr}: Modul '{modul}' unbekannt (vergleich/gen_{modul}.py fehlt)"); continue
            if f"drv_{modul}" not in bins:
                fehler.append(f"{w}/erwartung.txt:{nr}: kein Rust-Binaer drv_{modul}"); continue
            liste.append({"id": f"{w}.{name}", "welle": w, "name": name, "modul": modul,
                          "crate": bins[f"drv_{modul}"], "erwartung": erw})
        for p in sorted(os.listdir(d)):
            if p.endswith(".patch") and p[:-6] not in gesehen:
                fehler.append(f"{w}: {p} steht nicht in erwartung.txt")
    if len(liste) > 256:   # GitHub-Matrix: hoechstens 256 Jobs, sonst bricht der Lauf still ohne Ergebnisse ab (07.12.)
        fehler.append(f"{len(liste)} Mutanten > 256 (GitHub-Matrixgrenze); Lauf per workflow_dispatch mit Eingabe welle=<ordner> teilen")
    for m in fehler:
        print(f"::error::{m}", file=sys.stderr)
    print("mutanten=" + json.dumps(liste, separators=(",", ":")))
    print("module=" + " ".join(sorted({x["modul"] for x in liste})))
    print(f"anzahl={len(liste)}")
    return 1 if fehler else 0


if __name__ == "__main__":
    sys.exit(main())
