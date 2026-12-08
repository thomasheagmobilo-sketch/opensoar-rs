#!/bin/bash
# Vergleicht C++-Referenz und Rust bit-genau. Aufruf: vergleich.sh math [anzahl]
# Umgebung (optional, absolute Pfade): REF_DIR = Ordner der C++-Treiber (Vorgabe ../ref), RS_DIR = Ordner der Rust-Treiber (Vorgabe ../target/release) - fuer den Android-Lauf (CI android.yml)
set -e; M=${1:-math}; N=${2:-2000}; D=$(dirname "$0"); cd "$D"; TMPD=$(mktemp -d ${VGL_TMP:-/Volumes/Arbeit/bau/tmp}/vgl.XXXXXX); trap 'rm -rf "$TMPD"' EXIT ; export TMPDIR="$TMPD"   # 03.12.: devdrv2/9/vlimi schreiben $TMPDIR/w8c_dl.igc - eigener Ordner je Lauf, sonst Wettlauf zwischen parallelen Vergleichen   # 01.12.: Temp-Ordner immer aufräumen (34 GB Altlast)
if [ -n "${EIN_DIR:-}" ] && [ -s "$EIN_DIR/ein_$M.txt" ]; then cp "$EIN_DIR/ein_$M.txt" $TMPD/ein_$M.txt; else python3 gen_$M.py $N > $TMPD/ein_$M.txt; fi   # EIN_DIR (optional, absolut): fertige Eingaben statt Neuerzeugung (CI gegenversuch.yml)
"${REF_DIR:-../ref}"/drv_$M < $TMPD/ein_$M.txt > $TMPD/ref_$M.txt
"${RS_DIR:-../target/release}"/drv_$M < $TMPD/ein_$M.txt > $TMPD/rs_$M.txt
if [ -s toleranz/$M.tsv ]; then   # tol1: Toleranz-Vergleich NUR mit Schema (toleranz/<modul>.tsv, Aenderung nur mit Eintrag in toleranzen.md + Zustimmung Eigentümer); sonst unveraendert der awk-Weg
  python3 toleranz.py $TMPD/ein_$M.txt $TMPD/ref_$M.txt $TMPD/rs_$M.txt toleranz/$M.tsv
else
paste -d'\t' $TMPD/ein_$M.txt $TMPD/ref_$M.txt $TMPD/rs_$M.txt | awk -F'\t' '$2!=$3{n[$1]++; split($1,a," "); f[a[1]]++; if(s[a[1]]++<3) print "ABWEICHUNG: " $1 "\n   C++ : " $2 "\n   Rust: " $3} END{t=0; for(k in f){print "  " k ": " f[k] " Abweichungen"; t+=f[k]} print "SUMME Abweichungen: " t}'
fi
if [ -x extra_$M.sh ]; then ./extra_$M.sh "${REF_DIR:-../ref}"/drv_$M > $TMPD/xref.txt 2>&1; ./extra_$M.sh "${RS_DIR:-../target/release}"/drv_$M > $TMPD/xrs.txt 2>&1
  for xf in xref xrs; do sed -E 's/(line [0-9]+: +)[0-9]+ /\1PID /' $TMPD/$xf.txt > $TMPD/$xf.n && mv $TMPD/$xf.n $TMPD/$xf.txt; done   # Linux-bash meldet "Killed" mit Prozessnummer (unterschiedlich je Lauf) - nur diese Nummer ausblenden
  if cmp -s $TMPD/xref.txt $TMPD/xrs.txt; then echo "Zusatzlauf extra_$M: gleich ($(wc -c < $TMPD/xref.txt) Byte)"; else echo "ABWEICHUNG Zusatzlauf extra_$M"; diff $TMPD/xref.txt $TMPD/xrs.txt | head -${XDIFF:-20} | cut -c1-300 | sed "s/^/   extra-diff: /"; echo "SUMME Abweichungen: 1 (Zusatzlauf)"; fi
fi
echo "Zeilen gesamt: $(wc -l < $TMPD/ein_$M.txt)"
