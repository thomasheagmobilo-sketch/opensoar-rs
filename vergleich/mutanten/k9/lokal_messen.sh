#!/bin/bash
# Lokale Messung der k9-Gegenversuche: je Patch anwenden, Treiber bauen, Differenztest, Patch zuruecknehmen. Aufruf: lokal_messen.sh [N]
cd "$(dirname "$0")/../../.." || exit 1
export TMPDIR=/Volumes/Arbeit/bau/tmp CARGO_BUILD_JOBS=2; N=${1:-2000}
grep -v "^#" vergleich/mutanten/k9/erwartung.txt | while read -r name mod erw rest; do
  [ -n "${NUR:-}" ] && case " $NUR " in *" $name "*) ;; *) continue;; esac
  git apply vergleich/mutanten/k9/$name.patch || { echo "$name PATCHFEHLER"; continue; }
  b=gebaut; nice -n 8 cargo build -q --release --offline -p ueberwachung --bin drv_$mod > $TMPDIR/mut_$name.err 2>&1 || b=BAUFEHLER
  if [ $b = gebaut ]; then z=$(cd vergleich && ./vergleich.sh $mod $N 2>&1 | grep SUMME | grep -oE '[0-9]+' | head -1); else z=-; fi
  git apply -R vergleich/mutanten/k9/$name.patch
  echo "$name $mod $b abw=$z erwartet=$erw"
done
nice -n 8 cargo build -q --release --offline -p ueberwachung 2>&1 | grep -E '^error'
git diff --stat -- ueberwachung | tail -1
