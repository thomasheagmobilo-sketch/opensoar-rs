#!/bin/bash
# Lokale Messung der k19-Mutanten (Ersatz fuer die CI): Patch anwenden, Treiber bauen, Vergleich N=2000, Patch zuruecknehmen.
# Aufruf: messen_lokal.sh [Namensfilter]   Ausgabe: berichte/mutanten_k19.txt (Name Modul Erwartung Abweichungen OK|FEHLER)
R=$(cd "$(dirname "$0")/../../.." && pwd); cd "$R" || exit 1
E=vergleich/mutanten/k19/erwartung.txt; A=berichte/mutanten_k19.txt; : > "$A"
grep -v '^#' "$E" | grep "${1:-.}" | while read -r name modul erw rest; do
  p=vergleich/mutanten/k19/$name.patch
  if ! patch -s -p1 < "$p" > /dev/null; then echo "$name $modul $erw PATCHFEHLER FEHLER" >> "$A"; continue; fi
  b=$(TMPDIR=/Volumes/Arbeit/bau/tmp CARGO_BUILD_JOBS=2 nice -n 8 timeout 400 cargo build --release -p weather_core --bin drv_$modul --offline 2>&1 | grep -c '^error')
  if [ "$b" != 0 ]; then z="BAUFEHLER"; else
    z=$(cd vergleich && TMPDIR=/Volumes/Arbeit/bau/tmp timeout 300 ./vergleich.sh $modul 2000 2>&1 | grep SUMME | grep -oE '[0-9]+' | head -1); [ -z "$z" ] && z="ABBRUCH"; fi
  ok=FEHLER; if [ "$erw" = rot ]; then [ "$z" != 0 ] && ok=ok; else [ "$z" = 0 ] && ok=ok; fi
  echo "$name $modul $erw $z $ok" >> "$A"; echo "$name $modul $erw $z $ok"
  patch -s -R -p1 < "$p" > /dev/null
done
