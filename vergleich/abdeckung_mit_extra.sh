#!/bin/bash
# w16: Abdeckung eines Moduls aus Hauptlauf (gen_<modul>.py) PLUS Zusatzlauf extra_<modul>.sh (falls vorhanden).
# Voraussetzung: abdeckung.sh <baum> <modul> N <crate> lief schon (baut target_cov/release/drv_<modul>).
# Aufruf: abdeckung_mit_extra.sh <baum> <modul> [N] <crate> <dateiteil>...   -> berichte/luecken_<modul>.txt (nicht erreichte Regionen) + Zeilenbericht
set -e
B=$1; M=$2; N=$3; C=$4; shift 4
export TMPDIR=/Volumes/Arbeit/bau/tmp
BIN=$B/target_cov/release/drv_$M; P=$TMPDIR/covx_$(basename $B)_$M; rm -rf "$P"; mkdir -p "$P"
cd "$B/vergleich"
python3 gen_$M.py $N > "$P/ein.txt"
LLVM_PROFILE_FILE="$P/h_%p.profraw" $BIN < "$P/ein.txt" > /dev/null
if [ -x extra_$M.sh ]; then LLVM_PROFILE_FILE="$P/x_%p.profraw" ./extra_$M.sh $BIN > "$P/x.log" 2>&1 || true; fi
xcrun llvm-profdata merge -sparse -o "$P/m.profdata" "$P"/*.profraw
F="$B/$C/src"
xcrun llvm-cov show $BIN -instr-profile="$P/m.profdata" -show-line-counts-or-regions -ignore-filename-regex='(\.cargo|rustc|/bin/)' $F > "$B/berichte/abdeckung_${M}_extra.txt"
python3 luecken.py $BIN "$P/m.profdata" "$@" > "$B/berichte/luecken_$M.txt"
xcrun llvm-cov report $BIN -instr-profile="$P/m.profdata" -ignore-filename-regex='(\.cargo|rustc|/bin/)' $F | awk '{print $1, "Regionen", $2, "verfehlt", $3, $4, "Zeilen", $8, "verfehlt", $9, $10}' | grep -E "$(echo "$@" | tr ' ' '|')|TOTAL"
echo "nicht erreichte Regionen: $(wc -l < "$B/berichte/luecken_$M.txt")"
