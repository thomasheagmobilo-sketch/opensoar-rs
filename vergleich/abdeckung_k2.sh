#!/bin/bash
# Vereinigte Abdeckung des Crates dateileser (Module k2_*). Aufruf: abdeckung_k2.sh [N] [Module]   Ergebnis: berichte/cov_k2.txt + Zusammenfassung.
# Instrumentierter Build in target_cov (danach loeschen), alle Treiber mit Generator, profraw vereinigt.
set -e
B=$(cd "$(dirname "$0")/.." && pwd); N=${1:-2000}
export TMPDIR=/Volumes/Arbeit/bau/tmp; T=$B/target_cov; P=$TMPDIR/cov_k2; rm -rf "$P"; mkdir -p "$P"
MODS="${2:-$(ls $B/vergleich/gen_k2_*.py | sed 's|.*/gen_||;s|\.py||' | tr '\n' ' ')}"
cd "$B"; args=""; for M in $MODS; do args="$args --bin drv_$M"; done
CARGO_PROFILE_RELEASE_OPT_LEVEL=0 CARGO_PROFILE_RELEASE_DEBUG=0 RUSTFLAGS="-C instrument-coverage" CARGO_TARGET_DIR=$T CARGO_BUILD_JOBS=2 nice -n 5 cargo build -q --release -p dateileser $args
objs=""; first=""
for M in $MODS; do cp $T/release/drv_$M $P/bin_$M; [ -z "$first" ] && first=$P/bin_$M || objs="$objs -object $P/bin_$M"
  (cd vergleich; python3 gen_$M.py $N > "$P/ein_$M.txt"; LLVM_PROFILE_FILE="$P/${M}_%p.profraw" $P/bin_$M < "$P/ein_$M.txt" > "$P/aus_$M.txt")
  [ -x vergleich/extra_$M.sh ] && { LLVM_PROFILE_FILE="$P/${M}_x%p.profraw" vergleich/extra_$M.sh $P/bin_$M > /dev/null || true; }
done
xcrun llvm-profdata merge -sparse -o "$P/m.profdata" "$P"/*.profraw
RX='(\.cargo|rustc|/bin/)'; mkdir -p berichte
xcrun llvm-cov show $first $objs -instr-profile="$P/m.profdata" -show-line-counts-or-regions -show-instantiations=false -ignore-filename-regex="$RX" $B/dateileser/src > berichte/cov_k2.txt
xcrun llvm-cov report $first $objs -instr-profile="$P/m.profdata" -ignore-filename-regex="$RX" $B/dateileser/src | awk '{print $1, "Regionen", $2, "verfehlt", $3, $4, "Zeilen", $8, "verfehlt", $9, $10}' | sed "s|$B/||"
