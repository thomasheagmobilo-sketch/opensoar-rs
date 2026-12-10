#!/bin/bash
# Vereinigte Abdeckung der k18-Module: Cloud (verfolgung/src/cloud.rs), Units (basis_core/src/units/*, atmosphere/temperature.rs), Monitor (ueberwachung/src/monitor.rs).
# Aufruf: abdeckung_k18.sh [N]   Ergebnis: berichte/cov_k18.txt + Zusammenfassung.
# Instrumentierter Build in target_cov (wird nicht geloescht), die drei k18-Treiber mit Generator, profraw vereinigt.
set -e
B=$(cd "$(dirname "$0")/.." && pwd); N=${1:-2000}
export TMPDIR=/Volumes/Arbeit/bau/tmp; T=$B/target_cov; P=$(mktemp -d $TMPDIR/cov_k18.XXXXXX)
MODS="k18_cloud k18_units k18_monitor"
cd "$B"
CARGO_PROFILE_RELEASE_OPT_LEVEL=0 CARGO_PROFILE_RELEASE_DEBUG=0 RUSTFLAGS="-C instrument-coverage" CARGO_TARGET_DIR=$T CARGO_BUILD_JOBS=2 nice -n 5 cargo build -q --release --offline -p verfolgung -p einheiten -p ueberwachung --bin drv_k18_cloud --bin drv_k18_units --bin drv_k18_monitor
objs=""; first=""
for M in $MODS; do cp $T/release/drv_$M $P/bin_$M; [ -z "$first" ] && first=$P/bin_$M || objs="$objs -object $P/bin_$M"
  (cd vergleich; python3 gen_$M.py $N > "$P/ein_$M.txt"; LLVM_PROFILE_FILE="$P/${M}_%p.profraw" $P/bin_$M < "$P/ein_$M.txt" > "$P/aus_$M.txt")
done
xcrun llvm-profdata merge -sparse -o "$P/m.profdata" "$P"/*.profraw
RX='(\.cargo|rustc|/bin/)'; mkdir -p berichte
FILES="$B/verfolgung/src/cloud.rs $B/ueberwachung/src/monitor.rs $B/basis_core/src/atmosphere/temperature.rs"
for f in descriptor group settings system unit units units_glue units_store; do FILES="$FILES $B/basis_core/src/units/$f.rs"; done
xcrun llvm-cov show $first $objs -instr-profile="$P/m.profdata" -show-line-counts-or-regions -show-instantiations=false -ignore-filename-regex="$RX" $FILES > berichte/cov_k18.txt
xcrun llvm-cov report $first $objs -instr-profile="$P/m.profdata" -ignore-filename-regex="$RX" $FILES | awk '{print $1, "Regionen", $2, "verfehlt", $3, $4, "Zeilen", $8, "verfehlt", $9, $10}' | sed "s|$B/||"
