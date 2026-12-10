#!/bin/bash
# w28: baut vergleich/w28_aat.cpp gegen eine vorhandene libref_mac.a und fuehrt die Faelle aus.
# LIB_DIR = Ordner mit libref_mac.a/egm.o/stubs.o (bau_ref_mac.sh), OUT_DIR = Ausgabeordner. In der Bibliothek sind
# die assert in Engine/Task/Ordered abgeschaltet (wie Android-Release). Kein -DNDEBUG: anderes Klassenlayout.
set -e; R=$(cd "$(dirname "$0")/.." && pwd); OSRC=${OSRC:-/Volumes/XCSoarCS/OpenSoar}; S=$OSRC/src; OSDEP=${OSDEP:-$OSRC/output}
O=${LIB_DIR:-$R/ref/objt_mac}; OUT=${OUT_DIR:-$R/ref/w28}; CXX=${CXX:-clang++}; mkdir -p "$OUT"
FL="-std=c++20 -O1 -ffp-contract=off -ftrivial-auto-var-init=zero -w -DUSE_MEMORY_CANVAS -DHAVE_POSIX -DFMT_HEADER_ONLY -I$R/ref -I$S -I$S/Engine -I$S/Math -I$OSDEP/src/fmt-11.1.4/include -I$OSDEP/src/boost_1_87_0 -isystem /opt/homebrew/include"
$CXX $FL "$R/vergleich/w28_aat.cpp" "$O/egm.o" "$O/stubs.o" "$O/libref_mac.a" -o "$OUT/w28_aat"

p() { printf '<Point type="%s"><Waypoint name="%s" altitude="100"><Location longitude="%s" latitude="50"/></Waypoint><ObservationZone type="Cylinder" radius="%s"/></Point>' "$@"; }
S1=$(p Start S 10 1000); A=$(p Area A 10.5 5000); F=$(p Finish F 11 1000)
echo "<Task type=\"AAT\">$S1$A</Task>" > "$OUT/ohne_ziel.tsk"
echo "<Task type=\"AAT\">$S1$A$F</Task>" > "$OUT/gueltig.tsk"
echo "<Task type=\"AAT\">$S1$A<Point type=\"Finish\"><Waypoint name=\"F\"/></Point></Task>" > "$OUT/ziel_ohne_ort.tsk"
echo "<Task type=\"AAT\">$A$F</Task>" > "$OUT/gebiet_zuerst.tsk"
lauf() { echo "== $*"; set +e; (cd "$OUT" && ./w28_aat "$@"); echo "Ende-Code $?"; set -e; }
lauf weiter ohne_ziel.tsk
lauf laden gueltig.tsk ohne_ziel.tsk
lauf weiter ziel_ohne_ort.tsk
lauf weiter gueltig.tsk
lauf weiter gebiet_zuerst.tsk
