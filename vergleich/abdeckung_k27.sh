#!/bin/bash
# Vereinigte Abdeckung der k27-Module (blackboard, input_events, task_event_observer) ueber die vier k27-Treiber.
# Aufruf: abdeckung_k27.sh [N]   Ergebnis: berichte/cov_k27.txt + Zusammenfassung.
# Instrumentierter Build in target_cov (wird nicht geloescht), alle drei Treiber mit Generator, profraw vereinigt. Nur die k27-Dateien werden ausgewertet.
set -e
B=$(cd "$(dirname "$0")/.." && pwd); N=${1:-2000}
export TMPDIR=/Volumes/Arbeit/bau/tmp; T=/Volumes/Arbeit/bau/tmp/tgt_cov_k27; P=$(mktemp -d $TMPDIR/cov_k27.XXXXXX)
MODS="k27_devbb k27_listener k27_input k27_taskobs"
cd "$B"
CARGO_PROFILE_RELEASE_OPT_LEVEL=0 CARGO_PROFILE_RELEASE_DEBUG=0 RUSTFLAGS="-C instrument-coverage" CARGO_TARGET_DIR=$T CARGO_BUILD_JOBS=2 nice -n 5 cargo build -q --release --offline -p eingabe -p blackboard --bin drv_k27_devbb --bin drv_k27_listener --bin drv_k27_input --bin drv_k27_taskobs
objs=""; first=""
for M in $MODS; do cp $T/release/drv_$M $P/bin_$M; [ -z "$first" ] && first=$P/bin_$M || objs="$objs -object $P/bin_$M"
  (cd vergleich; python3 gen_$M.py $N > "$P/ein_$M.txt"; LLVM_PROFILE_FILE="$P/${M}_%p.profraw" $P/bin_$M < "$P/ein_$M.txt" > "$P/aus_$M.txt")
done
xcrun llvm-profdata merge -sparse -o "$P/m.profdata" "$P"/*.profraw
RX='(\.cargo|rustc|/bin/)'; mkdir -p berichte
FILES=""; for f in blackboard/src/blackboard_listener blackboard/src/device_blackboard blackboard/src/interface_blackboard blackboard/src/live_blackboard blackboard/src/proxy_blackboard_listener blackboard/src/rate_limited_blackboard_listener blackboard/src/scope_calculated_listener blackboard/src/scope_gps_listener blackboard/src/simulator blackboard/src/ui_settings eingabe/src/input_events eingabe/src/task_event_observer; do FILES="$FILES $B/$f.rs"; done
xcrun llvm-cov show $first $objs -instr-profile="$P/m.profdata" -show-line-counts-or-regions -show-instantiations=false -ignore-filename-regex="$RX" $FILES > berichte/cov_k27.txt
xcrun llvm-cov report $first $objs -instr-profile="$P/m.profdata" -ignore-filename-regex="$RX" $FILES | awk '{print $1, "Regionen", $2, "verfehlt", $3, $4, "Zeilen", $8, "verfehlt", $9, $10}' | sed "s|$B/||"
