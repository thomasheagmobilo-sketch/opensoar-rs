#!/bin/bash
# Vereinigte Abdeckung der Crates device_drivers, math_core, nmea (covh).
# Alle beteiligten Pruefprogramme in EINEM instrumentierten Build (target_cov, opt-level 0 wie covmess.sh),
# jedes mit seinem Generator (N Faelle, Standard 2000) und ggf. extra_<m>.sh, profraw vereinigt, kein Neubau zwischen den Laeufen.
# Aufruf: abdeckung_verein.sh [N]     Ergebnis: berichte/covh_<crate>.txt (llvm-cov show) + Zusammenfassung auf stdout.
set -e
B=$(cd "$(dirname "$0")/.." && pwd); N=${1:-2000}
export TMPDIR=/Volumes/Arbeit/bau/tmp; T=$B/target_cov; P=$TMPDIR/cov_$(basename $B)_verein; rm -rf "$P"; mkdir -p "$P"
MODS="devdrv devdrv2 devdrv3 devdrv4 devdrv5 devdrv6 devdrv7 devdrv8 devdrv9 devdrv10 vlimi math math2 kal1 nmea"
cd "$B"
args=""; for M in $MODS; do args="$args --bin drv_$M"; done
CARGO_PROFILE_RELEASE_OPT_LEVEL=0 CARGO_PROFILE_RELEASE_DEBUG=0 RUSTFLAGS="-C instrument-coverage" CARGO_TARGET_DIR=$T CARGO_BUILD_JOBS=2 nice -n 5 cargo build -q --release $args
objs=""
for M in $MODS; do cp $T/release/drv_$M $P/bin_$M; done
for M in $MODS; do
  (cd vergleich; python3 gen_$M.py $N > "$P/ein_$M.txt"; LLVM_PROFILE_FILE="$P/${M}_%p.profraw" $P/bin_$M < "$P/ein_$M.txt" > "$P/aus_$M.txt")
  if [ -x vergleich/extra_$M.sh ]; then LLVM_PROFILE_FILE="$P/${M}_x%p.profraw" vergleich/extra_$M.sh $P/bin_$M > "$P/aus_x$M.txt" || true; fi
  echo "gelaufen: $M" >&2
done
xcrun llvm-profdata merge -sparse -o "$P/m.profdata" "$P"/*.profraw
first=$P/bin_devdrv; for M in ${MODS#devdrv }; do objs="$objs -object $P/bin_$M"; done
RX='(\.cargo|rustc|/bin/)'; mkdir -p berichte
for C in device_drivers math_core nmea; do
  xcrun llvm-cov show $first $objs -instr-profile="$P/m.profdata" -show-line-counts-or-regions -show-instantiations=false -ignore-filename-regex="$RX" $B/$C/src > "$B/berichte/covh_$C.txt"
  echo "=== $C (vereinigt)"
  xcrun llvm-cov report $first $objs -instr-profile="$P/m.profdata" -ignore-filename-regex="$RX" $B/$C/src | awk '{print $1, "Regionen", $2, "verfehlt", $3, $4, "Zeilen", $8, "verfehlt", $9, $10}' | sed "s|$B/||"
done
