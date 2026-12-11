#!/bin/bash
# Vereinigte Abdeckung der Crates engine_task und engine_contest ueber die drei eigenen Treiber (engine_task, factory, contest).
# Aufruf: abdeckung_w24.sh [N] [Ausgabekennung]   Ergebnis: berichte/cov_w24<kennung>.txt (Zaehlwert 0 = nicht erreicht) + Zusammenfassung je Datei.
set -e
B=$(cd "$(dirname "$0")/.." && pwd); N=${1:-2000}; K=${2:-}
export TMPDIR=/Volumes/Arbeit/bau/tmp; T=/Volumes/Arbeit/bau/tmp/tgt_cov_w24; P=$(mktemp -d $TMPDIR/cov_w24.XXXXXX)
MODS="engine_task factory contest"
cd "$B"
CARGO_PROFILE_RELEASE_OPT_LEVEL=0 CARGO_PROFILE_RELEASE_DEBUG=0 RUSTFLAGS="-C instrument-coverage" CARGO_TARGET_DIR=$T CARGO_BUILD_JOBS=2 nice -n 8 cargo build -q --release --offline -p engine_task -p engine_contest --bin drv_engine_task --bin drv_factory --bin drv_contest
objs=""; first=""
for M in $MODS; do cp $T/release/drv_$M $P/bin_$M; [ -z "$first" ] && first=$P/bin_$M || objs="$objs -object $P/bin_$M"
  (cd vergleich; python3 gen_$M.py $N > "$P/ein_$M.txt"; LLVM_PROFILE_FILE="$P/${M}_%p.profraw" $P/bin_$M < "$P/ein_$M.txt" > "$P/aus_$M.txt")
done
xcrun llvm-profdata merge -sparse -o "$P/m.profdata" "$P"/*.profraw
RX='(\.cargo|rustc|/bin/)'; mkdir -p berichte
xcrun llvm-cov show $first $objs -instr-profile="$P/m.profdata" -show-line-counts-or-regions -show-instantiations=false -ignore-filename-regex="$RX" $B/engine_task/src $B/engine_contest/src > berichte/cov_w24$K.txt
xcrun llvm-cov report $first $objs -instr-profile="$P/m.profdata" -ignore-filename-regex="$RX" $B/engine_task/src $B/engine_contest/src | awk '{print $1, "Regionen", $2, "verfehlt", $3, $4, "Zeilen", $8, "verfehlt", $9, $10}' | sed "s|$B/||" > berichte/cov_w24${K}_summe.txt
tail -1 berichte/cov_w24${K}_summe.txt
rm -rf "$P"
