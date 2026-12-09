#!/bin/bash
# Vereinigte Abdeckung der k16-Module (Serialiser, TypeStrings, ValidationErrorStrings, DefaultTask, TaskStore) ueber die Treiber k16_save, k16_text, k16_store.
# Aufruf: abdeckung_k16.sh [N]   Ergebnis: berichte/cov_k16.txt + Zusammenfassung.
# Instrumentierter Build in target_cov (wird nicht geloescht), alle Treiber mit Generator, profraw vereinigt. Nur die k16-Dateien werden ausgewertet.
set -e
B=$(cd "$(dirname "$0")/.." && pwd); N=${1:-2000}
export TMPDIR=/Volumes/Arbeit/bau/tmp; T=$B/target_cov; P=$(mktemp -d $TMPDIR/cov_k16.XXXXXX)
MODS="k16_save k16_text k16_store"
cd "$B"
CARGO_PROFILE_RELEASE_OPT_LEVEL=0 CARGO_PROFILE_RELEASE_DEBUG=0 RUSTFLAGS="-C instrument-coverage" CARGO_TARGET_DIR=$T CARGO_BUILD_JOBS=2 nice -n 5 cargo build -q --release --offline -p taskdateien --bin drv_k16_save --bin drv_k16_text --bin drv_k16_store
objs=""; first=""
for M in $MODS; do cp $T/release/drv_$M $P/bin_$M; [ -z "$first" ] && first=$P/bin_$M || objs="$objs -object $P/bin_$M"
  (cd vergleich; python3 gen_$M.py $N > "$P/ein_$M.txt"; LLVM_PROFILE_FILE="$P/${M}_%p.profraw" $P/bin_$M < "$P/ein_$M.txt" > "$P/aus_$M.txt")
done
xcrun llvm-profdata merge -sparse -o "$P/m.profdata" "$P"/*.profraw
RX='(\.cargo|rustc|/bin/)'; mkdir -p berichte
FILES="$B/taskdateien/src/tsk_schreiber.rs $B/taskdateien/src/type_strings.rs $B/taskdateien/src/validation_strings.rs $B/taskdateien/src/default_task.rs $B/taskdateien/src/task_store.rs"
xcrun llvm-cov show $first $objs -instr-profile="$P/m.profdata" -show-line-counts-or-regions -show-instantiations=false -ignore-filename-regex="$RX" $FILES > berichte/cov_k16.txt
xcrun llvm-cov report $first $objs -instr-profile="$P/m.profdata" -ignore-filename-regex="$RX" $FILES | awk '{print $1, "Regionen", $2, "verfehlt", $3, $4, "Zeilen", $8, "verfehlt", $9, $10}' | sed "s|$B/||"
