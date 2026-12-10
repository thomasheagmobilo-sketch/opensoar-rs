#!/bin/bash
# Tempo-Messung C++-Referenz gegen Rust, abwechselnd im Wechsel. Aufruf: bench.sh <modul> [wiederholungen=31]
# Umgebung (alle optional): REF_DIR (C++-Treiber, Vorgabe ../ref), RS_DIR (Rust-Treiber, Vorgabe ../target/release),
#   OUT (Ausgabeordner, Vorgabe ./bench_out), JOB (Kennung in der Tabelle), BENCH_CPU (Kern fuer taskset, Vorgabe 2), ARTEN (nur diese Arten, Leerzeichen-Liste)
# Eingaben je Modul: vergleich/bench/<modul>_basis.txt (Aufbau ohne "finish") und vergleich/bench/<modul>.arten
set -u
M=${1:?Modul fehlt}; N=${2:-31}
V=$(cd "$(dirname "$0")" && pwd); R=$(cd "$V/.." && pwd)
REF_DIR=${REF_DIR:-$R/ref}; RS_DIR=${RS_DIR:-$R/target/release}; OUT=${OUT:-$PWD/bench_out}; JOB=${JOB:-lokal}
mkdir -p "$OUT"; T=$(mktemp -d "${TMPDIR:-/tmp}/bench.XXXXXX")
BASIS=$V/bench/${M}_basis.txt; ARTEN_DATEI=$V/bench/$M.arten
CPP=$REF_DIR/drv_$M; RS=$RS_DIR/drv_$M
for f in "$BASIS" "$ARTEN_DATEI" "$CPP" "$RS"; do [ -e "$f" ] || { echo "FEHLT: $f" >&2; exit 2; }; done
# Vorprobe: beide Treiber muessen laufen und eine BENCH-Zeile liefern, sonst rot (Fehler nicht verschlucken)
VP=$(mktemp "${TMPDIR:-/tmp}/benchvp.XXXXXX"); { cat "$BASIS"; echo "bench $(awk '!/^#/ && NF {print $1; exit}' "$ARTEN_DATEI") 1 1000"; echo finish; } > "$VP"
for b in "$CPP" "$RS"; do "$b" < "$VP" > "$VP.o" 2> "$VP.e" || { echo "::error::Treiber laeuft nicht: $b"; head -5 "$VP.e"; exit 3; }
  grep -q '^BENCH ' "$VP.o" || { echo "::error::keine BENCH-Zeile von $b"; head -5 "$VP.o" "$VP.e"; exit 3; }; done
rm -f "$VP" "$VP.o" "$VP.e"

CPU=${BENCH_CPU:-2}; PIN=""
if command -v taskset >/dev/null 2>&1; then
  [ "$(nproc 2>/dev/null || echo 1)" -gt "$CPU" ] || CPU=0
  PIN="taskset -c $CPU"; PINTXT="taskset -c $CPU"
else PINTXT="nein (kein taskset)"; fi
PERF=""; PERFTXT="nein (perf fehlt)"
if command -v perf >/dev/null 2>&1; then
  if perf stat -x, -e instructions -o "$T/p.t" true 2>/dev/null && grep -Eq '^[0-9]+,' "$T/p.t"; then PERF=perf; PERFTXT="ja"
  else PERFTXT="nein (perf stat -e instructions nicht erlaubt: $(head -c 80 "$T/p.t" 2>/dev/null | tr '\n' ' '))"; fi
fi
CPUMODELL=$(lscpu 2>/dev/null | sed -n 's/^Model name:[[:space:]]*//p' | head -1); [ -n "$CPUMODELL" ] || CPUMODELL=$(sysctl -n machdep.cpu.brand_string 2>/dev/null || uname -m)
KERNE=$(nproc 2>/dev/null || sysctl -n hw.ncpu 2>/dev/null || echo "?")

