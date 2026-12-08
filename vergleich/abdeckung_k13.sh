#!/bin/bash
# Vereinigte Abdeckung der k13-Module (k12-Module plus GlideComputer, Blackboard, TaskComputer, RouteComputer, Events) ueber k12-Treiber und k13_glide.
# Aufruf: abdeckung_k13.sh [N]   Ergebnis: berichte/cov_k13.txt + Zusammenfassung.
# Instrumentierter Build in target_cov (wird nicht geloescht), alle drei Treiber mit Generator, profraw vereinigt. Nur die k13-Dateien werden ausgewertet.
set -e
B=$(cd "$(dirname "$0")/.." && pwd); N=${1:-2000}
export TMPDIR=/Volumes/Arbeit/bau/tmp; T=$B/target_cov; P=$(mktemp -d $TMPDIR/cov_k13.XXXXXX)
MODS="k12_airdata k12_trace k12_contest k13_glide"
cd "$B"
CARGO_PROFILE_RELEASE_OPT_LEVEL=0 CARGO_PROFILE_RELEASE_DEBUG=0 RUSTFLAGS="-C instrument-coverage" CARGO_TARGET_DIR=$T CARGO_BUILD_JOBS=2 nice -n 5 cargo build -q --release --offline -p computer --bin drv_k12_airdata --bin drv_k12_trace --bin drv_k12_contest --bin drv_k13_glide
objs=""; first=""
for M in $MODS; do cp $T/release/drv_$M $P/bin_$M; [ -z "$first" ] && first=$P/bin_$M || objs="$objs -object $P/bin_$M"
  (cd vergleich; python3 gen_$M.py $N > "$P/ein_$M.txt"; LLVM_PROFILE_FILE="$P/${M}_%p.profraw" $P/bin_$M < "$P/ein_$M.txt" > "$P/aus_$M.txt")
done
xcrun llvm-profdata merge -sparse -o "$P/m.profdata" "$P"/*.profraw
RX='(\.cargo|rustc|/bin/)'; mkdir -p berichte
FILES="$B/computer/src/glide_computer_air_data.rs $B/computer/src/trace_computer.rs $B/computer/src/contest_computer.rs $B/computer/src/glide_computer.rs $B/computer/src/glide_computer_blackboard.rs $B/computer/src/task_computer.rs $B/computer/src/route_computer.rs $B/computer/src/events.rs"
xcrun llvm-cov show $first $objs -instr-profile="$P/m.profdata" -show-line-counts-or-regions -show-instantiations=false -ignore-filename-regex="$RX" $FILES > berichte/cov_k13.txt
xcrun llvm-cov report $first $objs -instr-profile="$P/m.profdata" -ignore-filename-regex="$RX" $FILES | awk '{print $1, "Regionen", $2, "verfehlt", $3, $4, "Zeilen", $8, "verfehlt", $9, $10}' | sed "s|$B/||"
