#!/bin/bash
# Gesamtvergleich C++-Referenz gegen Rust auf einem beliebigen Rechner (GitHub Actions, Docker, Mac).
# Gebraucht: OSRC = OpenSoar-Quellbaum, OSDEP = Ordner mit src/fmt-11.1.4, src/boost_1_87_0 und UNIX/include/MakeResource.hpp.
# Aufruf: ci_gesamt.sh [Fälle je Modul, Vorgabe 2000]   Ausgabe: eine Zeile je Modul, am Ende SUMME; Rückgabe 1 bei Abweichung.
set -u
R=$(cd "$(dirname "$0")/../.." && pwd); N=${1:-2000}; cd "$R"
: "${OSRC:?OSRC fehlt}"; : "${OSDEP:?OSDEP fehlt}"; export OSRC OSDEP
export VGL_TMP=${VGL_TMP:-$R/target/vgl_tmp}; mkdir -p "$VGL_TMP"
./vergleich/bau_ref_mac.sh 2>&1 | grep -E 'Objekte|FAIL|FEHLER|libk2e|libk4|Abbruch'  # baut libk2e/libk4 und drv_k2e_*/drv_k4_* mit
if ! cargo build --release --quiet 2>"$VGL_TMP/cargo.err"; then grep -E '^error' "$VGL_TMP/cargo.err" | head -5; echo "GESAMT: Rust-Bau fehlgeschlagen"; exit 2; fi
ges=0; bad=""
for g in vergleich/gen_${VGL_MODUL:-*}.py; do m=$(basename "$g" .py); m=${m#gen_}
  ./vergleich/vergleich.sh "$m" "$N" > "$VGL_TMP/vgl_$m.log" 2>&1; r=$(grep 'SUMME' "$VGL_TMP/vgl_$m.log" | tail -1)
  z=$(echo "$r" | grep -oE '[0-9]+' | head -1)
  echo "$m: ${r:-FEHLER keine SUMME (Abbruch Referenz oder Rust)}"
  e=$(awk -v m="$m" '$1==m{print $2}' vergleich/ci/erwartet.txt); e=${e:-0}
  if [ -z "$z" ]; then bad="$bad $m(Abbruch)"; ges=$((ges+1)); elif [ "$z" != "$e" ]; then bad="$bad $m($z statt $e)"; ges=$((ges+1)); grep -A2 '^ABWEICHUNG' "$VGL_TMP/vgl_$m.log" | head -30 | cut -c1-400
    awk '/^   C\+\+ : /{c=$0; sub(/^   C\+\+ : /,"",c)} /^   Rust: /{r=$0; sub(/^   Rust: /,"",r); n=split(c,a," "); split(r,b," "); s=""; for(i=1;i<=n;i++) if(a[i]!=b[i]) s=s" f"i"="a[i]"/"b[i]; print "FELDER C++/Rust:" s}' "$VGL_TMP/vgl_$m.log" | head -10; fi
done
echo "GESAMT unerwartete Module: $ges${bad:+ :$bad}"
[ "$ges" = 0 ]
