#!/bin/bash
# Vereinigte Abdeckung der k8-Module (klang, Atmosphaere, TeamCode, Plane). Aufruf: abdeckung_k8.sh [N]   Ergebnis: berichte/cov_k8.txt + Zusammenfassung.
# Nicht ausgewertet: atmosphere/temperature.rs (unveraendert, Einheiten-Huelle von k6) und die Home-Teile von wegpunkte/src/settings.rs (Zeilen < 40, nicht k8).
# Instrumentierter Build in target_cov (danach loeschen), alle Treiber mit Generator, profraw vereinigt. Nur die k8-Dateien werden ausgewertet.
set -e
B=$(cd "$(dirname "$0")/.." && pwd); N=${1:-2000}
export TMPDIR=/Volumes/Arbeit/bau/tmp; T=$B/target_cov; P=$(mktemp -d $TMPDIR/cov_k8.XXXXXX)
PAIRS="klang:k8_klang basis_core:k8_atmo wegpunkte:k8_team computer:k8_plane"
cd "$B"
for PR in $PAIRS; do C=${PR%%:*}; M=${PR##*:}
  CARGO_PROFILE_RELEASE_OPT_LEVEL=0 CARGO_PROFILE_RELEASE_DEBUG=0 RUSTFLAGS="-C instrument-coverage" CARGO_TARGET_DIR=$T CARGO_BUILD_JOBS=2 nice -n 5 cargo build -q --release --offline -p $C --bin drv_$M
done
objs=""; first=""
for PR in $PAIRS; do M=${PR##*:}; cp $T/release/drv_$M $P/bin_$M; [ -z "$first" ] && first=$P/bin_$M || objs="$objs -object $P/bin_$M"
  (cd vergleich; python3 gen_$M.py $N > "$P/ein_$M.txt"; LLVM_PROFILE_FILE="$P/${M}_%p.profraw" $P/bin_$M < "$P/ein_$M.txt" > "$P/aus_$M.txt")
  [ -x vergleich/extra_$M.sh ] && { LLVM_PROFILE_FILE="$P/${M}_x%p.profraw" vergleich/extra_$M.sh $P/bin_$M > /dev/null || true; }
done
xcrun llvm-profdata merge -sparse -o "$P/m.profdata" "$P"/*.profraw
RX='(\.cargo|rustc|/bin/)'; mkdir -p berichte
FILES="$(ls $B/klang/src/*.rs | grep -v /bin/) $(ls $B/basis_core/src/atmosphere/*.rs | grep -v -e temperature.rs -e mod.rs) $B/basis_core/src/team_code.rs $B/wegpunkte/src/settings.rs $B/computer/src/plane.rs"
xcrun llvm-cov show $first $objs -instr-profile="$P/m.profdata" -show-line-counts-or-regions -show-instantiations=false -ignore-filename-regex="$RX" $FILES > berichte/cov_k8.txt
xcrun llvm-cov report $first $objs -instr-profile="$P/m.profdata" -ignore-filename-regex="$RX" $FILES | awk '{print $1, "Regionen", $2, "verfehlt", $3, $4, "Zeilen", $8, "verfehlt", $9, $10}' | sed "s|$B/||"
