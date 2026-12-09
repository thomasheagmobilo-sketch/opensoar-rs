#!/bin/bash
# Vereinigte Abdeckung des Crates verfolgung (Module k7_*). Aufruf: abdeckung_k7.sh [N] [Module]   Ergebnis: berichte/cov_k7.txt + Zusammenfassung.
# Instrumentierter Build in target_cov (danach loeschen), alle Treiber mit Generator, profraw vereinigt.
set -e
B=$(cd "$(dirname "$0")/.." && pwd); N=${1:-2000}
export TMPDIR=/Volumes/Arbeit/bau/tmp; T=$B/target_cov; P=$(mktemp -d $TMPDIR/cov_k7.XXXXXX)
MODS="${2:-k7_skylines k7_lt24 k7_glue}"
cd "$B"; args=""; for M in $MODS; do args="$args --bin drv_$M"; done
CARGO_PROFILE_RELEASE_OPT_LEVEL=0 CARGO_PROFILE_RELEASE_DEBUG=0 RUSTFLAGS="-C instrument-coverage -C debug-assertions=on" CARGO_TARGET_DIR=$T CARGO_BUILD_JOBS=2 nice -n 5 cargo build -q --release -p verfolgung $args
# Einheitentests (Linux-Zweige von Key.cpp, assert-Zweige): gleiche Flags, Testprogramm der Bibliothek
TX=$(CARGO_PROFILE_RELEASE_OPT_LEVEL=0 CARGO_PROFILE_RELEASE_DEBUG=0 RUSTFLAGS="-C instrument-coverage -C debug-assertions=on" CARGO_TARGET_DIR=$T CARGO_BUILD_JOBS=2 nice -n 5 cargo test -q --release -p verfolgung --lib --no-run --message-format=json | python3 -c 'import sys,json
for l in sys.stdin:
    d=json.loads(l)
    if d.get("reason")=="compiler-artifact" and d.get("executable") and d["target"]["name"]=="verfolgung": print(d["executable"])')
cp "$TX" $P/bin_unit; LLVM_PROFILE_FILE="$P/unit_%p.profraw" $P/bin_unit -q > /dev/null
objs=""; first=""
for M in $MODS; do cp $T/release/drv_$M $P/bin_$M; [ -z "$first" ] && first=$P/bin_$M || objs="$objs -object $P/bin_$M"
  (cd vergleich; python3 gen_$M.py $N > "$P/ein_$M.txt"; LLVM_PROFILE_FILE="$P/${M}_%p.profraw" $P/bin_$M < "$P/ein_$M.txt" > "$P/aus_$M.txt")
  [ -x vergleich/extra_$M.sh ] && { LLVM_PROFILE_FILE="$P/${M}_x%p.profraw" vergleich/extra_$M.sh $P/bin_$M > /dev/null || true; }
done
objs="$objs -object $P/bin_unit"
xcrun llvm-profdata merge -sparse -o "$P/m.profdata" "$P"/*.profraw
RX='(\.cargo|rustc|/bin/)'; mkdir -p berichte
xcrun llvm-cov show $first $objs -instr-profile="$P/m.profdata" -show-line-counts-or-regions -show-instantiations=false -ignore-filename-regex="$RX" $B/verfolgung/src > berichte/cov_k7.txt
xcrun llvm-cov report $first $objs -instr-profile="$P/m.profdata" -ignore-filename-regex="$RX" $B/verfolgung/src | awk '{print $1, "Regionen", $2, "verfehlt", $3, $4, "Zeilen", $8, "verfehlt", $9, $10}' | sed "s|$B/||"
