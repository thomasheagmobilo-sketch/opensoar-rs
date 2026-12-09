#!/bin/bash
# Abdeckung der k20-Module: luftraumleser/src/airspace_glue.rs (Treiber k20_glue), airspace_warning_copy.rs (k20_warn),
# weather_core/src/noaa_updater.rs (k20_noaa).
# Aufruf: abdeckung_k20.sh [N]   Ergebnis: berichte/cov_k20.txt + Zusammenfassung.
# Instrumentierter Build in target_cov (wird nicht geloescht), alle Treiber mit Generator, profraw vereinigt. Die Unit-Tests zaehlen hier nicht mit.
set -e
B=$(cd "$(dirname "$0")/.." && pwd); N=${1:-2000}
export TMPDIR=/Volumes/Arbeit/bau/tmp; T=$B/target_cov; P=$(mktemp -d $TMPDIR/cov_k20.XXXXXX)
MODS="k20_glue k20_warn k20_noaa"
cd "$B"
CARGO_PROFILE_RELEASE_OPT_LEVEL=0 CARGO_PROFILE_RELEASE_DEBUG=0 RUSTFLAGS="-C instrument-coverage" CARGO_TARGET_DIR=$T CARGO_BUILD_JOBS=2 nice -n 5 cargo build -q --release --offline -p luftraumleser --bin drv_k20_glue --bin drv_k20_warn -p weather_core --bin drv_k20_noaa
objs=""; first=""
for M in $MODS; do cp $T/release/drv_$M $P/bin_$M; [ -z "$first" ] && first=$P/bin_$M || objs="$objs -object $P/bin_$M"
  (cd vergleich; python3 gen_$M.py $N > "$P/ein_$M.txt"; LLVM_PROFILE_FILE="$P/${M}_%p.profraw" $P/bin_$M < "$P/ein_$M.txt" > "$P/aus_$M.txt")
done
xcrun llvm-profdata merge -sparse -o "$P/m.profdata" "$P"/*.profraw
RX='(\.cargo|rustc|/bin/)'; mkdir -p berichte
FILES="$B/luftraumleser/src/airspace_glue.rs $B/luftraumleser/src/airspace_warning_copy.rs $B/weather_core/src/noaa_updater.rs"
xcrun llvm-cov show $first $objs -instr-profile="$P/m.profdata" -show-line-counts-or-regions -show-instantiations=false -ignore-filename-regex="$RX" $FILES > berichte/cov_k20.txt
xcrun llvm-cov report $first $objs -instr-profile="$P/m.profdata" -ignore-filename-regex="$RX" $FILES | awk '{print $1, "Regionen", $2, "verfehlt", $3, $4, "Zeilen", $8, "verfehlt", $9, $10}' | sed "s|$B/||"
