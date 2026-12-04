#!/bin/bash
# Abdeckung mehrerer Treiber eines Crates zusammen messen. Aufruf: covmess.sh <crate> <N> <treiber...>  (z. B. math_core 2000 math math2)
# Ausgabe: berichte/covc_<crate>.txt (Zeilen mit Zählwerten) + Zusammenfassung je Datei auf stdout.
set -e
B=$(cd "$(dirname "$0")/.." && pwd); C=$1; N=$2; shift 2
export TMPDIR=/Volumes/Arbeit/bau/tmp; T=$B/target_cov; P=$TMPDIR/cov_$(basename $B)_$C; rm -rf "$P"; mkdir -p "$P"
cd "$B"; objs=""
for M in "$@"; do
  CARGO_PROFILE_RELEASE_OPT_LEVEL=0 CARGO_PROFILE_RELEASE_DEBUG=0 RUSTFLAGS="-C instrument-coverage" CARGO_TARGET_DIR=$T CARGO_BUILD_JOBS=2 cargo build -q --release --bin drv_$M
  cp $T/release/drv_$M $P/bin_$M
  (cd vergleich; python3 gen_$M.py $N > "$P/ein_$M.txt"; LLVM_PROFILE_FILE="$P/${M}_%p.profraw" $P/bin_$M < "$P/ein_$M.txt" > "$P/aus_$M.txt")
  if [ -x vergleich/extra_$M.sh ]; then LLVM_PROFILE_FILE="$P/${M}_x%p.profraw" vergleich/extra_$M.sh $P/bin_$M > "$P/aus_x$M.txt"; fi
  objs="$objs -object $P/bin_$M"
done
xcrun llvm-profdata merge -sparse -o "$P/m.profdata" "$P"/*.profraw
first=$P/bin_$1; rest=${objs#-object $first}
RX='(\.cargo|rustc|/bin/)'
mkdir -p berichte
xcrun llvm-cov show $first $rest -instr-profile="$P/m.profdata" -show-line-counts-or-regions -show-instantiations=false -ignore-filename-regex="$RX" $B/$C/src > "$B/berichte/covc_$C.txt"
xcrun llvm-cov report $first $rest -instr-profile="$P/m.profdata" -ignore-filename-regex="$RX" $B/$C/src | awk '{print $1, "Regionen", $2, "verfehlt", $3, $4, "Zeilen", $8, "verfehlt", $9, $10}' | sed "s|$B/||"
