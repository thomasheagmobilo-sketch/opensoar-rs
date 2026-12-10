#!/bin/bash
# w33: Ueberlaufpruefung. Differenzlauf aller Module mit Rust-Treibern, die mit RUSTFLAGS="-C overflow-checks=on" gebaut sind.
# Aufruf: ueberlauf.sh [anzahl] [modul ...]   (ohne Module: alle vergleich/gen_*.py)
# Umgebung: REF_DIR, RS_DIR (absolut), VGL_TMP, ERG_DIR (absolut), ERWARTET (Vorgabe erwartet_android.txt), NMEA_ANDROID, SCHERBE=i/n (i ab 1)
# Rueckgabe 1 bei Panik (Rueckgabe 101), Abbruch, unerwarteter Abweichung oder leerer Modulliste (eine leere SCHERBE allein ist gruen).
# Ob die Pruefung wirklich eingebaut ist, belegt die Gegenprobe (ueberlauf_gegenprobe.sh), nicht dieses Skript.
set -u -o pipefail
V=$(cd "$(dirname "$0")/.." && pwd); N=${1:-2000}; [ $# -gt 0 ] && shift
: "${REF_DIR:?REF_DIR fehlt}"; : "${RS_DIR:?RS_DIR fehlt}"; export REF_DIR RS_DIR
export ERG_DIR=${ERG_DIR:?ERG_DIR fehlt}; mkdir -p "$ERG_DIR"
if [ $# -gt 0 ]; then mods="$*"; else mods=$(cd "$V" && ls gen_*.py | sed 's/^gen_//; s/\.py$//'); fi
alle=$(printf '%s\n' $mods | grep -c .)
if [ -n "${SCHERBE:-}" ]; then mods=$(printf '%s\n' $mods | awk -v i="${SCHERBE%/*}" -v n="${SCHERBE#*/}" '(NR-1)%n==i-1'); fi
n=0; rot=""
for m in $mods; do
  n=$((n+1))
  rm -f "$ERG_DIR/$m.log"
  rc=0; "$V/ci/android_modul.sh" "$m" "$N" > "$ERG_DIR/$m.aus" 2>&1 || rc=$?
  panik=$(grep -h -m3 -E 'panicked at|with overflow|PANIK' "$ERG_DIR/$m.log" 2>/dev/null) || true
  if [ "$rc" != 0 ] || [ -n "$panik" ]; then
    rot="$rot $m"; cut -c1-400 "$ERG_DIR/$m.aus"
    [ -n "$panik" ] && printf '%s\n' "$panik" | cut -c1-300 | sed "s/^/PANIK $m: /"
  else head -1 "$ERG_DIR/$m.aus"
  fi
done
echo "UEBERLAUF: $n Module geprueft, rot:${rot:- keine}"
[ "$alle" -gt 0 ] && [ -z "$rot" ]
