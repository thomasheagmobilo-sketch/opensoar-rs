#!/bin/bash
# Vereinigte Abdeckung der k13-Module (k12-Module plus GlideComputer, Blackboard, TaskComputer, RouteComputer, Events)
# ueber k12-Treiber, k13_glide (erweitert in k15) UND die Rust-Unit-Tests der Bibliothek "computer" (fuer reine Rust-API ohne C++-Gegenstueck).
# Aufruf: abdeckung_k15.sh [N]   Ergebnis: berichte/cov_k15.txt + Zusammenfassung.  MODS="k13_glide" begrenzt die Treiber (schneller Lauf).
# Instrumentierter Build in target_cov (wird nicht geloescht), alle Treiber mit Generator, profraw vereinigt. Nur die k13-Dateien werden ausgewertet.
set -e
B=$(cd "$(dirname "$0")/.." && pwd); N=${1:-2000}
export TMPDIR=/Volumes/Arbeit/bau/tmp; T=$B/target_cov; P=$(mktemp -d $TMPDIR/cov_k15.XXXXXX)
MODS=${MODS:-"k12_airdata k12_trace k12_contest k13_glide"}
cd "$B"
BINS=""; for M in $MODS; do BINS="$BINS --bin drv_$M"; done
CARGO_PROFILE_RELEASE_OPT_LEVEL=0 CARGO_PROFILE_RELEASE_DEBUG=0 RUSTFLAGS="-C instrument-coverage" CARGO_TARGET_DIR=$T CARGO_BUILD_JOBS=2 nice -n 5 cargo build -q --release --offline -p computer $BINS
objs=""; first=""
for M in $MODS; do cp $T/release/drv_$M $P/bin_$M; [ -z "$first" ] && first=$P/bin_$M || objs="$objs -object $P/bin_$M"
  (cd vergleich; python3 gen_$M.py $N > "$P/ein_$M.txt"; LLVM_PROFILE_FILE="$P/${M}_%p.profraw" $P/bin_$M < "$P/ein_$M.txt" > "$P/aus_$M.txt")
done
# Unit-Tests der Bibliothek (Release, Debug-Assertions aus: #[cfg(debug_assertions)]-Tests entfallen)
TB=$(CARGO_PROFILE_RELEASE_OPT_LEVEL=0 CARGO_PROFILE_RELEASE_DEBUG=0 RUSTFLAGS="-C instrument-coverage" CARGO_TARGET_DIR=$T CARGO_BUILD_JOBS=2 nice -n 5 cargo test -q --release --offline -p computer --lib --no-run --message-format=json 2>/dev/null | python3 -c "
import sys, json
for l in sys.stdin:
    try: m = json.loads(l)
    except Exception: continue
    if m.get('reason') == 'compiler-artifact' and m.get('executable') and m.get('profile', {}).get('test'): print(m['executable'])")
cp "$TB" $P/bin_unit; objs="$objs -object $P/bin_unit"
LLVM_PROFILE_FILE="$P/unit_%p.profraw" $P/bin_unit -q > $P/aus_unit.txt 2>&1 || { tail -20 $P/aus_unit.txt; exit 1; }
xcrun llvm-profdata merge -sparse -o "$P/m.profdata" "$P"/*.profraw
RX='(\.cargo|rustc|/bin/)'; mkdir -p berichte
FILES="$B/computer/src/glide_computer_air_data.rs $B/computer/src/trace_computer.rs $B/computer/src/contest_computer.rs $B/computer/src/glide_computer.rs $B/computer/src/glide_computer_blackboard.rs $B/computer/src/task_computer.rs $B/computer/src/route_computer.rs $B/computer/src/events.rs"
xcrun llvm-cov show $first $objs -instr-profile="$P/m.profdata" -show-line-counts-or-regions -show-instantiations=false -ignore-filename-regex="$RX" $FILES > berichte/cov_k15.txt
xcrun llvm-cov report $first $objs -instr-profile="$P/m.profdata" -ignore-filename-regex="$RX" $FILES | awk '{print $1, "Regionen", $2, "verfehlt", $3, $4, "Zeilen", $8, "verfehlt", $9, $10}' | sed "s|$B/||"
echo "Verfehlte Zeilen:"; awk '/^\/.*\.rs:$/{f=$0} /^ +[0-9]+\| +0\|/{print f $0}' berichte/cov_k15.txt | sed 's|/Volumes/Arbeit/bau/opensoar_rs_k15/computer/src/||' | cut -c1-140
