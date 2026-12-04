#!/bin/bash
# einzel3 (mut3: Lauf mit eigenem TMPDIR, Einzel-Bin-Bau). Einzelmutant: einzel.sh <baum> <crate> <modul> <datei rel.> <zeile> <alt> <neu> <eingabe> <referenz>
# ersetzt in Zeile das erste Vorkommen von <alt> durch <neu>, baut, vergleicht bitgenau, stellt die Datei IMMER wieder her.
B=$1; C=$2; M=$3; F=$4; Z=$5; A=$6; N=$7; IN=$8; REF=$9
export TMPDIR=/Volumes/Arbeit/bau/tmp CARGO_BUILD_JOBS=2
cp "$B/$F" "$B/$F.orig_einzel" || exit 9
# touch: sonst haelt cargo wegen der alten Zeitmarke das Mutanten-Binary fuer aktuell (so am 03.12. beobachtet)
trap 'mv "$B/$F.orig_einzel" "$B/$F"; touch "$B/$F"' EXIT
python3 - "$B/$F" "$Z" "$A" "$N" <<'P' || exit 8
import sys
p,z,a,n=sys.argv[1],int(sys.argv[2]),sys.argv[3],sys.argv[4]
L=open(p).read().split('\n'); assert a in L[z-1], 'alt nicht in Zeile: '+L[z-1]
L[z-1]=L[z-1].replace(a,n,1); open(p,'w').write('\n'.join(L))
P
(cd "$B" && cargo build --release -p $C --bin drv_$M 2>&1 | grep -E '^error' | head -2)
OUT=$(mktemp /Volumes/Arbeit/bau/tmp/ez.XXXXXX)
RD=$(mktemp -d /Volumes/Arbeit/bau/tmp/ezr.XXXXXX); (cd $RD; TMPDIR=$RD "$B/target/release/drv_$M" < "$IN" > $OUT 2>/dev/null); rm -rf $RD
if cmp -s $OUT "$REF"; then echo "UEBERLEBT $F:$Z"; else echo "ROT $F:$Z ($(cmp $OUT "$REF" 2>&1 | head -1 | cut -c1-80))"; fi
rm -f $OUT
