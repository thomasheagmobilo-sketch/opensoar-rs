#!/bin/bash
# Vereinigte Abdeckung der k21-Module (eingabe, ohne tabellen.rs) ueber die drei k21-Treiber.
# Aufruf: abdeckung_k21.sh [N]   Ergebnis: berichte/cov_k21.txt + Zusammenfassung.
# Instrumentierter Build in target_cov (wird nicht geloescht), alle drei Treiber mit Generator, profraw vereinigt. Nur die k21-Dateien werden ausgewertet.
set -e
B=$(cd "$(dirname "$0")/.." && pwd); N=${1:-2000}
export TMPDIR=/Volumes/Arbeit/bau/tmp; T=$B/target_cov; P=$(mktemp -d $TMPDIR/cov_k21.XXXXXX)
MODS="k21_input k21_queue k21_linie"
cd "$B"
CARGO_PROFILE_RELEASE_OPT_LEVEL=0 CARGO_PROFILE_RELEASE_DEBUG=0 RUSTFLAGS="-C instrument-coverage" CARGO_TARGET_DIR=$T CARGO_BUILD_JOBS=2 nice -n 5 cargo build -q --release --offline -p eingabe --bin drv_k21_input --bin drv_k21_queue --bin drv_k21_linie
objs=""; first=""
for M in $MODS; do cp $T/release/drv_$M $P/bin_$M; [ -z "$first" ] && first=$P/bin_$M || objs="$objs -object $P/bin_$M"
  (cd vergleich; python3 gen_$M.py $N > "$P/ein_$M.txt"; LLVM_PROFILE_FILE="$P/${M}_%p.profraw" $P/bin_$M < "$P/ein_$M.txt" > "$P/aus_$M.txt")
done
xcrun llvm-profdata merge -sparse -o "$P/m.profdata" "$P"/*.profraw
RX='(\.cargo|rustc|/bin/)'; mkdir -p berichte
FILES=""; for f in input_parser input_config input_keys input_lookup input_defaults input_queue line_splitter buffered_reader; do FILES="$FILES $B/eingabe/src/$f.rs"; done
xcrun llvm-cov show $first $objs -instr-profile="$P/m.profdata" -show-line-counts-or-regions -show-instantiations=false -ignore-filename-regex="$RX" $FILES > berichte/cov_k21.txt
xcrun llvm-cov report $first $objs -instr-profile="$P/m.profdata" -ignore-filename-regex="$RX" $FILES | awk '{print $1, "Regionen", $2, "verfehlt", $3, $4, "Zeilen", $8, "verfehlt", $9, $10}' | sed "s|$B/||"
