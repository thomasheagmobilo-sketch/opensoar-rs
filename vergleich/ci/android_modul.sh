#!/bin/bash
# Ein Modul im Android-Vergleich: vergleich.sh gegen die Android-Binaerdateien, Soll aus erwartet_android.txt.
# Aufruf: android_modul.sh <modul> [anzahl]   Umgebung: REF_DIR, RS_DIR (absolut), VGL_TMP, NMEA_ANDROID=1 (gen_nmea), ERWARTET (andere Sollliste, w33)
# Schreibt je Modul eine Ergebniszeile nach ${ERG_DIR:-.}/<modul>.txt:  modul|zeilen|abweichungen|erwartet|status|sekunden
# Rueckgabe 1 bei unerwarteter Abweichung oder Abbruch.
set -u
M=$1; N=${2:-2000}; V=$(cd "$(dirname "$0")/.." && pwd); L=${ERG_DIR:-.}/$M.log; mkdir -p "$(dirname "$L")"; t0=$(date +%s)
"$V/vergleich.sh" "$M" "$N" > "$L" 2>&1
r=$(grep 'SUMME' "$L" | tail -1); z=$(echo "$r" | grep -oE '[0-9]+' | head -1); zl=$(grep '^Zeilen gesamt' "$L" | grep -oE '[0-9]+')
e=$(awk -v m="$M" '$1==m{print $2}' "${ERWARTET:-$V/ci/erwartet_android.txt}"); e=${e:-0}
if [ -z "$z" ]; then st="ABBRUCH"; elif [ "$z" != "$e" ]; then st="ABWEICHUNG"; else st="ok"; fi
mkdir -p "${ERG_DIR:-.}"   # Ergebnisordner darf nie fehlen (Vorab-Lauf: Ergebnisdatei war einmal nicht schreibbar)
echo "$M|${zl:-?}|${z:-?}|$e|$st|$(( $(date +%s)-t0 ))" > "${ERG_DIR:-.}/$M.txt"
echo "$M: ${r:-FEHLER keine SUMME} (erwartet $e) -> $st"
if [ "$st" != ok ]; then
  [ "$st" = ABBRUCH ] && tail -15 "$L" | cut -c1-300 | sed 's/^/LOG: /'
  grep -A2 '^ABWEICHUNG' "$L" | head -30 | cut -c1-400
  awk '/^   C\+\+ : /{c=$0; sub(/^   C\+\+ : /,"",c)} /^   Rust: /{r=$0; sub(/^   Rust: /,"",r); n=split(c,a," "); split(r,b," "); s=""; for(i=1;i<=n;i++) if(a[i]!=b[i]) s=s" f"i"="a[i]"/"b[i]; print "FELDER C++/Rust:" s}' "$L" | head -10
  exit 1
fi
