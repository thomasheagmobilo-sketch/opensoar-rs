#!/usr/bin/env python3
"""w34: Instruktionen und Takte C++-Referenz gegen Rust je Differenztest-Modul (macOS, /usr/bin/time -l).
Aufruf: messen.py [-n N] [-r LAEUFE] [-o TSV] modul...
Umgebung: REF_DIR (C++-Treiber), RS_DIR (Rust-Treiber), EIN_DIR (Ablage Eingaben und Ausgaben).
Je Modul: Eingabe aus vergleich/gen_<modul>.py N; je Lauf beide Seiten abwechselnd; dazu Leerlauf (leere Eingabe),
der abgezogen wird. Ausgabe: Median, Spanne (min-max) in % und Zahl abweichender Ausgabezeilen."""
import argparse, os, re, statistics, subprocess, sys

V = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
R = os.path.dirname(V)
REF = os.environ.get("REF_DIR", os.path.join(R, "ref"))
RS = os.environ.get("RS_DIR", os.path.join(R, "target/release"))
EIN = os.environ.get("EIN_DIR", os.path.join(os.environ.get("TMPDIR", "/tmp"), "w34ein"))


def lauf(binaer, ein, aus):
    env = dict(os.environ, TMPDIR=EIN)
    with open(ein, "rb") as i, open(aus, "wb") as o:
        p = subprocess.run(["/usr/bin/time", "-l", binaer], stdin=i, stdout=o, stderr=subprocess.PIPE, cwd=V, env=env)
    t = p.stderr.decode("utf-8", "replace")
    if p.returncode:
        sys.exit(f"Treiber {binaer} endet mit {p.returncode}: {t[:400]}")
    return (int(re.search(r"(\d+)\s+instructions retired", t).group(1)),
            int(re.search(r"(\d+)\s+cycles elapsed", t).group(1)))


def main():
    a = argparse.ArgumentParser()
    a.add_argument("-n", type=int, default=2000)
    a.add_argument("-r", type=int, default=3)
    a.add_argument("-o")
    a.add_argument("module", nargs="+")
    o = a.parse_args()
    os.makedirs(EIN, exist_ok=True)
    leer = os.path.join(EIN, "leer.txt")
    open(leer, "w").close()
    kopf = ["modul", "n", "zeilen", "instr_cpp", "instr_rs", "instr_rs/cpp", "takte_cpp", "takte_rs", "takte_rs/cpp",
            "spanne_instr_%", "spanne_takte_%", "abweichungen"]
    print("\t".join(kopf), flush=True)
    for m in o.module:
        ein = os.path.join(EIN, f"ein_{m}_{o.n}.txt")
        if not os.path.exists(ein):
            with open(ein, "wb") as f:
                subprocess.run([sys.executable, f"gen_{m}.py", str(o.n)], stdout=f, cwd=V, check=True)
        seiten = {"cpp": os.path.join(REF, f"drv_{m}"), "rs": os.path.join(RS, f"drv_{m}")}
        w = {s: [] for s in seiten}
        l = {s: [] for s in seiten}
        for i in range(o.r):
            for s in (("cpp", "rs") if i % 2 == 0 else ("rs", "cpp")):
                w[s].append(lauf(seiten[s], ein, os.path.join(EIN, f"aus_{m}_{s}.txt")))
                l[s].append(lauf(seiten[s], leer, os.devnull))
        netto, spanne = {}, [0.0, 0.0]
        for s in seiten:
            for k in (0, 1):
                x = [v[k] for v in w[s]]
                med = statistics.median(x)
                netto[s, k] = med - statistics.median(v[k] for v in l[s])
                spanne[k] = max(spanne[k], 100.0 * (max(x) - min(x)) / med)
        with open(os.path.join(EIN, f"aus_{m}_cpp.txt"), "rb") as f1, open(os.path.join(EIN, f"aus_{m}_rs.txt"), "rb") as f2:
            x, y = f1.read().split(b"\n"), f2.read().split(b"\n")
        ab = sum(p != q for p, q in zip(x, y)) + abs(len(x) - len(y))
        with open(ein, "rb") as f:
            zeilen = f.read().count(b"\n")
        z = [m, o.n, zeilen,
             int(netto["cpp", 0]), int(netto["rs", 0]), f"{netto['rs', 0] / netto['cpp', 0]:.3f}",
             int(netto["cpp", 1]), int(netto["rs", 1]), f"{netto['rs', 1] / netto['cpp', 1]:.3f}",
             f"{spanne[0]:.1f}", f"{spanne[1]:.1f}", ab]
        t = "\t".join(map(str, z))
        print(t, flush=True)
        if o.o:
            with open(o.o, "a") as f:
                f.write(t + "\n")


if __name__ == "__main__":
    main()
