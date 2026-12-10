#!/bin/bash
# Misst alle Mutanten eines Moduls einzeln: Patch anwenden, bauen, vergleichen, zuruecknehmen. Aufruf: messe.sh <modul> [anzahl]
# Umgebung wie ueblich: REF_DIR, RS_DIR (Zielordner von cargo), CARGO_TARGET_DIR. Kompilierfehler wird als BAUFEHLER gemeldet (zaehlt nicht als rot).
M=$1; N=${2:-2000}; V=$(cd "$(dirname "$0")/../.." && pwd); R=$(cd "$V/.." && pwd); cd "$R"
awk -v m="$M" '!/^#/ && $2==m{print $1, $3}' "$V/mutanten/k23/erwartung.txt" | while read n e; do
  if ! patch -s -p1 < "$V/mutanten/k23/$n.patch"; then echo "$n PATCHFEHLER"; continue; fi
  if nice -n 8 cargo build --release --offline -p infoboxen --bin drv_$M >/dev/null 2>&1; then
    out=$(bash "$V/vergleich.sh" "$M" "$N" 2>&1); z=$(echo "$out" | grep SUMME | grep -oE '[0-9]+' | head -1)
    [ -z "$z" ] && z="ABBRUCH"
    echo "$n $z erwartet=$e"
  else echo "$n BAUFEHLER"; fi
  patch -s -R -p1 < "$V/mutanten/k23/$n.patch"
done
