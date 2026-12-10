#!/bin/bash
# Vereinigte Abdeckung des Crates fluglogger (Module k4_logger, k4_flight) plus igc/src/cscan.rs. Aufruf: abdeckung_k4.sh [N] [Module]   Ergebnis: berichte/cov_k4.txt + Zusammenfassung.
# Instrumentierter Build in target_cov (danach loeschen), alle Treiber mit Generator, profraw vereinigt.
set -e
B=$(cd "$(dirname "$0")/.." && pwd); N=${1:-2000}
export TMPDIR=/Volumes/Arbeit/bau/tmp; T=$B/target_cov; P=$(mktemp -d $TMPDIR/cov_k4.XXXXXX)
MODS="${2:-k4_logger k4_flight}"
cd "$B"; args=""; for M in $MODS; do args="$args --bin drv_$M"; done
CARGO_PROFILE_RELEASE_OPT_LEVEL=0 CARGO_PROFILE_RELEASE_DEBUG=0 RUSTFLAGS="-C instrument-coverage" CARGO_TARGET_DIR=$T CARGO_BUILD_JOBS=2 nice -n 5 cargo build -q --release -p fluglogger $args
objs=""; first=""
for M in $MODS; do cp $T/release/drv_$M $P/bin_$M; [ -z "$first" ] && first=$P/bin_$M || objs="$objs -object $P/bin_$M"
  (cd vergleich; python3 gen_$M.py $N > "$P/ein_$M.txt"; LLVM_PROFILE_FILE="$P/${M}_%p.profraw" $P/bin_$M < "$P/ein_$M.txt" > "$P/aus_$M.txt")
  [ -x vergleich/extra_$M.sh ] && { LLVM_PROFILE_FILE="$P/${M}_x%p.profraw" vergleich/extra_$M.sh $P/bin_$M > /dev/null || true; }
done
# Einzeltests (fluglogger/tests/unit.rs): Standardkonstruktoren, Android-Zweig, IsEnabled
TB=$(CARGO_PROFILE_RELEASE_OPT_LEVEL=0 CARGO_PROFILE_RELEASE_DEBUG=0 RUSTFLAGS="-C instrument-coverage" CARGO_TARGET_DIR=$T CARGO_BUILD_JOBS=2 nice -n 5 cargo test -q --release -p fluglogger --test unit --no-run --message-format=json 2>/dev/null | python3 -c 'import sys,json
for l in sys.stdin:
    try: j=json.loads(l)
    except Exception: continue
    if j.get("executable"): print(j["executable"])' | tail -1)
cp "$TB" $P/bin_unit; objs="$objs -object $P/bin_unit"; LLVM_PROFILE_FILE="$P/unit_%p.profraw" $P/bin_unit -q > /dev/null
xcrun llvm-profdata merge -sparse -o "$P/m.profdata" "$P"/*.profraw
RX='(\.cargo|rustc|/bin/)'; mkdir -p berichte
xcrun llvm-cov show $first $objs -instr-profile="$P/m.profdata" -show-line-counts-or-regions -show-instantiations=false -ignore-filename-regex="$RX" $B/fluglogger/src $B/igc/src/cscan.rs > berichte/cov_k4.txt
xcrun llvm-cov report $first $objs -instr-profile="$P/m.profdata" -ignore-filename-regex="$RX" $B/fluglogger/src $B/igc/src/cscan.rs | awk '{print $1, "Regionen", $2, "verfehlt", $3, $4, "Zeilen", $8, "verfehlt", $9, $10}' | sed "s|$B/||"