# eine Eingabe je Art
mkin() { { cat "$BASIS"; [ "$2" != "-" ] && echo "bench $1 $2 $3"; echo finish; } > "$4"; }
lauf() {  # lauf <binaer> <eingabe> <ausgabe>
  if [ -n "${TIMEOUT:-}" ]; then $TIMEOUT 600 $PIN "$1" < "$2" > "$3" 2>/dev/null; else $PIN "$1" < "$2" > "$3" 2>/dev/null; fi; }
TIMEOUT=""; command -v timeout >/dev/null && TIMEOUT=timeout; [ -n "$TIMEOUT" ] || { command -v gtimeout >/dev/null && TIMEOUT=gtimeout; }
holeb() { grep -m1 '^BENCH ' "$1" | awk '{print $3 "\t" $4}'; }   # Median-ns je Einheit, Pruefsumme

: > "$T/roh.tsv"; : > "$T/instr.tsv"
while read -r art nops reps einh abzug; do
  case "$art" in ''|\#*) continue;; esac
  [ -z "${ARTEN:-}" ] || case " $ARTEN " in *" $art "*) ;; *) continue;; esac
  mkin "$art" "$reps" "$nops" "$T/in_$art.txt"
  for s in cpp rs; do b=$CPP; [ $s = rs ] && b=$RS; lauf "$b" "$T/in_$art.txt" "$T/w_$s.txt"; lauf "$b" "$T/in_$art.txt" "$T/w_$s.txt"; done  # Aufwaermen (2x je Seite)
  for i in $(seq 1 "$N"); do
    if [ $((i % 2)) = 1 ]; then ord="cpp rs"; else ord="rs cpp"; fi   # Reihenfolge wechselt je Runde
    for s in $ord; do b=$CPP; [ $s = rs ] && b=$RS
      lauf "$b" "$T/in_$art.txt" "$T/o.txt"; printf '%s\t%s\t%s\t%s\n' "$art" "$s" "$i" "$(holeb "$T/o.txt")" >> "$T/roh.tsv"
    done
  done
  if [ -n "$PERF" ]; then   # Instruktionen: Prozess mit Messung minus Prozess nur mit Aufbau (bzw. Abzugs-Art), je Einheit
    # tempo3: 5. Spalte der .arten = Abzugs-Art (z. B. matgen: nur die Eingabematrizen erzeugen). Ohne sie steckt bei
    # tdata/ovtile fast nur das Erzeugen der Matrizen in der Zahl (ausserhalb der Zeitmessung), nicht der gemessene Kern.
    if [ -n "${abzug:-}" ]; then mkin "$abzug" "$reps" "$nops" "$T/in_basis.txt"; else { cat "$BASIS"; echo finish; } > "$T/in_basis.txt"; fi
    for s in cpp rs; do b=$CPP; [ $s = rs ] && b=$RS
      ia=$($PERF stat -x, -e instructions -o "$T/pa.t" $PIN "$b" < "$T/in_$art.txt" > /dev/null 2>&1; awk -F, '/instructions/{print $1}' "$T/pa.t" | head -1)
      ib=$($PERF stat -x, -e instructions -o "$T/pb.t" $PIN "$b" < "$T/in_basis.txt" > /dev/null 2>&1; awk -F, '/instructions/{print $1}' "$T/pb.t" | head -1)
      printf '%s\t%s\t%s\t%s\t%s\t%s\n' "$art" "$s" "${ia:-0}" "${ib:-0}" "$reps" "$einh" >> "$T/instr.tsv"
    done
  fi
done < "$ARTEN_DATEI"

python3 -I - "$T" "$OUT" "$M" "$JOB" "$CPUMODELL" "$KERNE" "$PINTXT" "$PERFTXT" "$N" <<'PY'
import sys, statistics as st, collections
T, OUT, M, JOB, CPU, KERNE, PIN, PERF, N = sys.argv[1:10]
d = collections.OrderedDict(); sink = {}
for l in open(T + "/roh.tsv"):
    f = l.rstrip("\n").split("\t")
    if len(f) < 5 or not f[3]: continue
    art, s, i, ns, sk = f[0], f[1], f[2], float(f[3]), f[4]
    d.setdefault(art, {"cpp": [], "rs": []})[s].append(ns); sink.setdefault(art, {}).setdefault(s, set()).add(sk)
