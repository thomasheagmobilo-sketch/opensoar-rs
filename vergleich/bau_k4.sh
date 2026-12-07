#!/bin/bash
# k4: baut libk4.a (Original src/Logger: LoggerImpl, LoggerFRecord, FlightLogger, FlightParser, NMEALogger, IGCFilenameFormatter, Simulator) und die Treiber drv_k4_*.
# Aufruf: bau_k4.sh [treiber ...]   (ohne Argument: alle drv_k4_*)
set -u
trap 'rc=$?; [ $rc -ne 0 ] && echo "FEHLER: bau_k4.sh Abbruch (Rueckgabe $rc)"' EXIT
R=$(cd "$(dirname "$0")/.." && pwd); OSRC=${OSRC:-/Volumes/XCSoarCS/OpenSoar}; S=$OSRC/src; OSDEP=${OSDEP:-$OSRC/output}; O=${OBJ_DIR:-$R/ref/objt_mac}; K=${K4_OBJ:-$O/k4}; OUT=${OUT_DIR:-$R/ref}; mkdir -p $K
CXX=${CXX:-clang++}
FL="-std=c++20 -O2 -ffp-contract=off -ftrivial-auto-var-init=zero -w -DUSE_MEMORY_CANVAS -DHAVE_POSIX -DFMT_HEADER_ONLY -I$R/ref/k4_stub -I$R/ref/noassert -I$R/ref -I$S -I$S/Engine -I$S/Math -I$OSDEP/src/fmt-11.1.4/include -I$OSDEP/src/boost_1_87_0 -isystem /opt/homebrew/include ${EXTRA_FL:-}"
command -v md5 >/dev/null && HASHCMD="md5 -q" || HASHCMD=md5sum
HS=$(cat $(find $R/ref/k4_stub $R/ref/k4_stubs.cpp $R/ref/k4_srcs.txt -type f | sort) | $HASHCMD | cut -d' ' -f1)
fail=0
while read f; do src=$S/$f; o=$K/$(echo $f | tr '/' '_').o
  C="$CXX $FL"; st="$C $src $HS"
  [ -f $o ] && [ $src -nt $o ] && rm -f $o
  [ -f $o ] && [ "$(cat $o.fl 2>/dev/null)" = "$st" ] || { rm -f $o; echo "$st" > $o.fl; }
  [ -f $o ] || $C -c $src -o $o 2>$K/fehler.txt || { echo "FAIL $f: $(grep -m2 error $K/fehler.txt | tr '\n' ' ')"; fail=$((fail+1)); }
done < $R/ref/k4_srcs.txt
$CXX $FL -c $R/ref/k4_stubs.cpp -o $K/k4_stubs.o 2>$K/fehler.txt || { echo "FAIL k4_stubs: $(grep -m2 error $K/fehler.txt)"; fail=$((fail+1)); }
rm -f $K/libk4.a; ${AR:-ar} rcs $K/libk4.a $K/*.o; echo "libk4: $(ls $K/*.o | wc -l | tr -d ' ') Objekte, FAIL: $fail"
[ $# -gt 0 ] && L="$*" || L=$(ls $R/vergleich/drv_k4_*.cpp 2>/dev/null | xargs -n1 basename | sed 's/\.cpp$//; s/^drv_//')
for m in $L; do n=drv_$m; FLD="$FL -fno-access-control"
  rm -f $OUT/$n; $CXX $FLD $R/vergleich/$n.cpp $K/libk4.a $O/egm.o $O/stubs.o $O/libref_mac.a -lz -o $OUT/$n 2>$K/link_$n.txt && echo "$n gebaut" || echo "$n FEHLER: $(grep -m3 -E 'error|\"' $K/link_$n.txt | tr '\n' ' ')"
done
