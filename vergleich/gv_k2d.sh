#!/bin/bash
# Gegenversuch k2d: <datei.rs> <alt> <neu> <modul> <bin> [N] [nte_fundstelle]
# Sichert per Kopie, ersetzt die n-te Fundstelle von <alt>, baut, vergleicht, stellt IMMER wieder her und prueft mit cmp.
set -u
cd "$(dirname "$0")/.."
F="$1"; OLD="$2"; NEW="$3"; M="$4"; BIN="$5"; N="${6:-200}"; NTH="${7:-1}"
export TMPDIR=/Volumes/Arbeit/bau/tmp CARGO_BUILD_JOBS=2
SAFE="$TMPDIR/gv_$(echo "$F" | tr '/' '_').orig"
cp "$F" "$SAFE"
restore() { cp "$SAFE" "$F"; touch "$F"; if cmp -s "$SAFE" "$F"; then echo "zurueck: cmp ok ($F)"; else echo "FEHLER: cmp ungleich ($F)"; fi; }
trap restore EXIT
python3 - "$F" "$OLD" "$NEW" "$NTH" <<'PY' || { echo "Muster nicht anwendbar"; exit 2; }
import sys
p,o,n,k=sys.argv[1:5]; k=int(k); s=open(p).read()
i=-1
for _ in range(k):
    i=s.find(o,i+1)
    if i<0: sys.exit(1)
open(p,'w').write(s[:i]+n+s[i+len(o):])
PY
nice -n 8 cargo build -q --release --bin "$BIN" 2>&1 | grep -E "^error" -A5 && { echo "Bau-Fehler"; exit 3; }
./vergleich/vergleich.sh "$M" "$N" 2>&1 | grep -E "SUMME" | tail -2