ins = {}
for l in open(T + "/instr.tsv"):
    a, s, ia, ib, reps, einh = l.rstrip("\n").split("\t")
    ins[(a, s)] = max(0.0, (float(ia) - float(ib)) / (float(reps) * float(einh))) if float(ia) > 0 else None
def q(v):
    v = sorted(v)
    if len(v) < 4: return st.median(v), 0.0
    c = st.quantiles(v, n=4, method="inclusive"); return st.median(v), c[2] - c[0]
rows = []
for art, e in d.items():
    if not e["cpp"] or not e["rs"]: continue
    mc, ic = q(e["cpp"]); mr, ir = q(e["rs"])
    ok = "ja" if sink[art].get("cpp") == sink[art].get("rs") and len(sink[art].get("cpp", [])) == 1 else "NEIN"
    ic_, ir_ = ins.get((art, "cpp")), ins.get((art, "rs"))
    rows.append((JOB, CPU, M, art, mc, ic, mr, ir, mr / mc if mc else float("nan"), len(e["cpp"]), ok, ic_, ir_))
H = ["job", "cpu", "modul", "art", "cpp_med_ns", "cpp_iqr_ns", "rust_med_ns", "rust_iqr_ns", "faktor_rust_cpp", "n", "pruefsumme_gleich", "instr_cpp", "instr_rust"]
f6 = lambda x: "" if x is None else "%.1f" % x
with open(f"{OUT}/bench_{M}_{JOB}.tsv", "w") as o:
    o.write("\t".join(H) + "\n")
    for r in rows: o.write("\t".join([r[0], r[1], r[2], r[3], "%.0f" % r[4], "%.0f" % r[5], "%.0f" % r[6], "%.0f" % r[7], "%.3f" % r[8], str(r[9]), r[10], f6(r[11]), f6(r[12])]) + "\n")
md = [f"### bench {M} - {JOB}", "", f"CPU: {CPU} ({KERNE} Kerne) · Kernbindung: {PIN} · perf instructions: {PERF} · Runden: {N}, abwechselnd", "",
      "| Art | C++ Median ns | IQR | Rust Median ns | IQR | Faktor Rust/C++ | Pruefsumme gleich | Instr C++ | Instr Rust |", "|---|---|---|---|---|---|---|---|---|"]
for r in rows:
    md.append("| %s | %.0f | %.0f | %.0f | %.0f | %.3f | %s | %s | %s |" % (r[3], r[4], r[5], r[6], r[7], r[8], r[10], f6(r[11]) or "-", f6(r[12]) or "-"))
md += ["", "ns je Einheit (Kachel bzw. Abfrage bzw. Linie bzw. Fuellung), IQR = Interquartilsabstand der " + N + " Prozessmediane."]
open(f"{OUT}/bench_{M}_{JOB}.md", "w").write("\n".join(md) + "\n")
print("\n".join(md))
if not rows:
    print("::error::keine Messzeilen (alle Arten leer)"); sys.exit(4)
if any(r[10] != "ja" for r in rows):
    print("::error::Pruefsumme C++/Rust ungleich"); sys.exit(5)
PY
rc=$?
if [ -n "${GITHUB_STEP_SUMMARY:-}" ]; then cat "$OUT/bench_${M}_${JOB}.md" >> "$GITHUB_STEP_SUMMARY"; echo >> "$GITHUB_STEP_SUMMARY"; fi
rm -f "$T"/*.txt "$T"/*.t "$T"/*.tsv; rmdir "$T" 2>/dev/null
exit $rc
