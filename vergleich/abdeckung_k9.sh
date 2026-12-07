#!/bin/bash
# Vereinigte Abdeckung der k9-Module (ueberwachung: Monitor + Operation). Aufruf: abdeckung_k9.sh [N]   Ergebnis: berichte/cov_k9.txt + Zusammenfassung.
# Ausgewertet: ueberwachung/src/monitor.rs und operation.rs. Instrumentierter Build in target_cov_k9, alle Treiber mit Generator, profraw vereinigt.
set -e
B=$(cd "$(dirname "$0")/.." && pwd); N=${1:-2000}
export TMPDIR=/Volumes/Arbeit/bau/tmp; T=$B/target_cov_k9; P=$(mktemp -d $TMPDIR/cov_k9.XXXXXX)
PAIRS="ueberwachung:k9_monitor ueberwachung:k9_operation"
cd "$B"
for PR in $PAIRS; do C=${PR%%:*}; M=${PR##*:}
  CARGO_PROFILE_RELEASE_OPT_LEVEL=0 CARGO_PROFILE_RELEASE_DEBUG=0 RUSTFLAGS="-C instrument-coverage" CARGO_TARGET_DIR=$T CARGO_BUILD_JOBS=2 nice -n 5 cargo build -q --release --offline -p $C --bin drv_$M
done
objs=""; first=""
for PR in $PAIRS; do M=${PR##*:}; cp $T/release/drv_$M $P/bin_$M; [ -z "$first" ] && first=$P/bin_$M || objs="$objs -object $P/bin_$M"
  (cd vergleich; python3 gen_$M.py $N > "$P/ein_$M.txt"; LLVM_PROFILE_FILE="$P/${M}_%p.profraw" $P/bin_$M < "$P/ein_$M.txt" > "$P/aus_$M.txt")
done
# Unit-Tests (echter ::Sleep-Zweig ohne Aufzeichnung) instrumentiert mitlaufen lassen
TB=$(CARGO_PROFILE_TEST_OPT_LEVEL=0 RUSTFLAGS="-C instrument-coverage" CARGO_TARGET_DIR=$T CARGO_BUILD_JOBS=2 nice -n 5 cargo test -q --offline -p ueberwachung --lib --no-run --message-format=json 2>/dev/null | python3 -c "import sys,json
for l in sys.stdin:
    try: j=json.loads(l)
    except Exception: continue
    if j.get('executable') and j.get('profile',{}).get('test'): print(j['executable'])" | tail -1)
cp "$TB" $P/bin_unittests; objs="$objs -object $P/bin_unittests"
LLVM_PROFILE_FILE="$P/unit_%p.profraw" $P/bin_unittests -q >/dev/null
xcrun llvm-profdata merge -sparse -o "$P/m.profdata" "$P"/*.profraw
RX='(\.cargo|rustc|/bin/)'; mkdir -p berichte
FILES="$B/ueberwachung/src/monitor.rs $B/ueberwachung/src/operation.rs"
xcrun llvm-cov show $first $objs -instr-profile="$P/m.profdata" -show-line-counts-or-regions -show-instantiations=true -ignore-filename-regex="$RX" $FILES > berichte/cov_k9.txt
xcrun llvm-cov report $first $objs -instr-profile="$P/m.profdata" -ignore-filename-regex="$RX" $FILES | awk '{print $1, "Regionen", $2, "verfehlt", $3, $4, "Zeilen", $8, "verfehlt", $9, $10}' | sed "s|$B/||"
