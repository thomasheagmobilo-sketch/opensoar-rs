#!/bin/bash
# k2e: baut libk2e.a (echtes zzip, io/Zip*, MapFile, ConfiguredFile, HomeGlue/SaveGlue/WaypointGlue, Computer/Settings) und die Treiber drv_k2e_*.
# Getrennt von libref_mac.a, damit die Zip-Stuetzen der anderen Treiber (drv_topo, drv_terrain, drv_weather) unberuehrt bleiben.
# Aufruf: bau_k2e.sh [treiber ...]   (ohne Argument: alle drv_k2e_*)
set -u
trap 'rc=$?; [ $rc -ne 0 ] && echo "FEHLER: bau_k2e.sh Abbruch (Rueckgabe $rc)"' EXIT
R=$(cd "$(dirname "$0")/.." && pwd); OSRC=${OSRC:-/Volumes/XCSoarCS/OpenSoar}; S=$OSRC/src; OSDEP=${OSDEP:-$OSRC/output}; O=${OBJ_DIR:-$R/ref/objt_mac}; K=${K2E_OBJ:-$O/k2e}; OUT=${OUT_DIR:-$R/ref}; mkdir -p $K
CXX=${CXX:-clang++}; CC=${CC:-${CXX/clang++/clang}}
FL="-std=c++20 -O2 -ffp-contract=off -ftrivial-auto-var-init=zero -w -DUSE_MEMORY_CANVAS -DHAVE_POSIX -DFMT_HEADER_ONLY -I$R/ref -I$S -I$S/Engine -I$S/Math -I$OSDEP/src/fmt-11.1.4/include -I$OSDEP/src/boost_1_87_0 -isystem /opt/homebrew/include ${EXTRA_FL:-}"
FLC=$(echo "$FL" | sed 's/-std=c++20//; s/-DFMT_HEADER_ONLY//')
command -v md5 >/dev/null && HASHCMD="md5 -q" || HASHCMD=md5sum   # CI (Linux): md5sum
HS=$(cat $(find $R/ref/devbb_stub $R/ref/terrain_stub $R/ref/k2e_stubs.cpp $R/ref/k2e_srcs.txt -type f | sort) | $HASHCMD | cut -d' ' -f1)
fail=0
while read f; do src=$S/$f; o=$K/$(echo $f | tr '/' '_').o; FLO=$FL
  case "$f" in Waypoint/HomeGlue.cpp) FLO="-I$R/ref/devbb_stub -I$R/ref/terrain_stub $FL -funsigned-char";; Waypoint/*) FLO="$FL -funsigned-char";; esac
  case "$f" in Waypoint/WaypointGlue.cpp) FLO="-I$R/ref/terrain_stub $FLO";; esac
  case "$f" in io/*|Computer/*) FLO="$FL -funsigned-char";; esac
  case "$f" in Waypoint/SaveGlue.cpp|Waypoint/WaypointGlue.cpp|io/MapFile.cpp|io/ConfiguredFile.cpp|Profile/PathValue.cpp|Profile/Profile.cpp) FLO="$FLO -I$S/unix";; esac
  case "$f" in *.c) C="$CC $FLC -funsigned-char -Wno-everything"; st="$C $src $HS";; *) C="$CXX $FLO"; st="$C $src $HS";; esac
  [ -f $o ] && [ $src -nt $o ] && rm -f $o
  [ -f $o ] && [ "$(cat $o.fl 2>/dev/null)" = "$st" ] || { rm -f $o; echo "$st" > $o.fl; }
  [ -f $o ] || $C -c $src -o $o 2>$K/fehler.txt || { echo "FAIL $f: $(grep -m2 error $K/fehler.txt | tr '\n' ' ')"; fail=$((fail+1)); }
done < $R/ref/k2e_srcs.txt
$CXX $FL -c $R/ref/k2e_stubs.cpp -o $K/k2e_stubs.o 2>$K/fehler.txt || { echo "FAIL k2e_stubs: $(grep -m2 error $K/fehler.txt)"; fail=$((fail+1)); }
rm -f $K/libk2e.a; ${AR:-ar} rcs $K/libk2e.a $K/*.o; echo "libk2e: $(ls $K/*.o | wc -l | tr -d ' ') Objekte, FAIL: $fail"
[ $# -gt 0 ] && L="$*" || L=$(ls $R/vergleich/drv_k2e_*.cpp 2>/dev/null | xargs -n1 basename | sed 's/\.cpp$//; s/^drv_//')
for m in $L; do n=drv_$m; FLD="-I$R/ref/devbb_stub -I$R/ref/terrain_stub $FL -funsigned-char -fno-access-control"
  rm -f $OUT/$n; $CXX $FLD $R/vergleich/$n.cpp $K/libk2e.a $O/egm.o $O/stubs.o $O/libref_mac.a -lz -o $OUT/$n 2>$K/link_$n.txt && echo "$n gebaut" || echo "$n FEHLER: $(grep -m3 -E 'error|\"' $K/link_$n.txt | tr '\n' ' ')"
done
