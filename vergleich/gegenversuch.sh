#!/bin/bash
# Gegenversuch: baut einen Fehler in eine Rust-Datei ein, baut den Treiber, laeuft den Differenztest und stellt
# die Datei danach IMMER wieder her. Aufruf: gegenversuch.sh <datei.rs> <alt> <neu> <treiber> <bin> [N]
# Ergebnis muss "SUMME Abweichungen" > 0 sein (sonst Testluecke).
set -u
cd "$(dirname "$0")/.."
F="$1"; OLD="$2"; NEW="$3"; M="$4"; BIN="$5"; N="${6:-2000}"
export TMPDIR=/Volumes/Arbeit/bau/tmp CARGO_BUILD_JOBS=2
cp "$F" "$F.gv_orig"
python3 - "$F" "$OLD" "$NEW" <<'PY'
import sys
p,o,n=sys.argv[1:4]; s=open(p).read()
assert s.count(o)==1, f"Muster {s.count(o)}x gefunden"
open(p,'w').write(s.replace(o,n))
PY
RC=$?
if [ $RC -eq 0 ]; then
  cargo build -q --release --bin "$BIN" 2>&1 | grep -E "^error" -A5
  ./vergleich/vergleich.sh "$M" "$N" 2>&1 | grep -E "SUMME|Abweichungen:" | tail -4
fi
mv "$F.gv_orig" "$F"; touch "$F"
cargo build -q --release --bin "$BIN" 2>&1 | grep -E "^error" -A5
echo "zurueck: $(git diff --stat -- "$F" | tail -1)"
