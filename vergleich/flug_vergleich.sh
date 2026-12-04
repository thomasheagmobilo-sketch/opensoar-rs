#!/bin/bash
# Endvergleich echte Flüge (IGC aus OpenSoar test/data) -> ContestManager, C++-Original gegen Rust.
# Aufruf: vergleich/flug_vergleich.sh [mac|android]   (android: nur innerhalb der Poco-Sperre aufrufen)
set -e; R=$(cd "$(dirname "$0")/.." && pwd); Z=${1:-mac}; mkdir -p ${VGL_TMP:-/Volumes/Arbeit/bau/tmp}; W=$(mktemp -d ${VGL_TMP:-/Volumes/Arbeit/bau/tmp}/flug.XXXXXX)
FL="${OSRC:-/Volumes/XCSoarCS/OpenSoar}/test/data/01lz1hq1.igc ${OSRC:-/Volumes/XCSoarCS/OpenSoar}/test/data/0asljd01.igc ${OSRC:-/Volumes/XCSoarCS/OpenSoar}/test/data/9crx3101.igc ${OSRC:-/Volumes/XCSoarCS/OpenSoar}/test/data/apf-bug554.igc ${OSRC:-/Volumes/XCSoarCS/OpenSoar}/test/data/lxn_to_igc/18BF14K1.igc /Volumes/XCSoarCS/OpenSoar/fuzzer/corpus/igc/2010-08-20-XCS-AAA-08.igc"
ADB="$HOME/Library/Android/sdk/platform-tools/adb -s ${ADB_SERIAL:?ADB_SERIAL setzen}"; D=/data/local/tmp/osrs; summe=0
for f in $FL; do
  b=$(basename $f .igc); python3 $R/vergleich/flug_contest_erzeuger.py $f > $W/$b.txt
  if [ $Z = mac ]; then
    $R/ref/drv_contest < $W/$b.txt > $W/c.txt; $R/target/release/drv_contest < $W/$b.txt > $W/r.txt
  else
    gzip -c $W/$b.txt > $W/e.gz; $ADB push $W/e.gz $D/flug.gz >/dev/null
    $ADB shell "zcat $D/flug.gz | $D/c/drv_contest > $D/fc.txt; echo C-rc=\$?; zcat $D/flug.gz | $D/r/drv_contest > $D/fr.txt; echo R-rc=\$?" > $W/rc.txt
    $ADB pull $D/fc.txt $W/c.txt >/dev/null; $ADB pull $D/fr.txt $W/r.txt >/dev/null
  fi
  n=$(paste -d'\t' $W/c.txt $W/r.txt | awk -F'\t' '$1!=$2' | wc -l | tr -d ' ')
  w=$(grep -c 'olc\|weglide\|xcontest\|dhv\|sis_at\|net_coupe\|dmst\|charron' $W/c.txt || true)
  echo "$b: Fälle $(wc -l <$W/$b.txt|tr -d ' ')/$(wc -l <$W/c.txt|tr -d ' ')/$(wc -l <$W/r.txt|tr -d ' ') mit_Wertung $w UB $(grep -c UB $W/c.txt || true) $( [ -f $W/rc.txt ] && tr -d '\r\n' <$W/rc.txt) Abweichungen $n"
  summe=$((summe+n))
done
[ $Z = android ] && $ADB shell "rm -f $D/flug.gz $D/fc.txt $D/fr.txt"
echo "FLUG-$Z SUMME Abweichungen: $summe"; rm -rf $W
