#!/bin/bash
# Vereinigte Abdeckung der k19-Module (NOAADownloader, PCMet Images/Overlays, RaspCache/Configured) ueber die Treiber k19_noaa, k19_pcmet, k19_rasp.
# Aufruf: abdeckung_k19.sh [N]   Ergebnis: berichte/cov_k19.txt + Zusammenfassung.
# Instrumentierter Build in target_cov (wird nicht geloescht), alle Treiber mit Generator, profraw vereinigt. Nur die k19-Dateien werden ausgewertet.
set -e
B=$(cd "$(dirname "$0")/.." && pwd); N=${1:-2000}
export TMPDIR=/Volumes/Arbeit/bau/tmp; T=$B/target_cov; P=$(mktemp -d $TMPDIR/cov_k19.XXXXXX)
MODS="k19_noaa k19_pcmet k19_rasp"
cd "$B"
CARGO_PROFILE_RELEASE_OPT_LEVEL=0 CARGO_PROFILE_RELEASE_DEBUG=0 RUSTFLAGS="-C instrument-coverage" CARGO_TARGET_DIR=$T CARGO_BUILD_JOBS=2 nice -n 5 cargo build -q --release --offline -p weather_core --bin drv_k19_noaa --bin drv_k19_pcmet --bin drv_k19_rasp
objs=""; first=""
for M in $MODS; do cp $T/release/drv_$M $P/bin_$M; [ -z "$first" ] && first=$P/bin_$M || objs="$objs -object $P/bin_$M"
  (cd vergleich; python3 gen_$M.py $N > "$P/ein_$M.txt"; LLVM_PROFILE_FILE="$P/${M}_%p.profraw" $P/bin_$M < "$P/ein_$M.txt" > "$P/aus_$M.txt")
done
# Modultests (nicht ueber die Treiber erreichbare Zweige): instrumentierter Testlauf, Binaer als weiteres Objekt
TB=$(CARGO_PROFILE_RELEASE_OPT_LEVEL=0 CARGO_PROFILE_RELEASE_DEBUG=0 RUSTFLAGS="-C instrument-coverage" CARGO_TARGET_DIR=$T CARGO_BUILD_JOBS=2 nice -n 5 cargo test -q --release --offline -p weather_core --lib --no-run --message-format=json 2>/dev/null | python3 -c "import sys,json
for l in sys.stdin:
    try: m=json.loads(l)
    except Exception: continue
    if m.get('executable') and m.get('target',{}).get('name')=='weather_core' and m.get('profile',{}).get('test'): print(m['executable'])" | tail -1)
cp $TB $P/bin_tests; objs="$objs -object $P/bin_tests"
LLVM_PROFILE_FILE="$P/tests_%p.profraw" $P/bin_tests -q > "$P/aus_tests.txt"
xcrun llvm-profdata merge -sparse -o "$P/m.profdata" "$P"/*.profraw
RX='(\.cargo|rustc|/bin/)'; mkdir -p berichte
FILES="$B/weather_core/src/noaa_downloader.rs $B/weather_core/src/pcmet.rs $B/weather_core/src/rasp_cache.rs"
xcrun llvm-cov show $first $objs -instr-profile="$P/m.profdata" -show-line-counts-or-regions -show-instantiations=false -ignore-filename-regex="$RX" $FILES > berichte/cov_k19.txt
xcrun llvm-cov report $first $objs -instr-profile="$P/m.profdata" -ignore-filename-regex="$RX" $FILES | awk '{print $1, "Regionen", $2, "verfehlt", $3, $4, "Zeilen", $8, "verfehlt", $9, $10}' | sed "s|$B/||"
