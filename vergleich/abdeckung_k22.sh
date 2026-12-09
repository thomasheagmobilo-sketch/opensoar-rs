#!/bin/bash
# Vereinigte Abdeckung der k22-Module (EscapeBackslash/SystemLoad, FileCache/FileTransaction/FileMapping, BufferedPort, TTYEnumerator, ConfiguredPort) ueber die Treiber k22_text/file/bport/tty/cport plus Modultests.
# Aufruf: abdeckung_k22.sh [N]   Ergebnis: berichte/cov_k22.txt + Zusammenfassung.
# Instrumentierter Build in target_cov (wird nicht geloescht), alle Treiber mit Generator, profraw vereinigt. Nur die k22-Dateien werden ausgewertet.
set -e
B=$(cd "$(dirname "$0")/.." && pwd); N=${1:-2000}
export TMPDIR=/Volumes/Arbeit/bau/tmp; T=$B/target_cov; P=$(mktemp -d $TMPDIR/cov_k22.XXXXXX)
MODS="k22_text k22_file k22_bport k22_tty k22_cport"
cd "$B"
CARGO_PROFILE_RELEASE_OPT_LEVEL=0 CARGO_PROFILE_RELEASE_DEBUG=0 RUSTFLAGS="-C instrument-coverage" CARGO_TARGET_DIR=$T CARGO_BUILD_JOBS=2 nice -n 5 cargo build -q --release --offline -p basis_core -p dateileser -p device_drivers --bin drv_k22_text --bin drv_k22_file --bin drv_k22_bport --bin drv_k22_tty --bin drv_k22_cport
objs=""; first=""
for M in $MODS; do cp $T/release/drv_$M $P/bin_$M; [ -z "$first" ] && first=$P/bin_$M || objs="$objs -object $P/bin_$M"
  (cd vergleich; python3 gen_$M.py $N > "$P/ein_$M.txt"; LLVM_PROFILE_FILE="$P/${M}_%p.profraw" $P/bin_$M < "$P/ein_$M.txt" > "$P/aus_$M.txt")
done
# Modultests: je Crate ein instrumentierter Testlauf, Binaer als weiteres Objekt
for C in basis_core dateileser device_drivers; do
TB=$(CARGO_PROFILE_RELEASE_OPT_LEVEL=0 CARGO_PROFILE_RELEASE_DEBUG=0 RUSTFLAGS="-C instrument-coverage" CARGO_TARGET_DIR=$T CARGO_BUILD_JOBS=2 nice -n 5 cargo test -q --release --offline -p $C --lib --no-run --message-format=json 2>/dev/null | C=$C python3 -c "import sys,json,os
for l in sys.stdin:
    try: m=json.loads(l)
    except Exception: continue
    if m.get('executable') and m.get('target',{}).get('name')==os.environ['C'] and m.get('profile',{}).get('test'): print(m['executable'])" | tail -1)
cp $TB $P/bin_tests_$C; objs="$objs -object $P/bin_tests_$C"
LLVM_PROFILE_FILE="$P/tests_${C}_%p.profraw" $P/bin_tests_$C -q --test-threads=1 > "$P/aus_tests_$C.txt"
done
xcrun llvm-profdata merge -sparse -o "$P/m.profdata" "$P"/*.profraw
RX='(\.cargo|rustc|/bin/)'; mkdir -p berichte
FILES="$B/basis_core/src/escape_backslash.rs $B/basis_core/src/system_load.rs $B/dateileser/src/file_io.rs $B/dateileser/src/file_transaction.rs $B/dateileser/src/file_cache.rs $B/dateileser/src/file_mapping.rs $B/device_drivers/src/buffered_port.rs $B/device_drivers/src/tty_enumerator.rs $B/device_drivers/src/configured_port.rs"
xcrun llvm-cov show $first $objs -instr-profile="$P/m.profdata" -show-line-counts-or-regions -show-instantiations=false -ignore-filename-regex="$RX" $FILES > berichte/cov_k22.txt
# Zusammenfassung aus der Vereinigung (show): je Datei Zeilen mit Zaehler, Zeilen ohne Treffer, Regionen (^-Markierungen) ohne Treffer.
# (llvm-cov report zaehlt die Kopien der Bibliothek in jedem Test-/Treiber-Binary einzeln und meldet dort ungenutzte Funktionen; show vereinigt.)
python3 - "$B/berichte/cov_k22.txt" <<'PY'
import re, sys
cur = None; st = {}; last = None
for l in open(sys.argv[1]).read().split("\n"):
    m = re.match(r"^(/\S+\.rs):$", l)
    if m: cur = m.group(1).split("/src/")[-1]; st[cur] = [0, 0, 0, 0]; continue
    if cur is None: continue
    m = re.match(r"^\s+(\d+)\|\s*([\d.]+[kM]?)\|", l)
    if m:
        st[cur][0] += 1
        if m.group(2) == "0": st[cur][1] += 1
    else:
        for t in re.findall(r"\^([\d.]+[kM]?)", l):
            st[cur][2] += 1
            if t == "0": st[cur][3] += 1
T = [0, 0, 0, 0]
for f, v in st.items():
    print(f, "Zeilen", v[0], "ohne_Treffer", v[1], "Regionen_markiert", v[2], "davon_ohne_Treffer", v[3])
    T = [a + b for a, b in zip(T, v)]
print("SUMME Zeilen", T[0], "ohne_Treffer", T[1], "Regionen_markiert", T[2], "davon_ohne_Treffer", T[3])
PY
