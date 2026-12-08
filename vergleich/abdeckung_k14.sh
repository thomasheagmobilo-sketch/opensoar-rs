#!/bin/bash
# Vereinigte Abdeckung der k14-Module (Nano, LX Eos/Era, CaiGpsNav, Vega-Volatile, NMEAReader, DumpPort).
# Aufruf: abdeckung_k14.sh [N]   Ergebnis: berichte/cov_k14.txt + Zusammenfassung.
# Instrumentierter Build in target_cov (wird nicht geloescht), alle fuenf Treiber mit Generator, profraw vereinigt. Nur die k14-Dateien werden ausgewertet.
set -e
B=$(cd "$(dirname "$0")/.." && pwd); N=${1:-2000}
export TMPDIR=/Volumes/Arbeit/bau/tmp; T=$B/target_cov; P=$(mktemp -d $TMPDIR/cov_k14.XXXXXX)
MODS="k14_klein k14_nmear k14_dump k14_nano k14_eos k14_md"
cd "$B"
CARGO_PROFILE_RELEASE_OPT_LEVEL=0 CARGO_PROFILE_RELEASE_DEBUG=0 RUSTFLAGS="-C instrument-coverage" CARGO_TARGET_DIR=$T CARGO_BUILD_JOBS=2 nice -n 5 cargo build -q --release --offline -p device_drivers --bin drv_k14_klein --bin drv_k14_nmear --bin drv_k14_dump --bin drv_k14_nano --bin drv_k14_eos --bin drv_k14_md
objs=""; first=""
for M in $MODS; do cp $T/release/drv_$M $P/bin_$M; [ -z "$first" ] && first=$P/bin_$M || objs="$objs -object $P/bin_$M"
  (cd vergleich; python3 gen_$M.py $N > "$P/ein_$M.txt"; LLVM_PROFILE_FILE="$P/${M}_%p.profraw" $P/bin_$M < "$P/ein_$M.txt" > "$P/aus_$M.txt")
done
xcrun llvm-profdata merge -sparse -o "$P/m.profdata" "$P"/*.profraw
RX='(\.cargo|rustc|/bin/)'; mkdir -p berichte
FILES=""; for f in crc8 lx_eos_declare lx_eos_download nano_declare nano_logger nmea_reader dump_port cai_gps_nav vega_volatile multiple_devices; do FILES="$FILES $B/device_drivers/src/$f.rs"; done
xcrun llvm-cov show $first $objs -instr-profile="$P/m.profdata" -show-line-counts-or-regions -show-instantiations=false -ignore-filename-regex="$RX" $FILES > berichte/cov_k14.txt
xcrun llvm-cov report $first $objs -instr-profile="$P/m.profdata" -ignore-filename-regex="$RX" $FILES | awk '{print $1, "Regionen", $2, "verfehlt", $3, $4, "Zeilen", $8, "verfehlt", $9, $10}' | sed "s|$B/||"
