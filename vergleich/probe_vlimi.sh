#!/bin/bash
# cova15: baut ref/drv_vlimi_probe = drv_vlimi mit Zaehlern (PROBE name auf stderr) in KOPIEN von MessageParser/Logger/vlapi2/vlconv.
# Aufruf: probe_vlimi.sh   (Original unter /Volumes/XCSoarCS/OpenSoar wird nur gelesen; Kopien liegen in $PD und werden danach geloescht)
set -e; R=$(cd "$(dirname "$0")/.." && pwd); OSRC=${OSRC:-/Volumes/XCSoarCS/OpenSoar}; S=$OSRC/src; OSDEP=${OSDEP:-$OSRC/output}; O=$R/ref/objt_mac; PD=${PD:-/Volumes/Arbeit/bau/tmp/cova15_probe}
rm -rf $PD; mkdir -p $PD; python3 $R/vergleich/probe_vlimi.py $PD > /dev/null
OBJS=""
for f in IMI/Protocol/MessageParser Volkslogger/Logger Volkslogger/vlapi2 Volkslogger/vlconv; do
  n=Device_Driver_$(echo $f | tr / _).cpp; fl=$(cat $O/$n.o.fl); src=$S/Device/Driver/$f.cpp
  flags=${fl% $src *}; flags=${flags#clang++ }
  clang++ -iquote $S/Device/Driver/$(dirname $f) $flags -c $PD/src/$(echo $f | tr / _).cpp -o $PD/$(basename $f).o
  OBJS="$OBJS $PD/$(basename $f).o"
done
FL="-std=c++20 -O2 -ffp-contract=off -w -DUSE_MEMORY_CANVAS -DHAVE_POSIX -DFMT_HEADER_ONLY -I$R/ref -I$S -I$S/Engine -I$S/Math -I$OSDEP/src/fmt-11.1.4/include -I$OSDEP/src/boost_1_87_0 -isystem /opt/homebrew/include"
clang++ -I$R/ref/vt $FL $R/vergleich/drv_vlimi.cpp $OBJS $O/egm.o $O/stubs.o $O/libref_mac.a -o $PD/drv_vlimi_probe
echo gebaut $PD/drv_vlimi_probe
